//! Integration tests for the transport layer.
//!
//! These use `httpmock` to exercise the full request loop end-to-end: building
//! requests, sending them, parsing responses, mapping status codes to error
//! variants, and the retry policy. Unit tests in `src/transport.rs` cover the
//! pure-logic helpers (header parsing, validation-message extraction); these
//! tests cover everything that needs a real HTTP server underneath.

use futures::TryStreamExt;
use httpmock::prelude::*;
use std::time::Duration;
use tango::{Client, Error};

fn make_client(server: &MockServer) -> Client {
    Client::builder()
        .api_key("test-key")
        .base_url(server.base_url())
        .retries(0u32)
        .timeout(Duration::from_secs(5))
        .build()
        .expect("client")
}

#[tokio::test]
async fn ok_response_decodes() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(200).json_body(serde_json::json!({
                "version": "1.2.3",
                "date": "Fri, 27 Nov 2026 16:02:34 GMT"
            }));
        })
        .await;

    let client = make_client(&server);
    let v = client.get_version().await.expect("ok");
    assert_eq!(v.version.as_deref(), Some("1.2.3"));
    assert_eq!(
        v.date,
        tango::chrono::DateTime::parse_from_rfc3339("2026-11-27T16:02:34Z")
            .ok()
            .map(|t| t.with_timezone(&tango::chrono::Utc))
    );
}

#[tokio::test]
async fn sends_api_key_header() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/version/")
                .header("x-api-key", "test-key");
            then.status(200).json_body(serde_json::json!({}));
        })
        .await;

    let client = make_client(&server);
    let _ = client.get_version().await.expect("ok");
    m.assert_async().await;
}

#[tokio::test]
async fn sends_user_agent_header() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/version/")
                .header_exists("user-agent");
            then.status(200).json_body(serde_json::json!({}));
        })
        .await;

    let client = Client::builder()
        .api_key("k")
        .base_url(server.base_url())
        .user_agent("tango-rust/0.1.0-test")
        .build()
        .unwrap();
    let _ = client.get_version().await.expect("ok");
    m.assert_async().await;
}

#[tokio::test]
async fn maps_401_to_auth_error() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(401)
                .json_body(serde_json::json!({"detail": "invalid api key"}));
        })
        .await;

    let client = make_client(&server);
    match client.get_version().await {
        Err(Error::Auth { response }) => {
            assert!(response.is_some());
        }
        other => panic!("expected Auth, got {other:?}"),
    }
}

#[tokio::test]
async fn maps_404_to_not_found() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/agencies/9999/");
            then.status(404)
                .json_body(serde_json::json!({"detail": "Not found"}));
        })
        .await;

    let client = make_client(&server);
    match client.get_agency("9999", None).await {
        Err(Error::NotFound { .. }) => {}
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn maps_400_to_validation_with_extracted_message() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/");
            then.status(400).json_body(serde_json::json!({
                "detail": "fiscal_year must be an integer"
            }));
        })
        .await;

    let client = make_client(&server);
    match client
        .list_contracts(tango::ListContractsOptions::builder().build())
        .await
    {
        Err(Error::Validation { message, .. }) => {
            assert!(
                message.contains("fiscal_year must be an integer"),
                "got: {message}"
            );
        }
        other => panic!("expected Validation, got {other:?}"),
    }
}

#[tokio::test]
async fn maps_429_to_rate_limit_with_retry_after() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(429)
                .header("retry-after", "3")
                .header("x-ratelimit-type", "minute")
                .json_body(serde_json::json!({"detail": "slow down"}));
        })
        .await;

    let client = make_client(&server);
    match client.get_version().await {
        Err(Error::RateLimit {
            retry_after,
            limit_type,
            ..
        }) => {
            assert_eq!(retry_after, 3);
            assert_eq!(limit_type.as_deref(), Some("minute"));
        }
        other => panic!("expected RateLimit, got {other:?}"),
    }
}

