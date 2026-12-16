//! Webhook management API — CRUD for endpoints and filter-based alerts.
//!
//! This module covers the *management* surface (`/api/webhooks/...`). Signing
//! and verification of inbound deliveries live in the separate `tango-webhooks`
//! crate so a receiver service doesn't have to pull the full SDK.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{push_opt_u32, push_page, Query, DEFAULT_LIMIT};
use crate::models::{
    WebhookAlert, WebhookAlertCreateInput, WebhookAlertUpdateInput, WebhookEndpoint,
    WebhookEndpointCreateInput, WebhookEndpointRotateSecretInput, WebhookEndpointUpdateInput,
    WebhookEventTypesResponse, WebhookSamplePayloadResponse, WebhookTestDeliveryResult,
};
use crate::pagination::{paged, Page, PageStream};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use serde::Serialize;

/// The longest rotation overlap the API accepts, in hours.
const MAX_ROTATION_OVERLAP_HOURS: u32 = 168;

/// Options for [`Client::list_webhook_endpoints`]: paging only.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListWebhookEndpointsOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size.
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
}

impl ListWebhookEndpointsOptions {
    fn to_query(&self) -> Query {
        let mut q = Query::default();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        q
    }
}

/// Options for [`Client::list_webhook_alerts`]: paging only.
///
/// The route reads its page size from `page_size`, not `limit`; the API caps it by plan (15 below Enterprise, up to 100).
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListWebhookAlertsOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size, sent as `page_size`. Unset sends nothing, so the API applies its default.
    #[builder(into)]
    pub page_size: Option<u32>,
}

impl ListWebhookAlertsOptions {
    fn to_query(&self) -> Query {
        let mut q = Query::default();
        push_opt_u32(&mut q, "page", self.page);
        push_opt_u32(&mut q, "page_size", self.page_size);
        q
    }
}

/// Body for `POST /api/webhooks/endpoints/test-delivery/`. The canonical key
/// is `endpoint` (per tango#2252).
#[derive(Serialize)]
struct TestDeliveryBody<'a> {
    endpoint: &'a str,
}

// ---------------------------------------------------------------------------
// Webhook endpoints
// ---------------------------------------------------------------------------

paged!(page: ListWebhookEndpointsOptions, ListWebhookAlertsOptions);

impl Client {
    /// `GET /api/webhooks/event-types/` — list the event types the server can emit.
    pub async fn list_webhook_event_types(&self) -> Result<WebhookEventTypesResponse> {
        self.get_json::<WebhookEventTypesResponse>("/api/webhooks/event-types/", &Query::default())
            .await
    }

    /// `GET /api/webhooks/endpoints/` — list the caller's configured webhook
    /// endpoints. Pagination only — no resource-specific filters.
    pub async fn list_webhook_endpoints(
        &self,
        opts: ListWebhookEndpointsOptions,
    ) -> Result<Page<WebhookEndpoint>> {
        let q = opts.to_query();
        self.get_page("/api/webhooks/endpoints/", &q).await
    }

    /// Stream every webhook endpoint, following the server's `page`.
    pub fn iterate_webhook_endpoints(
        &self,
        opts: ListWebhookEndpointsOptions,
    ) -> PageStream<WebhookEndpoint> {
        PageStream::over(self, opts, move |client, next| async move {
            client.list_webhook_endpoints(next).await
        })
    }