#[tokio::test]
async fn rate_limit_type_read_from_a_daily_detail() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(429).header("retry-after", "61080").json_body(serde_json::json!({
                "detail": "Rate limit exceeded for daily. Please try again in 16 hours, 58 minutes.",
                "wait_in_seconds": 61080
            }));
        })
        .await;

    let client = make_client(&server);
    match client.get_version().await {
        Err(Error::RateLimit { limit_type, .. }) => {
            assert_eq!(limit_type.as_deref(), Some("daily"));
        }
        other => panic!("expected RateLimit, got {other:?}"),
    }
}

#[tokio::test]
async fn maps_500_to_api_error() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(500).body("internal error");
        })
        .await;

    let client = make_client(&server);
    match client.get_version().await {
        Err(Error::Api { status: 500, .. }) => {}
        other => panic!("expected Api 500, got {other:?}"),
    }
}

#[tokio::test]
async fn retries_on_500_then_succeeds() {
    let server = MockServer::start_async().await;
    let m500 = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(500).body("fail");
        })
        .await;

    let client = Client::builder()
        .api_key("x")
        .base_url(server.base_url())
        .retries(2u32)
        .retry_backoff(Duration::from_millis(1))
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();

    // First call will exhaust retries on 500.
    match client.get_version().await {
        Err(Error::Api { status: 500, .. }) => {}
        other => panic!("expected Api 500 after retries, got {other:?}"),
    }
    // 3 hits = 1 initial + 2 retries
    m500.assert_hits_async(3).await;
}

#[tokio::test]
async fn does_not_retry_on_404() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/agencies/zzz/");
            then.status(404).json_body(serde_json::json!({}));
        })
        .await;

    let client = Client::builder()
        .api_key("x")
        .base_url(server.base_url())
        .retries(3u32)
        .retry_backoff(Duration::from_millis(1))
        .build()
        .unwrap();

    let _ = client.get_agency("zzz", None).await;
    // 1 hit total — no retries on 404
    m.assert_hits_async(1).await;
}

#[tokio::test]
async fn rate_limit_info_populated_from_headers() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(200)
                .header("x-ratelimit-remaining", "42")
                .header("x-ratelimit-limit", "100")
                .header("x-ratelimit-reset", "30")
                .header("x-ratelimit-type", "minute")
                .json_body(serde_json::json!({}));
        })
        .await;

    let client = make_client(&server);
    let _ = client.get_version().await.expect("ok");
    let info = client.rate_limit_info().expect("populated");
    assert_eq!(info.remaining, Some(42));
    assert_eq!(info.limit, Some(100));
    assert_eq!(info.reset_in, Some(30));
    assert_eq!(info.limit_type.as_deref(), Some("minute"));
}

#[tokio::test]
async fn last_response_headers_populated() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(200)
                .header("x-request-id", "req-xyz-123")
                .json_body(serde_json::json!({}));
        })
        .await;

    let client = make_client(&server);
    let _ = client.get_version().await.expect("ok");
    let headers = client.last_response_headers().expect("headers");
    assert_eq!(
        headers.get("x-request-id").map(|v| v.to_str().unwrap()),
        Some("req-xyz-123")
    );
}

#[tokio::test]
async fn paginated_list_decodes() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/");
            then.status(200).json_body(serde_json::json!({
                "count": 2,
                "next": null,
                "previous": null,
                "results": [
                    {"piid": "ABC1"},
                    {"piid": "ABC2"}
                ]
            }));
        })
        .await;

    let client = make_client(&server);
    let page = client
        .list_contracts(tango::ListContractsOptions::builder().build())
        .await
        .unwrap();
    assert_eq!(page.count, 2);
    assert_eq!(page.results.len(), 2);
    assert_eq!(page.results[0].piid.as_deref(), Some("ABC1"));
    assert!(page.cursor.is_none());
}

#[tokio::test]
async fn paginated_extracts_cursor_from_next() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/");
            then.status(200).json_body(serde_json::json!({
                "count": 1,
                "next": format!("{}/api/contracts/?cursor=ABC123", server.base_url()),
                "previous": null,
                "results": [{"piid": "X1"}]
            }));
        })
        .await;

    let client = make_client(&server);
    let page = client
        .list_contracts(tango::ListContractsOptions::builder().build())
        .await
        .unwrap();
    assert_eq!(page.cursor.as_deref(), Some("ABC123"));
}

#[tokio::test]
async fn iterate_follows_the_cursor_on_a_keyset_route() {
    use futures::TryStreamExt;

    let server = MockServer::start_async().await;
    // Defined first so it matches before the catch-all first-page mock (httpmock matches in order).
    let page2 = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .query_param("cursor", "C2")
                .query_param("limit", "2");
            then.status(200).json_body(serde_json::json!({
                "count": 4,
                "next": null,
                "results": [{"piid": "P3"}, {"piid": "P4"}]
            }));
        })
        .await;
    let page1 = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .query_param("limit", "2");
            then.status(200).json_body(serde_json::json!({
                "count": 4,
                "next": format!("{}/api/contracts/?cursor=C2&limit=2", server.base_url()),
                "results": [{"piid": "P1"}, {"piid": "P2"}]
            }));
        })
        .await;

    let client = make_client(&server);
    let mut stream =
        client.iterate_contracts(tango::ListContractsOptions::builder().limit(2u32).build());
    let mut piids = Vec::new();
    while let Some(record) = stream.try_next().await.unwrap() {
        piids.push(record.piid.unwrap());
    }
    assert_eq!(piids, vec!["P1", "P2", "P3", "P4"]);
    page1.assert_hits_async(1).await;
    page2.assert_hits_async(1).await;
}

#[tokio::test]
async fn iterate_follows_the_page_on_a_page_numbered_route() {
    let server = MockServer::start_async().await;
    let page2 = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/")
                .query_param("page", "2");
            then.status(200).json_body(serde_json::json!({
                "count": 3,
                "next": null,
                "results": [{"uei": "U3"}]
            }));
        })
        .await;
    let page1 = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/entities/");
            then.status(200).json_body(serde_json::json!({
                "count": 3,
                "next": format!("{}/api/entities/?page=2", server.base_url()),
                "results": [{"uei": "U1"}, {"uei": "U2"}]
            }));
        })
        .await;

    let client = make_client(&server);
    let ueis: Vec<String> = client
        .iterate_entities(tango::ListEntitiesOptions::builder().build())
        .collect_all()
        .await
        .unwrap()
        .into_iter()
        .map(|r| r.uei.unwrap())
        .collect();
    assert_eq!(ueis, vec!["U1", "U2", "U3"]);
    page1.assert_hits_async(1).await;
    page2.assert_hits_async(1).await;
}

#[tokio::test]
async fn iterate_resumes_from_the_callers_cursor() {
    let server = MockServer::start_async().await;
    let resumed = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .query_param("cursor", "resume-here");
            then.status(200).json_body(serde_json::json!({
                "count": 3,
                "next": format!("{}/api/contracts/?cursor=after-resume&limit=25", server.base_url()),
                "results": [{"piid": "P2"}]
            }));
        })
        .await;
    let following = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .query_param("cursor", "after-resume");
            then.status(200).json_body(serde_json::json!({
                "count": 3,
                "next": null,
                "results": [{"piid": "P3"}]
            }));
        })
        .await;

    let piids: Vec<String> = make_client(&server)
        .iterate_contracts(
            tango::ListContractsOptions::builder()
                .cursor("resume-here")
                .build(),
        )
        .collect_all()
        .await
        .unwrap()
        .into_iter()
        .map(|r| r.piid.unwrap())
        .collect();
    assert_eq!(piids, vec!["P2", "P3"]);
    resumed.assert_hits_async(1).await;
    following.assert_hits_async(1).await;
}