    /// `GET /api/webhooks/endpoints/{id}/` — fetch a single endpoint.
    pub async fn get_webhook_endpoint(&self, id: &str) -> Result<WebhookEndpoint> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "GetWebhookEndpoint: id is required".into(),
                response: None,
            });
        }
        let path = format!("/api/webhooks/endpoints/{}/", urlencoding(id));
        self.get_json::<WebhookEndpoint>(&path, &Query::default())
            .await
    }

    /// `POST /api/webhooks/endpoints/` — create a new endpoint.
    ///
    /// The response carries the endpoint's signing `secret`; store it, because later reads never return it.
    ///
    /// `name` and `callback_url` are required. The Tango API enforces
    /// `unique(user, name)` on endpoints, so the SDK validates client-side
    /// for a cleaner error than the server's 400 on duplicates.
    pub async fn create_webhook_endpoint(
        &self,
        input: WebhookEndpointCreateInput,
    ) -> Result<WebhookEndpoint> {
        if input.name.is_empty() {
            return Err(Error::Validation {
                message: "CreateWebhookEndpoint: name is required (the Tango API enforces unique(user, name) on endpoints)".into(),
                response: None,
            });
        }
        if input.callback_url.is_empty() {
            return Err(Error::Validation {
                message: "CreateWebhookEndpoint: callback_url is required".into(),
                response: None,
            });
        }
        self.post_json::<_, WebhookEndpoint>("/api/webhooks/endpoints/", &input)
            .await
    }

    /// `PATCH /api/webhooks/endpoints/{id}/` — update an existing endpoint.
    /// Only `Some` fields on the input are sent.
    pub async fn update_webhook_endpoint(
        &self,
        id: &str,
        input: WebhookEndpointUpdateInput,
    ) -> Result<WebhookEndpoint> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "UpdateWebhookEndpoint: id is required".into(),
                response: None,
            });
        }
        let path = format!("/api/webhooks/endpoints/{}/", urlencoding(id));
        self.patch_json::<_, WebhookEndpoint>(&path, &input).await
    }

    /// `POST /api/webhooks/endpoints/{id}/rotate-secret/` — issue a new signing secret and return it once, in `secret`.
    ///
    /// The old secret keeps signing deliveries alongside the new one until `previous_secret_expires_at`, so a receiver verifying `X-Tango-Webhook-Signature` can deploy the new secret without dropping deliveries. The legacy `X-Tango-Signature` header switches to the new secret at once. `overlap_hours` must be 0 to 168; unset, the server uses 24.
    pub async fn rotate_webhook_endpoint_secret(
        &self,
        id: &str,
        input: WebhookEndpointRotateSecretInput,
    ) -> Result<WebhookEndpoint> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "RotateWebhookEndpointSecret: id is required".into(),
                response: None,
            });
        }
        if input
            .overlap_hours
            .is_some_and(|h| h > MAX_ROTATION_OVERLAP_HOURS)
        {
            return Err(Error::Validation {
                message: format!(
                    "RotateWebhookEndpointSecret: overlap_hours must be 0 to {MAX_ROTATION_OVERLAP_HOURS}"
                ),
                response: None,
            });
        }
        let path = format!("/api/webhooks/endpoints/{}/rotate-secret/", urlencoding(id));
        self.post_json::<_, WebhookEndpoint>(&path, &input).await
    }

    /// `DELETE /api/webhooks/endpoints/{id}/` — remove an endpoint.
    pub async fn delete_webhook_endpoint(&self, id: &str) -> Result<()> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "DeleteWebhookEndpoint: id is required".into(),
                response: None,
            });
        }
        let path = format!("/api/webhooks/endpoints/{}/", urlencoding(id));
        self.delete_no_content(&path).await
    }

    /// `POST /api/webhooks/endpoints/test-delivery/` — trigger a test delivery
    /// for `endpoint_id`. The request body uses the canonical key `endpoint`
    /// (per tango#2252); the server still accepts the legacy `endpoint_id`
    /// alias but the SDK sends the canonical key.
    pub async fn test_webhook_endpoint(
        &self,
        endpoint_id: &str,
    ) -> Result<WebhookTestDeliveryResult> {
        if endpoint_id.is_empty() {
            return Err(Error::Validation {
                message: "TestWebhookEndpoint: endpoint_id is required".into(),
                response: None,
            });
        }
        let body = TestDeliveryBody {
            endpoint: endpoint_id,
        };
        self.post_json::<_, WebhookTestDeliveryResult>(
            "/api/webhooks/endpoints/test-delivery/",
            &body,
        )
        .await
    }

    /// `GET /api/webhooks/endpoints/sample-payload/` — fetch a sample delivery
    /// body. When `event_type` is `Some`, returns the single-event-type variant;
    /// when `None`, the server returns samples for every event type.
    pub async fn get_webhook_sample_payload(
        &self,
        event_type: Option<&str>,
    ) -> Result<WebhookSamplePayloadResponse> {
        let mut q = Query::default();
        if let Some(ev) = event_type.filter(|s| !s.is_empty()) {
            q.push(("event_type".into(), ev.into()));
        }
        self.get_json::<WebhookSamplePayloadResponse>("/api/webhooks/endpoints/sample-payload/", &q)
            .await
    }

    // -----------------------------------------------------------------------
    // Webhook alerts (filter-subscription convenience API)
    // -----------------------------------------------------------------------

    /// `GET /api/webhooks/alerts/` — list the caller's filter-based subscriptions.
    pub async fn list_webhook_alerts(
        &self,
        opts: ListWebhookAlertsOptions,
    ) -> Result<Page<WebhookAlert>> {
        let q = opts.to_query();
        self.get_page("/api/webhooks/alerts/", &q).await
    }

    /// Stream every webhook alert, following the server's `page` and keeping `page_size`.
    pub fn iterate_webhook_alerts(
        &self,
        opts: ListWebhookAlertsOptions,
    ) -> PageStream<WebhookAlert> {
        PageStream::over(self, opts, move |client, next| async move {
            client.list_webhook_alerts(next).await
        })
    }

    /// `GET /api/webhooks/alerts/{id}/` — fetch a single alert.
    pub async fn get_webhook_alert(&self, id: &str) -> Result<WebhookAlert> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "GetWebhookAlert: id is required".into(),
                response: None,
            });
        }
        let path = format!("/api/webhooks/alerts/{}/", urlencoding(id));
        self.get_json::<WebhookAlert>(&path, &Query::default())
            .await
    }

    /// `POST /api/webhooks/alerts/` — create a filter-based subscription.
    ///
    /// `name`, `query_type` (singular), and a non-empty `filters` object are
    /// required. For accounts with multiple webhook endpoints, set
    /// `input.endpoint` to the destination endpoint UUID; single-endpoint
    /// accounts may omit it.
    pub async fn create_webhook_alert(
        &self,
        input: WebhookAlertCreateInput,
    ) -> Result<WebhookAlert> {
        if input.name.is_empty() {
            return Err(Error::Validation {
                message: "CreateWebhookAlert: name is required".into(),
                response: None,
            });
        }
        if input.query_type.is_empty() {
            return Err(Error::Validation {
                message:
                    r#"CreateWebhookAlert: query_type is required (singular, e.g. "contract")"#
                        .into(),
                response: None,
            });
        }
        let empty = match &input.filters {
            serde_json::Value::Null => true,
            serde_json::Value::Object(m) => m.is_empty(),
            serde_json::Value::Array(a) => a.is_empty(),
            _ => false,
        };
        if empty {
            return Err(Error::Validation {
                message: "CreateWebhookAlert: filters must be a non-empty object".into(),
                response: None,
            });
        }
        self.post_json::<_, WebhookAlert>("/api/webhooks/alerts/", &input)
            .await
    }

    /// `PATCH /api/webhooks/alerts/{id}/` — update an existing alert.
    /// Only `name`, `frequency`, `cron_expression`, and `is_active` are writable.
    pub async fn update_webhook_alert(
        &self,
        id: &str,
        input: WebhookAlertUpdateInput,
    ) -> Result<WebhookAlert> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "UpdateWebhookAlert: id is required".into(),
                response: None,
            });
        }
        let path = format!("/api/webhooks/alerts/{}/", urlencoding(id));
        self.patch_json::<_, WebhookAlert>(&path, &input).await
    }

    /// `DELETE /api/webhooks/alerts/{id}/` — remove an alert.
    pub async fn delete_webhook_alert(&self, id: &str) -> Result<()> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "DeleteWebhookAlert: id is required".into(),
                response: None,
            });
        }
        let path = format!("/api/webhooks/alerts/{}/", urlencoding(id));
        self.delete_no_content(&path).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn client() -> Client {
        // Validation must trip BEFORE any HTTP call, so the unreachable base
        // URL is fine — the request must never be issued.
        Client::builder()
            .api_key("k")
            .base_url("http://localhost:1".to_string())
            .build()
            .expect("build client")
    }

    // ---- endpoints: empty-id rejection ----

    #[tokio::test]
    async fn get_endpoint_rejects_empty_id() {
        let err = client().get_webhook_endpoint("").await.unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn update_endpoint_rejects_empty_id() {
        let err = client()
            .update_webhook_endpoint("", WebhookEndpointUpdateInput::default())
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn delete_endpoint_rejects_empty_id() {
        let err = client().delete_webhook_endpoint("").await.unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn rotate_secret_rejects_empty_id() {
        let err = client()
            .rotate_webhook_endpoint_secret("", WebhookEndpointRotateSecretInput::default())
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn rotate_secret_rejects_an_overlap_past_a_week() {
        let err = client()
            .rotate_webhook_endpoint_secret(
                "e1",
                WebhookEndpointRotateSecretInput::with_overlap_hours(169),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn test_endpoint_rejects_empty_id() {
        let err = client().test_webhook_endpoint("").await.unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ---- create endpoint: required fields ----

    #[tokio::test]
    async fn create_endpoint_rejects_empty_name() {
        let err = client()
            .create_webhook_endpoint(WebhookEndpointCreateInput::new(
                "",
                "https://example.com/hook",
            ))
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn create_endpoint_rejects_empty_callback_url() {
        let err = client()
            .create_webhook_endpoint(WebhookEndpointCreateInput::new("my-hook", ""))
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ---- alerts: empty-id rejection ----

    #[tokio::test]
    async fn get_alert_rejects_empty_id() {
        let err = client().get_webhook_alert("").await.unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn update_alert_rejects_empty_id() {
        let err = client()
            .update_webhook_alert("", WebhookAlertUpdateInput::default())
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn delete_alert_rejects_empty_id() {
        let err = client().delete_webhook_alert("").await.unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ---- create alert: required fields + filters shape ----

    #[tokio::test]
    async fn create_alert_rejects_empty_name() {
        let err = client()
            .create_webhook_alert(WebhookAlertCreateInput {
                name: String::new(),
                query_type: "contract".into(),
                filters: json!({"piid": "X"}),
                frequency: None,
                cron_expression: None,
                endpoint: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn create_alert_rejects_empty_query_type() {
        let err = client()
            .create_webhook_alert(WebhookAlertCreateInput {
                name: "n".into(),
                query_type: String::new(),
                filters: json!({"piid": "X"}),
                frequency: None,
                cron_expression: None,
                endpoint: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn create_alert_rejects_null_filters() {
        let err = client()
            .create_webhook_alert(WebhookAlertCreateInput {
                name: "n".into(),
                query_type: "contract".into(),
                filters: serde_json::Value::Null,
                frequency: None,
                cron_expression: None,
                endpoint: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn create_alert_rejects_empty_object_filters() {
        let err = client()
            .create_webhook_alert(WebhookAlertCreateInput {
                name: "n".into(),
                query_type: "contract".into(),
                filters: json!({}),
                frequency: None,
                cron_expression: None,
                endpoint: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn create_alert_rejects_empty_array_filters() {
        let err = client()
            .create_webhook_alert(WebhookAlertCreateInput {
                name: "n".into(),
                query_type: "contract".into(),
                filters: json!([]),
                frequency: None,
                cron_expression: None,
                endpoint: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }
}