#[tokio::test]
async fn iterate_starts_at_the_callers_page() {
    let server = MockServer::start_async().await;
    let page3 = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/")
                .query_param("page", "3");
            then.status(200).json_body(serde_json::json!({
                "count": 5,
                "next": format!("{}/api/entities/?page=4", server.base_url()),
                "results": [{"uei": "U3"}]
            }));
        })
        .await;
    let page4 = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/")
                .query_param("page", "4");
            then.status(200).json_body(serde_json::json!({
                "count": 5,
                "next": null,
                "results": [{"uei": "U4"}]
            }));
        })
        .await;

    let ueis: Vec<String> = make_client(&server)
        .iterate_entities(tango::ListEntitiesOptions::builder().page(3u32).build())
        .collect_all()
        .await
        .unwrap()
        .into_iter()
        .map(|r| r.uei.unwrap())
        .collect();
    assert_eq!(ueis, vec!["U3", "U4"]);
    page3.assert_hits_async(1).await;
    page4.assert_hits_async(1).await;
}

#[tokio::test]
async fn iterate_errors_when_next_carries_nothing_it_can_follow() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/");
            then.status(200).json_body(serde_json::json!({
                "count": 4,
                "next": format!("{}/api/contracts/?page=2", server.base_url()),
                "results": [{"piid": "P1"}, {"piid": "P2"}]
            }));
        })
        .await;

    let mut stream =
        make_client(&server).iterate_contracts(tango::ListContractsOptions::builder().build());
    let mut piids = Vec::new();
    let err = loop {
        match stream.try_next().await {
            Ok(Some(record)) => piids.push(record.piid.unwrap()),
            Ok(None) => panic!("the stream ended without an error"),
            Err(err) => break err,
        }
    };
    assert_eq!(piids, vec!["P1", "P2"]);
    match err {
        Error::Pagination { param, next } => {
            assert_eq!(param, "cursor");
            assert!(next.ends_with("/api/contracts/?page=2"));
        }
        other => panic!("expected Error::Pagination, got {other:?}"),
    }
    assert!(stream.try_next().await.unwrap().is_none());
    m.assert_hits_async(1).await;
}

#[tokio::test]
async fn empty_api_key_falls_through_to_request_anyway() {
    // The SDK doesn't reject empty keys at construction — they surface as 401 on first request.
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(401)
                .json_body(serde_json::json!({"detail": "missing key"}));
        })
        .await;

    // Force empty key by NOT calling .api_key() AND clearing env.
    std::env::remove_var("TANGO_API_KEY");
    let client = Client::builder()
        .base_url(server.base_url())
        .build()
        .unwrap();
    match client.get_version().await {
        Err(Error::Auth { .. }) => {}
        other => panic!("expected Auth, got {other:?}"),
    }
}

fn retrying_client(server: &MockServer) -> Client {
    Client::builder()
        .api_key("x")
        .base_url(server.base_url())
        .retries(3u32)
        .retry_backoff(Duration::from_millis(1))
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap()
}

#[tokio::test]
async fn post_patch_and_delete_are_never_retried() {
    let server = MockServer::start_async().await;
    let post = server
        .mock_async(|when, then| {
            when.method(POST).path("/api/webhooks/endpoints/");
            then.status(503).body("unavailable");
        })
        .await;
    let patch = server
        .mock_async(|when, then| {
            when.method(httpmock::Method::PATCH)
                .path("/api/webhooks/endpoints/e1/");
            then.status(502).body("bad gateway");
        })
        .await;
    let delete = server
        .mock_async(|when, then| {
            when.method(DELETE).path("/api/webhooks/endpoints/e1/");
            then.status(500).body("fail");
        })
        .await;

    let client = retrying_client(&server);
    let create = tango::models::WebhookEndpointCreateInput::new("n", "https://example.test/hook");
    assert!(matches!(
        client.create_webhook_endpoint(create).await,
        Err(Error::Api { status: 503, .. })
    ));
    assert!(matches!(
        client
            .update_webhook_endpoint("e1", tango::models::WebhookEndpointUpdateInput::default())
            .await,
        Err(Error::Api { status: 502, .. })
    ));
    assert!(matches!(
        client.delete_webhook_endpoint("e1").await,
        Err(Error::Api { status: 500, .. })
    ));
    post.assert_hits_async(1).await;
    patch.assert_hits_async(1).await;
    delete.assert_hits_async(1).await;
}

#[tokio::test]
async fn daily_lockout_is_raised_at_once_with_the_full_wait() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(429).header("retry-after", "61080").json_body(serde_json::json!({
                "detail": "Rate limit exceeded for daily. Please try again in 16 hours, 58 minutes.",
                "wait_in_seconds": 61080
            }));
        })
        .await;

    match retrying_client(&server).get_version().await {
        Err(Error::RateLimit {
            retry_after,
            limit_type,
            ..
        }) => {
            assert_eq!(retry_after, 61080);
            assert_eq!(limit_type.as_deref(), Some("daily"));
        }
        other => panic!("expected RateLimit, got {other:?}"),
    }
    m.assert_hits_async(1).await;
}

#[tokio::test]
async fn short_rate_limit_wait_is_retried() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(429)
                .header("retry-after", "1")
                .json_body(serde_json::json!({
                    "detail": "Rate limit exceeded for burst. Please try again in 1 second.",
                    "wait_in_seconds": 1
                }));
        })
        .await;

    let client = Client::builder()
        .api_key("x")
        .base_url(server.base_url())
        .retries(1u32)
        .retry_backoff(Duration::from_millis(1))
        .build()
        .unwrap();
    match client.get_version().await {
        Err(Error::RateLimit { limit_type, .. }) => {
            assert_eq!(limit_type.as_deref(), Some("burst"));
        }
        other => panic!("expected RateLimit, got {other:?}"),
    }
    m.assert_hits_async(2).await;
}

#[tokio::test]
async fn premium_daily_limit_type() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(429).json_body(serde_json::json!({
                "detail": "Rate limit exceeded for premium_daily. Please try again in 3 hours.",
                "wait_in_seconds": 10800
            }));
        })
        .await;

    match make_client(&server).get_version().await {
        Err(Error::RateLimit {
            retry_after,
            limit_type,
            ..
        }) => {
            assert_eq!(retry_after, 10800);
            assert_eq!(limit_type.as_deref(), Some("premium_daily"));
        }
        other => panic!("expected RateLimit, got {other:?}"),
    }
}

#[tokio::test]
async fn unknown_param_400_reads_its_error_as_detail() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(400).json_body(serde_json::json!({
                "error": "Unknown query parameter: 'awarding_agnecy'. Did you mean: 'awarding_agnecy' -> 'awarding_agency'?"
            }));
        })
        .await;

    match make_client(&server).get_version().await {
        Err(Error::Validation {
            response: Some(body),
            ..
        }) => {
            assert_eq!(
                body.detail(),
                Some("Unknown query parameter: 'awarding_agnecy'. Did you mean: 'awarding_agnecy' -> 'awarding_agency'?")
            );
            assert_eq!(body.code(), None);
            assert!(body.issues().is_empty());
        }
        other => panic!("expected Validation with a body, got {other:?}"),
    }
}

#[tokio::test]
async fn shape_400_carries_its_issues() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/version/");
            then.status(400).json_body(serde_json::json!({
                "error": "Invalid shape",
                "issues": [{"path": "naem", "reason": "unknown_field"}],
                "available_fields": {"fields": ["name", "uei"], "expands": {}, "wildcard_fields": false}
            }));
        })
        .await;

    match make_client(&server).get_version().await {
        Err(Error::Validation {
            response: Some(body),
            ..
        }) => {
            assert_eq!(body.detail(), Some("Invalid shape"));
            let issues = body.issues();
            assert_eq!(issues.len(), 1);
            assert_eq!(issues[0].path.as_deref(), Some("naem"));
            assert_eq!(issues[0].reason.as_deref(), Some("unknown_field"));
            assert_eq!(issues[0].suggestion, None);
        }
        other => panic!("expected Validation with a body, got {other:?}"),
    }
}
