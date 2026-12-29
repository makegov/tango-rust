//! Wire tests for resource routes: each method hits the path and query the API documents, and decodes the response shape the API actually serves.

use futures::TryStreamExt;
use httpmock::prelude::*;
use serde_json::json;
use std::time::Duration;
use tango::{
    BudgetAccountQuartersOptions, BudgetAccountRecipientsOptions, Client, EntityBudgetFlowsOptions,
    Error, GetDibbsOptions, GetEbuyRequestOptions, GetExclusionOptions, GetSbirOptions,
    ListBudgetAccountsOptions, ListDibbsAwardsOptions, ListDibbsRfpsOptions, ListDibbsRfqsOptions,
    ListEbuyRequestsOptions, ListExclusionsOptions, ListSbirSolicitationsOptions,
    ListSbirTopicsOptions,
};

fn utc(text: &str) -> Option<tango::chrono::DateTime<tango::chrono::Utc>> {
    tango::chrono::DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|t| t.with_timezone(&tango::chrono::Utc))
}

fn make_client(server: &MockServer) -> Client {
    Client::builder()
        .api_key("test-key")
        .base_url(server.base_url())
        .retries(0u32)
        .timeout(Duration::from_secs(5))
        .build()
        .expect("client")
}

fn query_of(req: &HttpMockRequest) -> Vec<(String, String)> {
    let mut q = req.query_params.clone().unwrap_or_default();
    q.sort();
    q
}

/// True when the request's query string is exactly `expected`, in any order.
fn query_is(req: &HttpMockRequest, expected: &[(&str, &str)]) -> bool {
    let mut want: Vec<(String, String)> = expected
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    want.sort();
    query_of(req) == want
}

fn page(results: serde_json::Value) -> serde_json::Value {
    json!({"count": 1, "next": null, "previous": null, "results": results})
}

#[tokio::test]
async fn get_department_decodes_integer_code() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/departments/97/");
            then.status(200).json_body(
                json!({"abbreviation": "DOD", "code": 97, "name": "Department of Defense"}),
            );
        })
        .await;
    let rec = make_client(&server)
        .get_department("97", None)
        .await
        .expect("decode");
    m.assert_async().await;
    assert_eq!(rec.code.as_deref(), Some("97"));
}

#[tokio::test]
async fn get_agency_decodes_string_code_with_integer_department_code() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/agencies/9700/");
            then.status(200).json_body(json!({
                "abbreviation": "DOD",
                "code": "9700",
                "department": {"code": 97, "name": "Department of Defense"},
                "name": "Department of Defense"
            }));
        })
        .await;
    let agency = make_client(&server)
        .get_agency("9700", None)
        .await
        .expect("decode");
    assert_eq!(agency.code.as_deref(), Some("9700"));
    assert_eq!(
        agency.department.as_ref().and_then(|d| d.code.as_deref()),
        Some("97")
    );
}

#[tokio::test]
async fn dibbs_routes() {
    let server = MockServer::start_async().await;
    let quote_list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/dibbs/rfqs/")
                .query_param("open", "false")
                .query_param("nsn", "5340-01-123-4567")
                .query_param("fsc", "5340");
            then.status(200).json_body(page(json!([{"uuid": "r1"}])));
        })
        .await;
    let proposal_list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/dibbs/rfps/")
                .query_param("buyer_code", "PB")
                .query_param("fsc", "6515|6530");
            then.status(200).json_body(page(json!([{"uuid": "p1"}])));
        })
        .await;
    let awards = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/dibbs/awards/")
                .query_param("awardee_cage", "1ABC5")
                .query_param("fsc", "5340");
            then.status(200).json_body(page(json!([{"uuid": "a1"}])));
        })
        .await;
    let get_award = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/dibbs/awards/a1/")
                .query_param("shape", "uuid");
            then.status(200).json_body(json!({"uuid": "a1"}));
        })
        .await;
    let c = make_client(&server);
    let p = c
        .list_dibbs_rfqs(
            ListDibbsRfqsOptions::builder()
                .open(false)
                .nsn("5340-01-123-4567")
                .fsc("5340")
                .build(),
        )
        .await
        .expect("rfqs");
    assert_eq!(p.results.len(), 1);
    c.list_dibbs_rfps(
        ListDibbsRfpsOptions::builder()
            .buyer_code("PB")
            .fsc("6515|6530")
            .build(),
    )
    .await
    .expect("rfps");
    c.list_dibbs_awards(
        ListDibbsAwardsOptions::builder()
            .awardee_cage("1ABC5")
            .fsc("5340")
            .build(),
    )
    .await
    .expect("awards");
    let rec = c
        .get_dibbs_award("a1", Some(GetDibbsOptions::builder().shape("uuid").build()))
        .await
        .expect("award");
    assert_eq!(rec.uuid.as_deref(), Some("a1"));
    quote_list.assert_async().await;
    proposal_list.assert_async().await;
    awards.assert_async().await;
    get_award.assert_async().await;
}

#[tokio::test]
async fn dibbs_rfq_parsed_filters_and_expands() {
    let server = MockServer::start_async().await;
    let list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/dibbs/rfqs/")
                .query_param("approved_source_cage_code", "1ABC5|2DEF6")
                .query_param("approved_part_number", "PN-100")
                .query_param("reference_cage_code", "3GHI7")
                .query_param("prior_awardee_cage_code", "4JKL8")
                .query_param(
                    "shape",
                    "uuid,details(*),approved_sources(*),reference_drawings(*),procurement_history(*),text(*)",
                );
            then.status(200).json_body(page(json!([{
                "uuid": "r1",
                "details": {
                    "buyer_code": "PB",
                    "clause_codes": ["IP056", "RA001"],
                    "delivery_days": 120,
                    "first_article_required": false,
                    "has_drawings": true,
                    "packaging": {"PRES MTHD": "10", "UNIT CONT": "BG"},
                },
                "approved_sources": [{"cage_code": "1ABC5", "company_name": "ACME", "part_number": "PN-100"}],
                "reference_drawings": [{"cage_code": "3GHI7", "drawing_kind": "BASIC", "drawing_number": "D-1"}],
                "procurement_history": [{
                    "award_date": "2026-03-04",
                    "cage_code": "4JKL8",
                    "contract_number": "SPE4A126P1234",
                    "quantity": 12.0,
                    "surplus": null,
                    "unit_cost": 41.5,
                }],
                "text": {"char_count": 68000, "page_count": 9, "extraction_status": "completed", "extracted_at": "2026-12-01T10:00:00Z"},
            }])));
        })
        .await;
    let get = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/dibbs/rfqs/r1/")
                .query_param("shape", "uuid,text(*)");
            then.status(200).json_body(json!({
                "uuid": "r1",
                "text": {"char_count": 11, "extracted_text": "QUOTE BY 1/5"},
            }));
        })
        .await;
    let c = make_client(&server);
    let p = c
        .list_dibbs_rfqs(
            ListDibbsRfqsOptions::builder()
                .approved_source_cage_code("1ABC5|2DEF6")
                .approved_part_number("PN-100")
                .reference_cage_code("3GHI7")
                .prior_awardee_cage_code("4JKL8")
                .shape("uuid,details(*),approved_sources(*),reference_drawings(*),procurement_history(*),text(*)")
                .build(),
        )
        .await
        .expect("rfqs");
    let rfq = &p.results[0];
    assert!(rfq.extra.is_empty(), "unmodeled keys: {:?}", rfq.extra);
    let details = rfq.details.as_ref().expect("details");
    assert_eq!(details.buyer_code.as_deref(), Some("PB"));
    assert_eq!(
        details.clause_codes.as_deref(),
        Some(&["IP056".to_string(), "RA001".to_string()][..])
    );
    assert_eq!(details.delivery_days, Some(120));
    assert_eq!(details.first_article_required, Some(false));
    assert_eq!(details.has_drawings, Some(true));
    assert_eq!(
        details.packaging,
        Some(json!({"PRES MTHD": "10", "UNIT CONT": "BG"}))
    );
    let sources = rfq.approved_sources.as_deref().expect("approved_sources");
    assert_eq!(sources[0].cage_code.as_deref(), Some("1ABC5"));
    assert_eq!(sources[0].company_name.as_deref(), Some("ACME"));
    assert_eq!(sources[0].part_number.as_deref(), Some("PN-100"));
    let drawings = rfq
        .reference_drawings
        .as_deref()
        .expect("reference_drawings");
    assert_eq!(drawings[0].drawing_kind.as_deref(), Some("BASIC"));
    assert_eq!(drawings[0].drawing_number.as_deref(), Some("D-1"));
    let history = rfq
        .procurement_history
        .as_deref()
        .expect("procurement_history");
    assert_eq!(
        history[0].award_date,
        tango::chrono::NaiveDate::from_ymd_opt(2026, 3, 4)
    );
    assert_eq!(history[0].contract_number.as_deref(), Some("SPE4A126P1234"));
    assert_eq!(history[0].quantity.as_deref(), Some("12.0"));
    assert_eq!(history[0].unit_cost.as_deref(), Some("41.5"));
    assert_eq!(history[0].surplus, None);
    let text = rfq.text.as_ref().expect("text");
    assert_eq!(text.char_count, Some(68000));
    assert_eq!(text.page_count, Some(9));
    assert_eq!(text.extraction_status.as_deref(), Some("completed"));
    assert_eq!(text.extracted_at, utc("2026-12-01T10:00:00Z"));
    assert_eq!(text.extracted_text, None);

    let one = c
        .get_dibbs_rfq(
            "r1",
            Some(GetDibbsOptions::builder().shape("uuid,text(*)").build()),
        )
        .await
        .expect("rfq");
    let text = one.text.expect("text");
    assert_eq!(text.extracted_text.as_deref(), Some("QUOTE BY 1/5"));
    assert_eq!(text.char_count, Some(11));
    list.assert_async().await;
    get.assert_async().await;
}

#[tokio::test]
async fn exclusion_routes() {
    let server = MockServer::start_async().await;
    let list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/exclusions/")
                .query_param("active", "true")
                .query_param("classification_type", "Firm");
            then.status(200)
                .json_body(page(json!([{"exclusion_key": "abc"}])));
        })
        .await;
    let get = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/exclusions/abc/");
            then.status(200).json_body(json!({"exclusion_key": "abc"}));
        })
        .await;
    let c = make_client(&server);
    c.list_exclusions(
        ListExclusionsOptions::builder()
            .active(true)
            .classification_type("Firm")
            .build(),
    )
    .await
    .expect("list");
    c.get_exclusion("abc", None::<GetExclusionOptions>)
        .await
        .expect("get");
    list.assert_async().await;
    get.assert_async().await;
}

#[tokio::test]
async fn sbir_routes() {
    let server = MockServer::start_async().await;
    let topics = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/sbir/topics/")
                .query_param("activity", "open");
            then.status(200)
                .json_body(page(json!([{"topic_id": "t1"}])));
        })
        .await;
    let topic = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/sbir/topics/t1/");
            then.status(200).json_body(json!({"topic_id": "t1"}));
        })
        .await;
    let sols = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/sbir/solicitations/")
                .query_param("out_of_cycle", "false");
            then.status(200)
                .json_body(page(json!([{"solicitation_id": "s1"}])));
        })
        .await;
    let sol = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/sbir/solicitations/s1/");
            then.status(200).json_body(json!({"solicitation_id": "s1"}));
        })
        .await;
    let c = make_client(&server);
    c.list_sbir_topics(ListSbirTopicsOptions::builder().activity("open").build())
        .await
        .expect("topics");
    c.get_sbir_topic("t1", None::<GetSbirOptions>)
        .await
        .expect("topic");
    c.list_sbir_solicitations(
        ListSbirSolicitationsOptions::builder()
            .out_of_cycle(false)
            .build(),
    )
    .await
    .expect("solicitations");
    c.get_sbir_solicitation("s1", None).await.expect("sol");
    topics.assert_async().await;
    topic.assert_async().await;
    sols.assert_async().await;
    sol.assert_async().await;
}

#[tokio::test]
async fn list_budget_accounts_filters_by_category_and_decodes_anomalies() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/budget/accounts/")
                .query_param("account_category__in", "budgetary,credit_financing");
            then.status(200).json_body(page(json!([{
                "federal_account_symbol": "020-4159",
                "account_category": "budgetary",
                "source_anomalies": [{
                    "code": "contract_exceeds_obligations",
                    "action": "capped",
                    "reported_value": 73_470_455_401.8,
                    "served_value": 4_748_670_061.77
                }]
            }])));
        })
        .await;
    let p = make_client(&server)
        .list_budget_accounts(
            ListBudgetAccountsOptions::builder()
                .account_category_in("budgetary,credit_financing")
                .build(),
        )
        .await
        .expect("list");
    m.assert_async().await;
    let row = &p.results[0];
    assert_eq!(row.account_category.as_deref(), Some("budgetary"));
    let anomalies = row.source_anomalies.as_deref().expect("anomalies");
    assert_eq!(anomalies[0].action.as_deref(), Some("capped"));
    assert_eq!(anomalies[0].served_value, Some(4_748_670_061.77));
}

#[tokio::test]
async fn list_budget_accounts_filters_and_reads_data_through_period() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/budget/accounts/")
                .query_param("data_through_period__gte", "3")
                .query_param("data_through_period__isnull", "false");
            then.status(200).json_body(page(json!([
                {"federal_account_symbol": "097-0100", "fiscal_year": 2026, "data_through_period": 9},
                {"federal_account_symbol": "097-4000", "fiscal_year": 2026, "data_through_period": null}
            ])));
        })
        .await;
    let p = make_client(&server)
        .list_budget_accounts(
            ListBudgetAccountsOptions::builder()
                .data_through_period_gte("3")
                .data_through_period_isnull(false)
                .build(),
        )
        .await
        .expect("list");
    m.assert_async().await;
    assert_eq!(p.results[0].data_through_period, Some(9));
    assert_eq!(p.results[1].data_through_period, None);
}

#[tokio::test]
async fn budget_sub_routes_send_their_own_filters() {
    let server = MockServer::start_async().await;
    let quarters = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/budget/accounts/123/quarters/")
                .query_param("tas", "097-2021/2022-0100");
            then.status(200).json_body(json!({
                "count": 1, "next": null, "previous": null,
                "results": [{"tas": "097-2021/2022-0100", "quarter": 1}],
                "federal_account_symbol": "097-0100",
                "fiscal_year": 2022
            }));
        })
        .await;
    let recipients = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/budget/accounts/123/recipients/")
                .query_param("funding_organization_id", "org-uuid");
            then.status(200)
                .json_body(page(json!([{"recipient_id": "UEI1"}])));
        })
        .await;
    let flows = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/UEI1/budget-flows/")
                .query_param("fiscal_year", "2024");
            then.status(200)
                .json_body(page(json!([{"federal_account_symbol": "097-0100"}])));
        })
        .await;
    let c = make_client(&server);
    let q = c
        .get_budget_account_quarters(
            "123",
            Some(
                BudgetAccountQuartersOptions::builder()
                    .tas("097-2021/2022-0100")
                    .build(),
            ),
        )
        .await
        .expect("quarters");
    assert_eq!(q.results.len(), 1);
    c.get_budget_account_recipients(
        "123",
        Some(
            BudgetAccountRecipientsOptions::builder()
                .funding_organization_id("org-uuid")
                .build(),
        ),
    )
    .await
    .expect("recipients");
    c.get_entity_budget_flows(
        "UEI1",
        Some(
            EntityBudgetFlowsOptions::builder()
                .fiscal_year(2024u32)
                .build(),
        ),
    )
    .await
    .expect("flows");
    quarters.assert_async().await;
    recipients.assert_async().await;
    flows.assert_async().await;
}

#[tokio::test]
async fn singleton_detail_routes() {
    let server = MockServer::start_async().await;
    let paths = [
        "/api/contracts/K1/",
        "/api/opportunities/O1/",
        "/api/notices/N1/",
        "/api/forecasts/42/",
        "/api/grants/G1/",
        "/api/subawards/S1/",
        "/api/budget/accounts/123/",
    ];
    let mut mocks = Vec::new();
    for p in paths {
        mocks.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(p);
                    then.status(200).json_body(json!({"ok": true}));
                })
                .await,
        );
    }
    let c = make_client(&server);
    c.get_contract("K1", None).await.expect("contract");
    c.get_opportunity("O1", None).await.expect("opportunity");
    c.get_notice("N1", None).await.expect("notice");
    c.get_forecast("42", None).await.expect("forecast");
    c.get_grant("G1", None).await.expect("grant");
    c.get_subaward("S1", None).await.expect("subaward");
    c.get_budget_account("123", None).await.expect("budget");
    for m in &mocks {
        m.assert_async().await;
    }
}

#[tokio::test]
async fn contract_sub_routes() {
    let server = MockServer::start_async().await;
    let subs = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/K1/subawards/");
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let txns = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/K1/transactions/");
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    c.list_contract_subawards("K1", None).await.expect("subs");
    c.list_contract_transactions("K1", None)
        .await
        .expect("txns");
    subs.assert_async().await;
    txns.assert_async().await;
}

#[tokio::test]
async fn transaction_routes_and_the_expand_decode_action_type_into_one_type() {
    let server = MockServer::start_async().await;
    let _txns = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/K1/transactions/");
            then.status(200).json_body(page(json!([{
                "modification_number": "P00001",
                "transaction_date": "2024-03-31",
                "obligated": "1250.75",
                "description": "FUNDING ACTION",
                "action_type": {"code": "M", "description": "Other Administrative Action"}
            }])));
        })
        .await;
    let got = make_client(&server)
        .list_contract_transactions("K1", None)
        .await
        .expect("txns");
    let tx = &got.results[0];
    let action = tx.action_type.as_ref().expect("action_type");
    assert_eq!(action.code.as_deref(), Some("M"));
    assert_eq!(
        action.description.as_deref(),
        Some("Other Administrative Action")
    );
    assert_eq!(tx.obligated, Some(1250.75));
    assert!(tx.extra.is_empty());

    let rec: tango::models::ContractRecord =
        serde_json::from_value(json!({"transactions": [{"action_type": "M"}]})).expect("decode");
    let expanded = rec.transactions.expect("transactions");
    let bare = expanded[0].action_type.as_ref().expect("action_type");
    assert_eq!(bare.code.as_deref(), Some("M"));
    assert_eq!(bare.description, None);
}

#[tokio::test]
async fn metrics_decode_the_owner_and_rows() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/naics/541512/metrics/12/month/");
            then.status(200).json_body(json!({
                "count": 1,
                "description": "Aggregated award totals for NAICS code 541512",
                "naics_code": {"code": 541_512, "description": "Computer Systems Design Services"},
                "results": [{"year": 2024, "month": 3, "department": 97, "awards_obligated": 1250, "awards_count": "4"}]
            }));
        })
        .await;
    let got = make_client(&server)
        .get_naics_metrics("541512", 12, "month", None)
        .await
        .expect("metrics");
    assert_eq!(
        got.naics_code.as_ref().and_then(|c| c.code.as_deref()),
        Some("541512")
    );
    let row = &got.results.as_ref().expect("results")[0];
    assert_eq!((row.year, row.month), (Some(2024), Some(3)));
    assert_eq!(row.department.as_deref(), Some("97"));
    assert_eq!(row.awards_obligated, Some(1250.0));
    assert_eq!(row.awards_count, Some(4));
    assert!(got.extra.is_empty() && row.extra.is_empty());
}

#[tokio::test]
async fn ebuy_routes() {
    let server = MockServer::start_async().await;
    let list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/ebuy/requests/")
                .query_param("status", "Open")
                .query_param("sin", "54151S")
                .query_param("ordering", "-close_date");
            then.status(200)
                .json_body(page(json!([{"rfq_id": "RFQ1835158"}])));
        })
        .await;
    let get = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/ebuy/requests/RFQ1835158/")
                .query_param("shape", "rfq_id,attachments(*)");
            then.status(200).json_body(json!({
                "rfq_id": "RFQ1835158",
                "attachments": [{"doc_seq_num": 1, "is_link": false}]
            }));
        })
        .await;
    let access = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/ebuy/access/");
            then.status(200).json_body(json!({
                "enabled": false,
                "reason": "tier_required",
                "contracts": []
            }));
        })
        .await;
    let c = make_client(&server);
    let p = c
        .list_ebuy_requests(
            ListEbuyRequestsOptions::builder()
                .status("Open")
                .sin("54151S")
                .ordering("-close_date")
                .build(),
        )
        .await
        .expect("list");
    assert_eq!(p.results.len(), 1);
    let rec = c
        .get_ebuy_request(
            "RFQ1835158",
            Some(
                GetEbuyRequestOptions::builder()
                    .shape("rfq_id,attachments(*)")
                    .build(),
            ),
        )
        .await
        .expect("get");
    assert_eq!(rec.rfq_id.as_deref(), Some("RFQ1835158"));
    let a = c.get_ebuy_access().await.expect("access");
    assert!(!a.enabled);
    assert_eq!(a.reason.as_deref(), Some("tier_required"));
    list.assert_async().await;
    get.assert_async().await;
    access.assert_async().await;
}

#[tokio::test]
async fn ebuy_request_named_extracted_text_leaf_passes_through() {
    let shape = "rfq_id,attachments(doc_seq_num,doc_name,extracted_text)";
    let server = MockServer::start_async().await;
    let get = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/ebuy/requests/RFQ1835158/")
                .query_param("shape", shape);
            then.status(200).json_body(json!({
                "rfq_id": "RFQ1835158",
                "attachments": [
                    {"doc_seq_num": 1, "doc_name": "sow.pdf", "extracted_text": "Statement of work"},
                    {"doc_seq_num": 2, "doc_name": "portal link"}
                ]
            }));
        })
        .await;
    let rec = make_client(&server)
        .get_ebuy_request(
            "RFQ1835158",
            Some(GetEbuyRequestOptions::builder().shape(shape).build()),
        )
        .await
        .expect("get");
    get.assert_async().await;
    let attachments = rec.attachments.as_deref().expect("attachments");
    assert_eq!(
        attachments[0].extracted_text.as_deref(),
        Some("Statement of work")
    );
    assert!(attachments[1].extracted_text.is_none());
}

#[tokio::test]
async fn ebuy_attachment_url_returns_redirect_target_without_following_it() {
    let server = MockServer::start_async().await;
    let target = server.url("/presigned/doc.pdf?X-Amz-Signature=abc");
    let download = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/ebuy/requests/RFQ1835158/attachments/2/download/")
                .header("X-API-KEY", "test-key");
            then.status(302).header("Location", target.as_str());
        })
        .await;
    let presigned = server
        .mock_async(|when, then| {
            when.method(GET).path("/presigned/doc.pdf");
            then.status(200).body("%PDF");
        })
        .await;
    let url = make_client(&server)
        .get_ebuy_attachment_url("RFQ1835158", 2)
        .await
        .expect("url");
    assert_eq!(url, target);
    download.assert_async().await;
    presigned.assert_hits_async(0).await;
}

#[tokio::test]
async fn ebuy_attachment_url_resolves_a_relative_location() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/ebuy/requests/RFQ1/attachments/1/download/");
            then.status(302).header("Location", "/files/doc.pdf");
        })
        .await;
    let url = make_client(&server)
        .get_ebuy_attachment_url("RFQ1", 1)
        .await
        .expect("url");
    assert_eq!(url, server.url("/files/doc.pdf"));
}

#[tokio::test]
async fn ebuy_attachment_url_surfaces_the_link_of_a_link_entry() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/ebuy/requests/RFQ1/attachments/3/download/");
            then.status(400).json_body(json!({
                "detail": "This entry is an external link, not a stored document.",
                "url": "https://example.test/spec"
            }));
        })
        .await;
    let err = make_client(&server)
        .get_ebuy_attachment_url("RFQ1", 3)
        .await
        .unwrap_err();
    match err {
        Error::ExternalLink { url, .. } => assert_eq!(url, "https://example.test/spec"),
        other => panic!("expected ExternalLink, got {other:?}"),
    }
}

#[tokio::test]
async fn ebuy_attachment_url_maps_uncaptured_document_to_not_found() {
    let server = MockServer::start_async().await;
    let _m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/ebuy/requests/RFQ1/attachments/4/download/");
            then.status(404).json_body(json!({
                "detail": "The document for this attachment has not been captured yet."
            }));
        })
        .await;
    let err = make_client(&server)
        .get_ebuy_attachment_url("RFQ1", 4)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::NotFound { .. }), "{err:?}");
}

#[tokio::test]
async fn list_pages_carry_their_own_count_type_and_meta() {
    let server = MockServer::start_async().await;
    let contracts = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/");
            then.status(200)
                .header("X-Results-CountType", "approximate")
                .json_body(json!({
                    "count": 125_000,
                    "next": null,
                    "previous": null,
                    "results": [{"key": "K1"}],
                    "meta": {"resolved_filters": {"awarding_agency": [
                        {"token": "DOD", "matched_by": "alias"},
                        {"token": "nope"}
                    ]}}
                }));
        })
        .await;
    let naics = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/naics/");
            then.status(200)
                .header("X-Results-CountType", "exact")
                .json_body(page(json!([{"code": "541512"}])));
        })
        .await;
    let c = make_client(&server);
    let (p_contracts, p_naics) = tokio::join!(
        c.list_contracts(tango::ListContractsOptions::builder().build()),
        c.list_naics(tango::ListNaicsOptions::builder().build()),
    );
    let p_contracts = p_contracts.expect("contracts");
    let p_naics = p_naics.expect("naics");
    contracts.assert_async().await;
    naics.assert_async().await;
    assert_eq!(p_contracts.count_type.as_deref(), Some("approximate"));
    assert_eq!(p_naics.count_type.as_deref(), Some("exact"));
    let resolved = &p_contracts.meta.as_ref().expect("meta")["resolved_filters"]["awarding_agency"];
    assert_eq!(resolved[0]["matched_by"], json!("alias"));
    assert!(resolved[1].get("matched_by").is_none());
    assert!(p_naics.meta.is_none());
}

#[tokio::test]
async fn federal_register_routes() {
    let server = MockServer::start_async().await;
    let list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/federal_register/")
                .query_param("document_number", "2016-31922")
                .query_param("type", "Rule")
                .query_param("comments_open", "false");
            then.status(200).json_body(page(json!([{
                "uuid": "0b6c7f0e-7e0a-4c43-9c8a-1f3f6c1d2e3a",
                "document_number": "2016-31922"
            }])));
        })
        .await;
    let get = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/federal_register/0b6c7f0e-7e0a-4c43-9c8a-1f3f6c1d2e3a/")
                .query_param("shape", "uuid,title,full_text");
            then.status(200).json_body(json!({
                "uuid": "0b6c7f0e-7e0a-4c43-9c8a-1f3f6c1d2e3a",
                "title": "Air Plan Approval",
                "full_text": "ENVIRONMENTAL PROTECTION AGENCY ..."
            }));
        })
        .await;
    let c = make_client(&server);
    let p = c
        .list_federal_register_documents(
            tango::ListFederalRegisterDocumentsOptions::builder()
                .document_number("2016-31922")
                .r#type("Rule")
                .comments_open(false)
                .build(),
        )
        .await
        .expect("list");
    let uuid = p.results[0].uuid.clone().expect("uuid");
    let doc = c
        .get_federal_register_document(
            &uuid,
            Some(
                tango::GetFederalRegisterDocumentOptions::builder()
                    .shape("uuid,title,full_text")
                    .build(),
            ),
        )
        .await
        .expect("get");
    list.assert_async().await;
    get.assert_async().await;
    assert_eq!(doc.title.as_deref(), Some("Air Plan Approval"));
}

#[tokio::test]
async fn award_announcement_routes() {
    let uuid = "7d1e3a5c-2b4f-5a6e-8c0d-9f1b3d5e7a9c";
    let server = MockServer::start_async().await;
    let list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/news/award_announcements/")
                .query_param("source", "makegov_generated")
                .query_param("piid", "N00019-25-C-0070")
                .query_param("small_business", "false")
                .query_param("ordering", "-amount");
            then.status(200).json_body(page(json!([{
                "uuid": uuid,
                "source": "makegov_generated"
            }])));
        })
        .await;
    let get = server
        .mock_async(|when, then| {
            when.method(GET)
                .path(format!("/api/news/award_announcements/{uuid}/"))
                .query_param("shape", "uuid,awardees(name,uei),organization(agency_name)");
            then.status(200).json_body(json!({
                "uuid": uuid,
                "awardees": [{"name": "Example Systems Corp.", "uei": null}],
                "organization": {"agency_name": "Department of the Navy"}
            }));
        })
        .await;
    let c = make_client(&server);
    let p = c
        .list_award_announcements(
            tango::ListAwardAnnouncementsOptions::builder()
                .source("makegov_generated")
                .piid("N00019-25-C-0070")
                .small_business(false)
                .ordering("-amount")
                .build(),
        )
        .await
        .expect("list");
    let rec = c
        .get_award_announcement(
            p.results[0].uuid.as_deref().expect("uuid"),
            Some(
                tango::GetAwardAnnouncementOptions::builder()
                    .shape("uuid,awardees(name,uei),organization(agency_name)")
                    .build(),
            ),
        )
        .await
        .expect("get");
    list.assert_async().await;
    get.assert_async().await;
    assert_eq!(
        rec.awardees.as_deref().and_then(|a| a[0].name.as_deref()),
        Some("Example Systems Corp.")
    );
    assert_eq!(
        rec.organization
            .as_ref()
            .and_then(|o| o.agency_name.as_deref()),
        Some("Department of the Navy")
    );
}

#[tokio::test]
async fn iterate_award_announcements_walks_pages_keeping_filters() {
    let server = MockServer::start_async().await;
    let path = "/api/news/award_announcements/";
    let next = server.url(format!("{path}?source=official_release&page=2"));
    let second = server
        .mock_async(|when, then| {
            when.method(GET)
                .path(path)
                .query_param("source", "official_release")
                .query_param("page", "2");
            then.status(200).json_body(json!({
                "count": 2, "next": null, "previous": null, "results": [{"uuid": "b"}]
            }));
        })
        .await;
    let first = server
        .mock_async(|when, then| {
            when.method(GET)
                .path(path)
                .query_param("source", "official_release");
            then.status(200).json_body(json!({
                "count": 2, "next": next, "previous": null, "results": [{"uuid": "a"}]
            }));
        })
        .await;
    let rows: Vec<_> = make_client(&server)
        .iterate_award_announcements(
            tango::ListAwardAnnouncementsOptions::builder()
                .source("official_release")
                .build(),
        )
        .try_collect()
        .await
        .expect("walk");
    first.assert_async().await;
    second.assert_async().await;
    let uuids: Vec<_> = rows.iter().map(|r| r.uuid.as_deref()).collect();
    assert_eq!(uuids, vec![Some("a"), Some("b")]);
}

#[tokio::test]
async fn opportunity_award_fields_and_attachment_status_pass_through() {
    let shape = "opportunity_id,awarded,award_count,awards(notice_id,awardee_uei),meta(files_count,links_count),attachments(name,extraction_status)";
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/opportunities/")
                .query_param("awarded", "true")
                .query_param("awardee_uei", "ABCDEF123456")
                .query_param("shape", shape);
            then.status(200).json_body(page(json!([{
                "opportunity_id": "o-1",
                "awarded": true,
                "award_count": 12,
                "awards": [{"notice_id": "n-9", "awardee_uei": "ABCDEF123456"}],
                "meta": {"files_count": 2, "links_count": null},
                "attachments": [
                    {"name": "sow.pdf", "extraction_status": "completed"},
                    {"name": "scan.tif", "extraction_status": "unsupported"}
                ]
            }])));
        })
        .await;
    let p = make_client(&server)
        .list_opportunities(
            tango::ListOpportunitiesOptions::builder()
                .awarded(true)
                .awardee_uei("ABCDEF123456")
                .shape(shape)
                .build(),
        )
        .await
        .expect("list");
    m.assert_async().await;
    let row = &p.results[0];
    assert_eq!(row.awarded, Some(true));
    assert_eq!(row.award_count, Some(12));
    let awards = row.awards.as_deref().expect("awards");
    assert_eq!(awards[0].awardee_uei.as_deref(), Some("ABCDEF123456"));
    let meta = row.meta.as_ref().expect("meta");
    assert_eq!(meta.files_count, Some(2));
    assert_eq!(meta.links_count, None);
    assert_eq!(
        row.attachments.as_deref().expect("attachments")[1]
            .extraction_status
            .as_deref(),
        Some("unsupported")
    );
}

#[tokio::test]
async fn contract_obligations_by_fiscal_year_decode_from_a_list_row() {
    let shape = "key,obligations_by_fiscal_year(fiscal_year,obligated)";
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .query_param("uei", "UEI1|UEI2")
                .query_param("commercial_item_acquisition_procedures", "A|E")
                .query_param("shape", shape);
            then.status(200).json_body(page(json!([{
                "key": "CONT_AWD_1",
                "obligations_by_fiscal_year": [
                    {"fiscal_year": 2025, "obligated": 1000.0},
                    {"fiscal_year": 2026, "obligated": -50.25}
                ]
            }])));
        })
        .await;
    let p = make_client(&server)
        .list_contracts(
            tango::ListContractsOptions::builder()
                .recipient_uei("UEI1|UEI2")
                .commercial_item_acquisition_procedures("A|E")
                .shape(shape)
                .build(),
        )
        .await
        .expect("list");
    m.assert_async().await;
    let years = p.results[0]
        .obligations_by_fiscal_year
        .as_deref()
        .expect("present");
    assert_eq!(years[1].fiscal_year, Some(2026));
    assert_eq!(years[1].obligated, Some(-50.25));
}

fn ebuy_row(request_id: &str) -> serde_json::Value {
    json!({
        "domain": "ebuy",
        "request_id": request_id,
        "request_type": "RFQ",
        "title": "Cloud migration support",
        "description": "Migrate three workloads.",
        "set_aside_type": "Small Business",
        "contract_type": "Firm Fixed Price",
        "award_method": "Best Value",
        "reference_number": "47QTCA-26-Q-0001",
        "buyer_name": "Jane Buyer",
        "buyer_department": "General Services Administration",
        "buyer_agency": "Federal Acquisition Service",
        "posted_at": "2026-11-02T14:30:00Z",
        "closes_at": "2026-11-20T21:00:00Z",
        "new_field": "kept"
    })
}

#[tokio::test]
async fn ebuy_opportunity_rows_decode_typed() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/opportunities/");
            then.status(200)
                .json_body(page(json!([ebuy_row("RFQ1835158")])));
        })
        .await;
    let p = make_client(&server)
        .list_opportunities(tango::ListOpportunitiesOptions::builder().build())
        .await
        .expect("list");
    m.assert_async().await;
    assert!(p.upstream_warnings.is_none());
    let op = tango::models::EbuyOpportunity::from_opportunity(&p.results[0])
        .expect("decode")
        .expect("ebuy row");
    assert_eq!(op.domain, "ebuy");
    assert_eq!(op.request_id.as_deref(), Some("RFQ1835158"));
    assert_eq!(op.request_type.as_deref(), Some("RFQ"));
    assert_eq!(op.title.as_deref(), Some("Cloud migration support"));
    assert_eq!(op.description.as_deref(), Some("Migrate three workloads."));
    assert_eq!(op.set_aside_type.as_deref(), Some("Small Business"));
    assert_eq!(op.contract_type.as_deref(), Some("Firm Fixed Price"));
    assert_eq!(op.award_method.as_deref(), Some("Best Value"));
    assert_eq!(op.reference_number.as_deref(), Some("47QTCA-26-Q-0001"));
    assert_eq!(op.buyer_name.as_deref(), Some("Jane Buyer"));
    assert_eq!(
        op.buyer_department.as_deref(),
        Some("General Services Administration")
    );
    assert_eq!(
        op.buyer_agency.as_deref(),
        Some("Federal Acquisition Service")
    );
    assert_eq!(op.posted_at, utc("2026-11-02T14:30:00Z"));
    assert_eq!(op.closes_at, utc("2026-11-20T21:00:00Z"));
    assert_eq!(op.extra.get("new_field"), Some(&json!("kept")));
}

#[tokio::test]
async fn combined_opportunity_listing_keeps_sam_rows_raw_and_order() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/opportunities/")
                .query_param("shape", "opportunity_id,title");
            then.status(200).json_body(json!({
                "count": null,
                "next": null,
                "previous": null,
                "upstream_warnings": ["ebuy: unavailable"],
                "results": [
                    {
                        "domain": "sam",
                        "opportunity_id": "o-1",
                        "title": "Janitorial services",
                        "office": {"office_code": "W912DY"},
                        "response_deadline": "2026-12-01T17:00:00Z",
                        "sam_url": "https://sam.gov/opp/o-1/view"
                    },
                    {"domain": "sam", "notice_id": "n-2", "title": "Sources sought"},
                    ebuy_row("RFQ2")
                ]
            }));
        })
        .await;
    let p = make_client(&server)
        .list_opportunities(
            tango::ListOpportunitiesOptions::builder()
                .shape("opportunity_id,title")
                .build(),
        )
        .await
        .expect("list");
    m.assert_async().await;
    assert_eq!(
        p.upstream_warnings,
        Some(vec!["ebuy: unavailable".to_string()])
    );
    assert_eq!(p.results.len(), 3);
    assert_eq!(p.results[0].extra.get("domain"), Some(&json!("sam")));
    assert_eq!(
        p.results[0].sam_url.as_deref(),
        Some("https://sam.gov/opp/o-1/view")
    );
    assert_eq!(p.results[1].extra.get("domain"), Some(&json!("sam")));
    assert_eq!(p.results[1].extra.get("notice_id"), Some(&json!("n-2")));
    for sam in &p.results[..2] {
        assert!(tango::models::EbuyOpportunity::from_opportunity(sam)
            .expect("not an error")
            .is_none());
    }
    let op = tango::models::EbuyOpportunity::from_opportunity(&p.results[2])
        .expect("decode")
        .expect("ebuy row");
    assert_eq!(op.request_id.as_deref(), Some("RFQ2"));
}

#[tokio::test]
async fn plain_opportunity_listing_is_unchanged() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/opportunities/")
                .query_param("shape", "opportunity_id,title");
            then.status(200).json_body(json!({
                "count": 2,
                "next": null,
                "previous": null,
                "results": [
                    {"opportunity_id": "o-1", "title": "Janitorial services"},
                    {"opportunity_id": "o-2", "title": "Grounds maintenance"}
                ]
            }));
        })
        .await;
    let p = make_client(&server)
        .list_opportunities(
            tango::ListOpportunitiesOptions::builder()
                .shape("opportunity_id,title")
                .build(),
        )
        .await
        .expect("list");
    m.assert_async().await;
    assert_eq!(p.count, 2);
    assert!(p.upstream_warnings.is_none());
    assert_eq!(
        serde_json::to_value(&p.results[0]).expect("encode"),
        json!({"opportunity_id": "o-1", "title": "Janitorial services"})
    );
    assert!(
        tango::models::EbuyOpportunity::from_opportunity(&p.results[1])
            .expect("not an error")
            .is_none()
    );
}

async fn mock_assistance_group<'a>(server: &'a MockServer, group: &str) -> [httpmock::Mock<'a>; 4] {
    let base = format!("/api/assistance/{group}");
    let key = format!("ASST_NON_{group}_069");
    let list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path(format!("{base}/"))
                .query_param("cfda_number", "20.823|93.778")
                .query_param("pop_state", "AL")
                .query_param("obligated_gte", "1000")
                .query_param("ordering", "-pragmatic_obligations");
            then.status(200)
                .header("X-Results-CountType", "approximate")
                .json_body(json!({
                    "count": 5_759_909,
                    "next": format!("{}{base}/?cursor=C2", server.base_url()),
                    "previous": null,
                    "cursor": "C2",
                    "previous_cursor": null,
                    "results": [{"key": key, "assistance_type": {"code": "F001", "description": "Grant"}}]
                }));
        })
        .await;
    let get = server
        .mock_async(|when, then| {
            when.method(GET)
                .path(format!("{base}/{key}/"))
                .query_param("shape", "key,assistance_type,listings(*)");
            then.status(200).json_body(json!({
                "key": key,
                "assistance_type": "F001",
                "listings": [{"cfda_number": "20.823", "is_primary": true}]
            }));
        })
        .await;
    let transactions = server
        .mock_async(|when, then| {
            when.method(GET)
                .path(format!("{base}/{key}/transactions/"))
                .query_param("page", "2")
                .query_param("limit", "50");
            then.status(200).json_body(page(json!([{
                "key": "6938_693JF72640002_-NONE-_20.823_-NONE-",
                "action_type": "A1",
                "obligated": 2_000_000.0,
                "action_date_fiscal_year": 2027
            }])));
        })
        .await;
    let listings = server
        .mock_async(|when, then| {
            when.method(GET).path(format!("{base}/{key}/listings/"));
            then.status(200).json_body(page(json!([{
                "cfda_number": "20.823",
                "is_primary": true,
                "pragmatic_obligations": 2_000_000.0,
                "transactions_count": 1
            }])));
        })
        .await;
    [list, get, transactions, listings]
}

#[tokio::test]
async fn assistance_routes() {
    let server = MockServer::start_async().await;
    let c = make_client(&server);
    let filters = || {
        tango::ListAssistanceAwardsOptions::builder()
            .cfda_number("20.823|93.778")
            .pop_state("AL")
            .obligated_gte("1000")
            .ordering("-pragmatic_obligations")
            .build()
    };
    let get_opts = || {
        Some(
            tango::GetAssistanceAwardOptions::builder()
                .shape("key,assistance_type,listings(*)")
                .build(),
        )
    };
    let tx_opts = || {
        Some(
            tango::AssistanceSubresourceOptions::builder()
                .page(2u32)
                .limit(50u32)
                .build(),
        )
    };

    for group in ["grants", "loans", "direct_payments", "other"] {
        let mocks = mock_assistance_group(&server, group).await;
        let key = format!("ASST_NON_{group}_069");
        let (list, award, transactions, listings) = match group {
            "grants" => (
                c.list_assistance_grants(filters()).await,
                c.get_assistance_grant(&key, get_opts()).await,
                c.list_assistance_grant_transactions(&key, tx_opts()).await,
                c.list_assistance_grant_listings(&key, None).await,
            ),
            "loans" => (
                c.list_assistance_loans(filters()).await,
                c.get_assistance_loan(&key, get_opts()).await,
                c.list_assistance_loan_transactions(&key, tx_opts()).await,
                c.list_assistance_loan_listings(&key, None).await,
            ),
            "direct_payments" => (
                c.list_assistance_direct_payments(filters()).await,
                c.get_assistance_direct_payment(&key, get_opts()).await,
                c.list_assistance_direct_payment_transactions(&key, tx_opts())
                    .await,
                c.list_assistance_direct_payment_listings(&key, None).await,
            ),
            _ => (
                c.list_assistance_other(filters()).await,
                c.get_assistance_other(&key, get_opts()).await,
                c.list_assistance_other_transactions(&key, tx_opts()).await,
                c.list_assistance_other_listings(&key, None).await,
            ),
        };
        for m in &mocks {
            m.assert_async().await;
        }

        let list = list.expect("list");
        assert_eq!(list.count_type.as_deref(), Some("approximate"), "{group}");
        assert_eq!(list.cursor.as_deref(), Some("C2"), "{group}");
        let row = &list.results[0];
        assert_eq!(row.key.as_deref(), Some(key.as_str()));
        assert_eq!(
            row.assistance_type
                .as_ref()
                .and_then(|t| t.description.as_deref()),
            Some("Grant")
        );

        let award = award.expect("get");
        assert_eq!(award.key.as_deref(), Some(key.as_str()));
        assert_eq!(
            award.assistance_type.and_then(|t| t.code).as_deref(),
            Some("F001")
        );
        let expanded = award.listings.as_deref().expect("listings expand");
        assert_eq!(expanded[0].cfda_number.as_deref(), Some("20.823"));
        assert_eq!(expanded[0].is_primary, Some(true));

        let transactions = transactions.expect("transactions");
        assert_eq!(transactions.results[0].action_type.as_deref(), Some("A1"));
        assert_eq!(transactions.results[0].obligated, Some(2_000_000.0));
        assert_eq!(transactions.results[0].action_date_fiscal_year, Some(2027));

        let listings = listings.expect("listings");
        assert_eq!(listings.results[0].is_primary, Some(true));
        assert_eq!(listings.results[0].pragmatic_obligations, Some(2_000_000.0));
        assert_eq!(listings.results[0].transactions_count, Some(1));
    }
}

#[tokio::test]
async fn iterate_assistance_follows_the_cursor_and_keeps_filters() {
    use futures::TryStreamExt;

    let server = MockServer::start_async().await;
    let second = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/assistance/loans/")
                .query_param("cursor", "C2")
                .query_param("uei", "HS97F2C9NME3")
                .matches(|req| !req.query_params.iter().flatten().any(|(k, _)| k == "page"));
            then.status(200).json_body(json!({
                "count": 3,
                "next": null,
                "previous": null,
                "cursor": null,
                "results": [{"key": "L3"}]
            }));
        })
        .await;
    let first = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/assistance/loans/")
                .query_param("uei", "HS97F2C9NME3");
            then.status(200).json_body(json!({
                "count": 3,
                "next": format!("{}/api/assistance/loans/?uei=HS97F2C9NME3&cursor=C2", server.base_url()),
                "previous": null,
                "cursor": "C2",
                "results": [{"key": "L1"}, {"key": "L2"}]
            }));
        })
        .await;

    let keys: Vec<String> = make_client(&server)
        .iterate_assistance_loans(
            tango::ListAssistanceAwardsOptions::builder()
                .uei("HS97F2C9NME3")
                .build(),
        )
        .map_ok(|r| r.key.expect("key"))
        .try_collect()
        .await
        .expect("stream");
    assert_eq!(keys, vec!["L1", "L2", "L3"]);
    first.assert_hits_async(1).await;
    second.assert_hits_async(1).await;
}

#[tokio::test]
async fn list_api_keys_decodes_the_bare_array() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/api-keys/")
                .matches(|req| req.query_params.as_ref().map_or(true, Vec::is_empty));
            then.status(200).json_body(json!([
                {"name": "default", "key": "abc...", "created": "2026-01-02T03:04:05Z", "is_active": true},
                {"name": "ci", "key": "def...", "created": "2026-02-03T04:05:06Z", "is_active": false}
            ]));
        })
        .await;
    let keys = make_client(&server).list_api_keys().await.expect("decode");
    m.assert_async().await;
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[1].name.as_deref(), Some("ci"));
    assert_eq!(keys[1].is_active, Some(false));
    assert_eq!(keys[1].created, utc("2026-02-03T04:05:06Z"));
}

#[tokio::test]
async fn validate_decodes_string_errors() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(POST)
                .path("/api/validate/")
                .json_body(json!({"type": "piid", "value": "W91"}));
            then.status(200).json_body(json!({
                "result": "not_valid",
                "type": "piid",
                "value": "W91",
                "errors": ["PIID must be 13 to 17 characters"]
            }));
        })
        .await;
    let r = make_client(&server)
        .validate(tango::models::ValidateInput {
            kind: tango::models::ValidateInputType::Piid,
            value: "W91".into(),
        })
        .await
        .expect("decode");
    m.assert_async().await;
    assert_eq!(r.result, "not_valid");
    assert_eq!(
        r.errors,
        vec!["PIID must be 13 to 17 characters".to_string()]
    );
}

#[tokio::test]
async fn extra_replaces_a_first_class_param() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .query_param("awarding_agency", "9700")
                .matches(|req| {
                    query_of(req)
                        .iter()
                        .filter(|(k, _)| k == "awarding_agency")
                        .count()
                        == 1
                });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let mut extra = std::collections::BTreeMap::new();
    extra.insert("awarding_agency".to_string(), "9700".to_string());
    make_client(&server)
        .list_contracts(
            tango::ListContractsOptions::builder()
                .awarding_agency("1700")
                .extra(extra)
                .build(),
        )
        .await
        .expect("list");
    m.assert_async().await;
}

#[tokio::test]
async fn retrieves_send_only_shaping_params() {
    let server = MockServer::start_async().await;
    let mut mocks = Vec::new();
    for path in [
        "/api/contracts/C1/",
        "/api/budget/accounts/7/",
        "/api/subawards/S1/",
        "/api/opportunities/O1/",
        "/api/notices/N1/",
        "/api/forecasts/F1/",
        "/api/grants/G1/",
    ] {
        mocks.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path).matches(|req| {
                        query_is(req, &[("shape", "key"), ("flat", "true"), ("joiner", "__")])
                    });
                    then.status(200).json_body(json!({"key": "x"}));
                })
                .await,
        );
    }
    let c = make_client(&server);
    macro_rules! opts {
        ($ty:ty) => {
            Some(
                <$ty>::builder()
                    .shape("key")
                    .flat(true)
                    .joiner("__")
                    .build(),
            )
        };
    }
    c.get_contract("C1", opts!(tango::GetContractOptions))
        .await
        .expect("contract");
    c.get_budget_account("7", opts!(tango::GetBudgetAccountOptions))
        .await
        .expect("budget");
    c.get_subaward("S1", opts!(tango::GetSubawardOptions))
        .await
        .expect("subaward");
    c.get_opportunity("O1", opts!(tango::GetOpportunityOptions))
        .await
        .expect("opportunity");
    c.get_notice("N1", opts!(tango::GetNoticeOptions))
        .await
        .expect("notice");
    c.get_forecast("F1", opts!(tango::GetForecastOptions))
        .await
        .expect("forecast");
    c.get_grant("G1", opts!(tango::GetGrantOptions))
        .await
        .expect("grant");
    for m in mocks {
        m.assert_async().await;
    }
}

#[tokio::test]
async fn transaction_lists_send_only_page_and_limit() {
    let server = MockServer::start_async().await;
    let contract = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/K1/transactions/")
                .matches(|req| query_is(req, &[("page", "2"), ("limit", "200")]));
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let idv = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/idvs/I1/transactions/")
                .matches(|req| query_is(req, &[("page", "3"), ("limit", "50")]));
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    c.list_contract_transactions(
        "K1",
        Some(
            tango::ListTransactionsOptions::builder()
                .page(2u32)
                .limit(200u32)
                .build(),
        ),
    )
    .await
    .expect("contract transactions");
    c.list_idv_transactions(
        "I1",
        tango::ListTransactionsOptions::builder()
            .page(3u32)
            .limit(50u32)
            .build(),
    )
    .await
    .expect("idv transactions");
    contract.assert_async().await;
    idv.assert_async().await;
}

#[tokio::test]
async fn subaward_sub_routes_send_subaward_filters_and_no_search() {
    let server = MockServer::start_async().await;
    let contract = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/K1/subawards/")
                .matches(|req| {
                    query_is(
                        req,
                        &[
                            ("sub_uei", "SUB123456789"),
                            ("fiscal_year_gte", "2023"),
                            ("ordering", "-last_modified_date"),
                            ("shape", tango::SHAPE_SUBAWARDS_MINIMAL),
                            ("limit", "25"),
                        ],
                    )
                });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let entity = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/UEI123456789/subawards/")
                .matches(|req| {
                    query_is(
                        req,
                        &[
                            ("prime_uei", "UEI123456789"),
                            ("flat", "true"),
                            ("joiner", "__"),
                            ("shape", tango::SHAPE_SUBAWARDS_MINIMAL),
                            ("limit", "25"),
                        ],
                    )
                });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    c.list_contract_subawards(
        "K1",
        Some(
            tango::ListSubawardsOptions::builder()
                .sub_uei("SUB123456789")
                .fiscal_year_gte("2023")
                .ordering("-last_modified_date")
                .build(),
        ),
    )
    .await
    .expect("contract subawards");
    c.list_entity_subawards(
        "UEI123456789",
        tango::ListSubawardsOptions::builder()
            .prime_uei("UEI123456789")
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("entity subawards");
    contract.assert_async().await;
    entity.assert_async().await;
}

#[tokio::test]
async fn webhook_lists_send_only_their_paging_params() {
    let server = MockServer::start_async().await;
    let endpoints = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/webhooks/endpoints/")
                .matches(|req| query_is(req, &[("page", "2"), ("limit", "10")]));
            then.status(200).json_body(page(json!([{"id": "e1"}])));
        })
        .await;
    let alerts = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/webhooks/alerts/")
                .matches(|req| query_is(req, &[("page", "3"), ("page_size", "15")]));
            then.status(200)
                .json_body(page(json!([{"alert_id": "a1"}])));
        })
        .await;
    let c = make_client(&server);
    c.list_webhook_endpoints(
        tango::ListWebhookEndpointsOptions::builder()
            .page(2u32)
            .limit(10u32)
            .build(),
    )
    .await
    .expect("endpoints");
    c.list_webhook_alerts(
        tango::ListWebhookAlertsOptions::builder()
            .page(3u32)
            .page_size(15u32)
            .build(),
    )
    .await
    .expect("alerts");
    endpoints.assert_async().await;
    alerts.assert_async().await;
}

#[tokio::test]
async fn rotate_webhook_endpoint_secret_posts_the_overlap_and_reads_the_new_secret() {
    let server = MockServer::start_async().await;
    let rotate = server
        .mock_async(|when, then| {
            when.method(POST)
                .path("/api/webhooks/endpoints/e1/rotate-secret/")
                .json_body(json!({"overlap_hours": 48}));
            then.status(200).json_body(json!({
                "id": "e1",
                "secret": "f00d",
                "previous_secret_expires_at": "2026-12-13T15:00:00Z"
            }));
        })
        .await;
    let default_overlap = server
        .mock_async(|when, then| {
            when.method(POST)
                .path("/api/webhooks/endpoints/e2/rotate-secret/")
                .json_body(json!({}));
            then.status(200)
                .json_body(json!({"id": "e2", "secret": "beef"}));
        })
        .await;
    let c = make_client(&server);
    let rotated = c
        .rotate_webhook_endpoint_secret(
            "e1",
            tango::models::WebhookEndpointRotateSecretInput::with_overlap_hours(48),
        )
        .await
        .expect("rotate");
    assert_eq!(rotated.secret.as_deref(), Some("f00d"));
    assert_eq!(
        rotated.previous_secret_expires_at.map(|t| t.timestamp()),
        Some(1_797_174_000)
    );
    let defaulted = c
        .rotate_webhook_endpoint_secret(
            "e2",
            tango::models::WebhookEndpointRotateSecretInput::default(),
        )
        .await
        .expect("rotate with the server's default overlap");
    assert_eq!(defaulted.secret.as_deref(), Some("beef"));
    rotate.assert_async().await;
    default_overlap.assert_async().await;
}

#[tokio::test]
async fn sled_revisions_send_page_limit_and_filters() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/sled/opportunities/OPP1/revisions/")
                .matches(|req| {
                    query_is(
                        req,
                        &[
                            ("page", "2"),
                            ("limit", "50"),
                            ("kind", "enrichment"),
                            ("observed_after", "2026-09-01"),
                        ],
                    )
                });
            then.status(200).json_body(page(json!([{"sequence": 3}])));
        })
        .await;
    make_client(&server)
        .list_sled_opportunity_revisions(
            "OPP1",
            tango::ListSledOpportunityRevisionsOptions::builder()
                .page(2u32)
                .limit(50u32)
                .kind("enrichment")
                .observed_after("2026-09-01")
                .build(),
        )
        .await
        .expect("revisions");
    m.assert_async().await;
}

#[tokio::test]
async fn organizations_type_sends_one_key_per_value() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/organizations/").matches(|req| {
                query_is(
                    req,
                    &[
                        ("type", "AGENCY"),
                        ("type", "OFFICE"),
                        ("level", "2"),
                        ("shape", tango::SHAPE_ORGANIZATIONS_MINIMAL),
                        ("limit", "25"),
                    ],
                )
            });
            then.status(200).json_body(page(json!([{"key": "o1"}])));
        })
        .await;
    make_client(&server)
        .list_organizations(
            tango::ListOrganizationsOptions::builder()
                .r#type(["AGENCY", "OFFICE"])
                .level("2")
                .build(),
        )
        .await
        .expect("organizations");
    m.assert_async().await;
}

#[tokio::test]
async fn joiner_goes_out_with_flat_on_every_shaped_route() {
    let server = MockServer::start_async().await;
    let lists = server
        .mock_async(|when, then| {
            when.method(GET)
                .query_param("flat", "true")
                .query_param("joiner", "__");
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    c.list_agencies(
        tango::ListAgenciesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_agencies");
    c.list_agency_awarding_contracts(
        "X1",
        tango::AgencyContractsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_agency_awarding_contracts");
    c.list_agency_funding_contracts(
        "X1",
        tango::AgencyContractsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_agency_funding_contracts");
    c.list_assistance_grants(
        tango::ListAssistanceAwardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_grants");
    c.list_assistance_loans(
        tango::ListAssistanceAwardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_loans");
    c.list_assistance_direct_payments(
        tango::ListAssistanceAwardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_direct_payments");
    c.list_assistance_other(
        tango::ListAssistanceAwardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_other");
    c.list_award_announcements(
        tango::ListAwardAnnouncementsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_award_announcements");
    c.list_budget_accounts(
        tango::ListBudgetAccountsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_budget_accounts");
    c.list_contract_appeals(
        tango::ListContractAppealsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_contract_appeals");
    c.list_contracts(
        tango::ListContractsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_contracts");
    c.list_contract_subawards(
        "X1",
        Some(
            tango::ListSubawardsOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("list_contract_subawards");
    c.list_dibbs_rfqs(
        tango::ListDibbsRfqsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_dibbs_rfqs");
    c.list_dibbs_rfps(
        tango::ListDibbsRfpsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_dibbs_rfps");
    c.list_dibbs_awards(
        tango::ListDibbsAwardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_dibbs_awards");
    c.list_ebuy_requests(
        tango::ListEbuyRequestsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_ebuy_requests");
    c.list_entities(
        tango::ListEntitiesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_entities");
    c.list_entity_contracts(
        "X1",
        tango::EntitySubresourceOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_entity_contracts");
    c.list_entity_idvs(
        "X1",
        tango::EntitySubresourceOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_entity_idvs");
    c.list_entity_otas(
        "X1",
        tango::EntitySubresourceOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_entity_otas");
    c.list_entity_otidvs(
        "X1",
        tango::EntitySubresourceOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_entity_otidvs");
    c.list_entity_subawards(
        "X1",
        tango::ListSubawardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_entity_subawards");
    c.list_entity_lcats(
        "X1",
        tango::LcatSubresourceOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_entity_lcats");
    c.list_exclusions(
        tango::ListExclusionsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_exclusions");
    c.list_federal_register_documents(
        tango::ListFederalRegisterDocumentsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_federal_register_documents");
    c.list_gsa_elibrary_contracts(
        tango::ListGsaElibraryContractsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_gsa_elibrary_contracts");
    c.list_idv_awards(
        "X1",
        tango::ListIdvAwardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_idv_awards");
    c.list_idv_child_idvs(
        "X1",
        tango::ListIdvChildIdvsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_idv_child_idvs");
    c.list_idv_lcats(
        "X1",
        tango::LcatSubresourceOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_idv_lcats");
    c.list_idvs(
        tango::ListIDVsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_idvs");
    c.list_itdashboard(
        tango::ListItdashboardOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_itdashboard");
    c.list_lcats(
        tango::ListLcatsOptions::builder()
            .uei("UEI123456789")
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_lcats");
    c.list_organizations(
        tango::ListOrganizationsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_organizations");
    c.list_naics(
        tango::ListNaicsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_naics");
    c.list_psc(
        tango::ListPscOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_psc");
    c.list_mas_sins(
        tango::ListMasSinsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_mas_sins");
    c.list_assistance_listings(
        tango::ListAssistanceListingsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_listings");
    c.list_business_types(
        tango::ListBusinessTypesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_business_types");
    c.list_offices(
        tango::ListOfficesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_offices");
    c.list_departments(
        tango::ListDepartmentsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_departments");
    c.list_opportunities(
        tango::ListOpportunitiesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_opportunities");
    c.list_notices(
        tango::ListNoticesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_notices");
    c.list_forecasts(
        tango::ListForecastsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_forecasts");
    c.list_grants(
        tango::ListGrantsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_grants");
    c.list_otas(
        tango::ListOTAsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_otas");
    c.list_otidvs(
        tango::ListOTIDVsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_otidvs");
    c.list_otidv_awards(
        "X1",
        tango::ListOTIDVAwardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_otidv_awards");
    c.list_protests(
        tango::ListProtestsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_protests");
    c.list_sbir_topics(
        tango::ListSbirTopicsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_sbir_topics");
    c.list_sbir_solicitations(
        tango::ListSbirSolicitationsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_sbir_solicitations");
    c.list_sled_opportunities(
        tango::ListSledOpportunitiesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_sled_opportunities");
    c.list_sled_forecasts(
        tango::ListSledForecastsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_sled_forecasts");
    c.list_subawards(
        tango::ListSubawardsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_subawards");
    c.list_subgrants(
        tango::ListSubgrantsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_subgrants");
    c.list_assistance_grant_subgrants(
        "X1",
        tango::ListSubgrantsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_grant_subgrants");
    c.list_assistance_loan_subgrants(
        "X1",
        tango::ListSubgrantsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_loan_subgrants");
    c.list_assistance_direct_payment_subgrants(
        "X1",
        tango::ListSubgrantsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_direct_payment_subgrants");
    c.list_assistance_other_subgrants(
        "X1",
        tango::ListSubgrantsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_assistance_other_subgrants");
    c.list_entity_subgrants(
        "X1",
        tango::ListSubgrantsOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_entity_subgrants");
    c.list_vehicle_awardees(
        "X1",
        tango::ListVehicleAwardeesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_vehicle_awardees");
    c.list_vehicle_orders(
        "X1",
        tango::ListVehicleOrdersOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_vehicle_orders");
    c.list_vehicles(
        tango::ListVehiclesOptions::builder()
            .flat(true)
            .joiner("__")
            .build(),
    )
    .await
    .expect("list_vehicles");
    lists.assert_hits_async(62).await;
    lists.delete_async().await;
    let gets = server
        .mock_async(|when, then| {
            when.method(GET)
                .query_param("flat", "true")
                .query_param("joiner", "__");
            then.status(200).json_body(json!({"key": "K1"}));
        })
        .await;
    c.get_agency(
        "X1",
        Some(
            tango::GetAgencyOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_agency");
    c.get_assistance_grant(
        "X1",
        Some(
            tango::GetAssistanceAwardOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_assistance_grant");
    c.get_assistance_loan(
        "X1",
        Some(
            tango::GetAssistanceAwardOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_assistance_loan");
    c.get_assistance_direct_payment(
        "X1",
        Some(
            tango::GetAssistanceAwardOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_assistance_direct_payment");
    c.get_assistance_other(
        "X1",
        Some(
            tango::GetAssistanceAwardOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_assistance_other");
    c.get_award_announcement(
        "X1",
        Some(
            tango::GetAwardAnnouncementOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_award_announcement");
    c.get_budget_account(
        "X1",
        Some(
            tango::GetBudgetAccountOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_budget_account");
    c.get_contract_appeal(
        "X1",
        Some(
            tango::GetContractAppealOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_contract_appeal");
    c.get_contract(
        "X1",
        Some(
            tango::GetContractOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_contract");
    c.get_dibbs_rfq(
        "X1",
        Some(
            tango::GetDibbsOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_dibbs_rfq");
    c.get_dibbs_rfp(
        "X1",
        Some(
            tango::GetDibbsOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_dibbs_rfp");
    c.get_dibbs_award(
        "X1",
        Some(
            tango::GetDibbsOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_dibbs_award");
    c.get_ebuy_request(
        "X1",
        Some(
            tango::GetEbuyRequestOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_ebuy_request");
    c.get_entity(
        "X1",
        Some(
            tango::GetEntityOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_entity");
    c.get_exclusion(
        "X1",
        Some(
            tango::GetExclusionOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_exclusion");
    c.get_federal_register_document(
        "X1",
        Some(
            tango::GetFederalRegisterDocumentOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_federal_register_document");
    c.get_gsa_elibrary_contract(
        "X1",
        Some(
            tango::GetGsaElibraryContractOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_gsa_elibrary_contract");
    c.get_idv(
        "X1",
        Some(
            tango::GetIDVOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_idv");
    c.get_itdashboard(
        "X1",
        Some(
            tango::GetItdashboardOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_itdashboard");
    c.get_organization(
        "X1",
        Some(
            tango::GetOrganizationOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_organization");
    c.get_naics(
        "X1",
        Some(
            tango::GetNaicsOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_naics");
    c.get_psc(
        "X1",
        Some(
            tango::GetPscOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_psc");
    c.get_mas_sin(
        "X1",
        Some(
            tango::GetMasSinOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_mas_sin");
    c.get_assistance_listing(
        "X1",
        Some(
            tango::GetAssistanceListingOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_assistance_listing");
    c.get_business_type(
        "X1",
        Some(
            tango::GetBusinessTypeOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_business_type");
    c.get_office(
        "X1",
        Some(
            tango::GetOfficeOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_office");
    c.get_department(
        "X1",
        Some(
            tango::GetDepartmentOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_department");
    c.get_opportunity(
        "X1",
        Some(
            tango::GetOpportunityOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_opportunity");
    c.get_notice(
        "X1",
        Some(
            tango::GetNoticeOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_notice");
    c.get_forecast(
        "X1",
        Some(
            tango::GetForecastOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_forecast");
    c.get_grant(
        "X1",
        Some(
            tango::GetGrantOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_grant");
    c.get_ota(
        "X1",
        Some(
            tango::GetOTAOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_ota");
    c.get_otidv(
        "X1",
        Some(
            tango::GetOTIDVOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_otidv");
    c.get_protest(
        "X1",
        Some(
            tango::GetProtestOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_protest");
    c.get_sbir_topic(
        "X1",
        Some(
            tango::GetSbirOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_sbir_topic");
    c.get_sbir_solicitation(
        "X1",
        Some(
            tango::GetSbirOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_sbir_solicitation");
    c.get_sled_opportunity(
        "X1",
        Some(
            tango::GetSledOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_sled_opportunity");
    c.get_sled_forecast(
        "X1",
        Some(
            tango::GetSledOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_sled_forecast");
    c.get_subaward(
        "X1",
        Some(
            tango::GetSubawardOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_subaward");
    c.get_subgrant(
        "X1",
        Some(
            tango::GetSubgrantOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_subgrant");
    c.get_vehicle(
        "X1",
        Some(
            tango::GetVehicleOptions::builder()
                .flat(true)
                .joiner("__")
                .build(),
        ),
    )
    .await
    .expect("get_vehicle");
    gets.assert_hits_async(41).await;
}

#[tokio::test]
async fn lookup_details_send_shaping_params() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).matches(|req| {
                query_is(
                    req,
                    &[
                        ("shape", "code,title"),
                        ("flat", "true"),
                        ("flat_lists", "true"),
                        ("joiner", "__"),
                    ],
                )
            });
            then.status(200).json_body(json!({"code": "1"}));
        })
        .await;
    let c = make_client(&server);
    macro_rules! get {
        ($method:ident, $id:expr, $ty:ty) => {
            c.$method(
                $id,
                Some(
                    <$ty>::builder()
                        .shape("code,title")
                        .flat(true)
                        .flat_lists(true)
                        .joiner("__")
                        .build(),
                ),
            )
            .await
            .expect(stringify!($method));
        };
    }
    get!(get_organization, "O1", tango::GetOrganizationOptions);
    get!(get_naics, "541512", tango::GetNaicsOptions);
    get!(get_psc, "D302", tango::GetPscOptions);
    get!(get_mas_sin, "54151S", tango::GetMasSinOptions);
    get!(
        get_assistance_listing,
        "10.001",
        tango::GetAssistanceListingOptions
    );
    get!(get_business_type, "2X", tango::GetBusinessTypeOptions);
    get!(get_office, "FA8650", tango::GetOfficeOptions);
    get!(get_department, "97", tango::GetDepartmentOptions);
    m.assert_hits_async(8).await;
}

#[tokio::test]
async fn exact_count_is_requested_on_the_lists_that_take_it() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).query_param("exact", "true");
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    macro_rules! list {
        ($method:ident, $ty:ty) => {
            c.$method(<$ty>::builder().exact(true).build())
                .await
                .expect(stringify!($method));
        };
    }
    list!(list_assistance_grants, tango::ListAssistanceAwardsOptions);
    list!(list_assistance_loans, tango::ListAssistanceAwardsOptions);
    list!(
        list_assistance_direct_payments,
        tango::ListAssistanceAwardsOptions
    );
    list!(list_assistance_other, tango::ListAssistanceAwardsOptions);
    list!(list_contracts, tango::ListContractsOptions);
    list!(list_idvs, tango::ListIDVsOptions);
    list!(list_notices, tango::ListNoticesOptions);
    list!(list_opportunities, tango::ListOpportunitiesOptions);
    c.list_idv_awards(
        "I1",
        tango::ListIdvAwardsOptions::builder().exact(true).build(),
    )
    .await
    .expect("list_idv_awards");
    c.list_idv_child_idvs(
        "I1",
        tango::ListIdvChildIdvsOptions::builder()
            .exact(true)
            .build(),
    )
    .await
    .expect("list_idv_child_idvs");
    m.assert_hits_async(10).await;
}

#[tokio::test]
async fn budget_accounts_send_the_exact_and_membership_filters() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/budget/accounts/")
                .query_param("enacted_ba", "1000000")
                .query_param("unobligated_pct", "0.5")
                .query_param("agency_code__in", "020,097")
                .query_param("bureau_name__icontains", "navy")
                .query_param("fiscal_year__in", "2024,2025")
                .query_param("subfunction_code__in", "051,053");
            then.status(200).json_body(page(json!([])));
        })
        .await;
    make_client(&server)
        .list_budget_accounts(
            tango::ListBudgetAccountsOptions::builder()
                .enacted_ba("1000000")
                .unobligated_pct("0.5")
                .agency_code_in("020,097")
                .bureau_name_icontains("navy")
                .fiscal_year_in("2024,2025")
                .subfunction_code_in("051,053")
                .build(),
        )
        .await
        .expect("budget accounts");
    m.assert_async().await;
}

#[tokio::test]
async fn idv_awards_and_child_idvs_send_their_filters() {
    let server = MockServer::start_async().await;
    let awards = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/idvs/I1/awards/")
                .matches(|req| {
                    query_is(
                        req,
                        &[
                            ("award_type", "C"),
                            ("obligated_gte", "1000"),
                            ("pop_end_date_lte", "2026-12-31"),
                            ("cursor", "abc"),
                            ("limit", "50"),
                            ("shape", tango::SHAPE_CONTRACTS_MINIMAL),
                        ],
                    )
                });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let child = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/idvs/I1/idvs/").matches(|req| {
                query_is(
                    req,
                    &[
                        ("idv_type", "B"),
                        ("last_date_to_order_gte", "2026-01-01"),
                        ("uei", "UEI123456789"),
                        ("shape", tango::SHAPE_IDVS_MINIMAL),
                        ("limit", "25"),
                    ],
                )
            });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    c.list_idv_awards(
        "I1",
        tango::ListIdvAwardsOptions::builder()
            .award_type("C")
            .obligated_gte("1000")
            .pop_end_date_lte("2026-12-31")
            .cursor("abc")
            .limit(50u32)
            .build(),
    )
    .await
    .expect("awards");
    c.list_idv_child_idvs(
        "I1",
        tango::ListIdvChildIdvsOptions::builder()
            .idv_type("B")
            .last_date_to_order_gte("2026-01-01")
            .uei("UEI123456789")
            .build(),
    )
    .await
    .expect("child idvs");
    awards.assert_async().await;
    child.assert_async().await;
}

#[tokio::test]
async fn list_metrics_sends_fiscal_year_group_by_and_rolling() {
    let server = MockServer::start_async().await;
    let entity = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/UEI123456789/metrics/24/month/")
                .matches(|req| {
                    query_is(req, &[("fiscal_year", "true"), ("group_by", "naics,psc")])
                });
            then.status(200).json_body(json!({"results": []}));
        })
        .await;
    let naics = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/naics/541512/metrics/12/quarter/")
                .matches(|req| query_is(req, &[("rolling", "true")]));
            then.status(200).json_body(json!({"results": []}));
        })
        .await;
    let c = make_client(&server);
    c.list_metrics(
        tango::ListMetricsOptions::new(tango::METRICS_OWNER_ENTITY, "UEI123456789", 24, "month")
            .metrics(
                tango::MetricsOptions::builder()
                    .fiscal_year(true)
                    .group_by(["naics", "psc"])
                    .build(),
            ),
    )
    .await
    .expect("entity metrics");
    c.list_metrics(
        tango::ListMetricsOptions::new(tango::METRICS_OWNER_NAICS, "541512", 12, "quarter")
            .metrics(tango::MetricsOptions::builder().rolling(true).build()),
    )
    .await
    .expect("naics metrics");
    entity.assert_async().await;
    naics.assert_async().await;
}

#[tokio::test]
async fn metrics_getters_send_fiscal_year_group_by_and_rolling() {
    let server = MockServer::start_async().await;
    let mut mocks = Vec::new();
    for path in [
        "/api/naics/541512/metrics/12/month/",
        "/api/psc/D302/metrics/12/month/",
        "/api/entities/UEI123456789/metrics/12/month/",
    ] {
        mocks.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path).matches(|req| {
                        query_is(
                            req,
                            &[
                                ("fiscal_year", "true"),
                                ("group_by", "agency,department"),
                                ("rolling", "true"),
                            ],
                        )
                    });
                    then.status(200).json_body(json!({"results": []}));
                })
                .await,
        );
    }
    let bare = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/psc/R425/metrics/6/quarter/")
                .matches(|req| query_is(req, &[]));
            then.status(200).json_body(json!({"results": []}));
        })
        .await;
    let c = make_client(&server);
    let opts = || {
        Some(
            tango::MetricsOptions::builder()
                .fiscal_year(true)
                .group_by(["agency", "department"])
                .rolling(true)
                .build(),
        )
    };
    c.get_naics_metrics("541512", 12, "month", opts())
        .await
        .expect("naics metrics");
    c.get_psc_metrics("D302", 12, "month", opts())
        .await
        .expect("psc metrics");
    c.get_entity_metrics("UEI123456789", 12, "month", opts())
        .await
        .expect("entity metrics");
    c.get_psc_metrics("R425", 6, "quarter", None)
        .await
        .expect("bare psc metrics");
    for m in &mocks {
        m.assert_async().await;
    }
    bare.assert_async().await;
}

#[tokio::test]
async fn get_vehicle_sends_search_for_the_awardees_expand() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/vehicles/V1/").matches(|req| {
                query_is(
                    req,
                    &[("shape", "uuid,awardees(uei,name)"), ("search", "cloud")],
                )
            });
            then.status(200).json_body(json!({"uuid": "V1"}));
        })
        .await;
    make_client(&server)
        .get_vehicle(
            "V1",
            Some(
                tango::GetVehicleOptions::builder()
                    .shape("uuid,awardees(uei,name)")
                    .search("cloud")
                    .build(),
            ),
        )
        .await
        .expect("vehicle");
    m.assert_async().await;
}

#[tokio::test]
async fn each_list_sends_only_its_own_paging_param() {
    let server = MockServer::start_async().await;
    let keyset = server
        .mock_async(|when, then| {
            when.method(GET)
                .matches(|req| {
                    [
                        "/api/contracts/",
                        "/api/idvs/",
                        "/api/otas/",
                        "/api/agencies/9700/contracts/awarding/",
                        "/api/entities/UEI123456789/contracts/",
                    ]
                    .contains(&req.path.as_str())
                })
                .matches(|req| query_is(req, &[("cursor", "abc"), ("limit", "10")]));
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let paged = server
        .mock_async(|when, then| {
            when.method(GET)
                .matches(|req| {
                    [
                        "/api/entities/",
                        "/api/opportunities/",
                        "/api/subawards/",
                        "/api/entities/UEI123456789/lcats/",
                        "/api/idvs/I1/lcats/",
                    ]
                    .contains(&req.path.as_str())
                })
                .matches(|req| query_is(req, &[("page", "2"), ("limit", "10")]));
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    macro_rules! list {
        ($call:expr) => {
            $call.await.expect(stringify!($call));
        };
    }
    list!(c.list_contracts(
        tango::ListContractsOptions::builder()
            .cursor("abc")
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_idvs(
        tango::ListIDVsOptions::builder()
            .cursor("abc")
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_otas(
        tango::ListOTAsOptions::builder()
            .cursor("abc")
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_agency_awarding_contracts(
        "9700",
        tango::AgencyContractsOptions::builder()
            .cursor("abc")
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_entity_contracts(
        "UEI123456789",
        tango::EntitySubresourceOptions::builder()
            .cursor("abc")
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_entities(
        tango::ListEntitiesOptions::builder()
            .page(2u32)
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_opportunities(
        tango::ListOpportunitiesOptions::builder()
            .page(2u32)
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_subawards(
        tango::ListSubawardsOptions::builder()
            .page(2u32)
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_entity_lcats(
        "UEI123456789",
        tango::LcatSubresourceOptions::builder()
            .page(2u32)
            .limit(10u32)
            .shape("")
            .build()
    ));
    list!(c.list_idv_lcats(
        "I1",
        tango::LcatSubresourceOptions::builder()
            .page(2u32)
            .limit(10u32)
            .shape("")
            .build()
    ));
    keyset.assert_hits_async(5).await;
    paged.assert_hits_async(5).await;
}

fn has_no_page(req: &HttpMockRequest) -> bool {
    !query_of(req).iter().any(|(k, _)| k == "page")
}

#[tokio::test]
async fn new_iterators_walk_every_page() {
    let server = MockServer::start_async().await;
    let paths = [
        "/api/agencies/",
        "/api/assistance/grants/G1/transactions/",
        "/api/assistance/loans/L1/listings/",
        "/api/budget/accounts/7/quarters/",
        "/api/budget/accounts/7/recipients/",
        "/api/contracts/K1/subawards/",
        "/api/contracts/K1/transactions/",
        "/api/entities/UEI123456789/budget-flows/",
        "/api/sled/opportunities/S1/revisions/",
        "/api/webhooks/endpoints/",
        "/api/webhooks/alerts/",
    ];
    let mut mocks = Vec::new();
    for path in paths {
        let next = format!("{}{path}?page=2", server.base_url());
        mocks.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path).query_param("page", "2");
                    then.status(200)
                        .json_body(json!({"count": 2, "next": null, "results": [{"n": 2}]}));
                })
                .await,
        );
        mocks.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path).matches(has_no_page);
                    then.status(200)
                        .json_body(json!({"count": 2, "next": next, "results": [{"n": 1}]}));
                })
                .await,
        );
    }
    let c = make_client(&server);
    macro_rules! walks {
        ($stream:expr) => {
            assert_eq!(
                $stream
                    .collect_all()
                    .await
                    .expect(stringify!($stream))
                    .len(),
                2,
                stringify!($stream)
            );
        };
    }
    walks!(c.iterate_agencies(tango::ListAgenciesOptions::default()));
    walks!(c.iterate_assistance_grant_transactions("G1", None));
    walks!(c.iterate_assistance_loan_listings("L1", None));
    walks!(c.iterate_budget_account_quarters("7", None));
    walks!(c.iterate_budget_account_recipients("7", None));
    walks!(c.iterate_contract_subawards("K1", None));
    walks!(c.iterate_contract_transactions("K1", None));
    walks!(c.iterate_entity_budget_flows("UEI123456789", None));
    walks!(c.iterate_sled_opportunity_revisions(
        "S1",
        tango::ListSledOpportunityRevisionsOptions::default()
    ));
    walks!(c.iterate_webhook_endpoints(tango::ListWebhookEndpointsOptions::default()));
    walks!(c.iterate_webhook_alerts(
        tango::ListWebhookAlertsOptions::builder()
            .page_size(1u32)
            .build()
    ));
    for m in &mocks {
        m.assert_hits_async(1).await;
    }
}

#[tokio::test]
async fn webhook_alerts_iterator_keeps_page_size_on_every_page() {
    let server = MockServer::start_async().await;
    let second = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/webhooks/alerts/")
                .matches(|req| query_is(req, &[("page", "2"), ("page_size", "1")]));
            then.status(200)
                .json_body(json!({"count": 2, "next": null, "results": [{"alert_id": "a2"}]}));
        })
        .await;
    let next = format!(
        "{}/api/webhooks/alerts/?page=2&page_size=1",
        server.base_url()
    );
    let first = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/webhooks/alerts/")
                .matches(|req| query_is(req, &[("page_size", "1")]));
            then.status(200)
                .json_body(json!({"count": 2, "next": next, "results": [{"alert_id": "a1"}]}));
        })
        .await;
    let alerts = make_client(&server)
        .iterate_webhook_alerts(
            tango::ListWebhookAlertsOptions::builder()
                .page_size(1u32)
                .build(),
        )
        .collect_all()
        .await
        .expect("alerts");
    assert_eq!(alerts.len(), 2);
    first.assert_async().await;
    second.assert_async().await;
}

#[tokio::test]
async fn unset_shape_sends_the_route_default_and_empty_sends_none() {
    let server = MockServer::start_async().await;
    let contracts = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .query_param("shape", tango::SHAPE_CONTRACTS_MINIMAL);
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let entity_otas = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/UEI123456789/otas/")
                .query_param("shape", tango::SHAPE_OTAS_MINIMAL);
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let idv = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/idvs/I1/")
                .query_param("shape", tango::SHAPE_IDVS_COMPREHENSIVE);
            then.status(200).json_body(json!({"key": "I1"}));
        })
        .await;
    let appeal = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contract_appeals/U1/")
                .query_param("shape", tango::SHAPE_CONTRACT_APPEALS_COMPREHENSIVE);
            then.status(200).json_body(json!({"uuid": "U1"}));
        })
        .await;
    let no_shape = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/")
                .matches(|req| !query_of(req).iter().any(|(k, _)| k == "shape"));
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    c.list_contracts(tango::ListContractsOptions::default())
        .await
        .expect("contracts");
    c.list_entity_otas("UEI123456789", tango::EntitySubresourceOptions::default())
        .await
        .expect("entity otas");
    c.get_idv("I1", None).await.expect("idv");
    c.get_contract_appeal("U1", None).await.expect("appeal");
    c.list_entities(tango::ListEntitiesOptions::builder().shape("").build())
        .await
        .expect("entities");
    for m in [&contracts, &entity_otas, &idv, &appeal, &no_shape] {
        m.assert_async().await;
    }
}

#[tokio::test]
async fn unset_limit_sends_the_route_default_and_zero_sends_none() {
    let server = MockServer::start_async().await;
    let mocks = [
        ("/api/naics/", "25"),
        ("/api/contracts/K1/transactions/", "100"),
        ("/api/assistance/other/O1/transactions/", "100"),
        ("/api/assistance/grants/G1/listings/", "10"),
        ("/api/webhooks/endpoints/", "25"),
        ("/api/agencies/9700/contracts/funding/", "25"),
    ];
    let mut handles = Vec::new();
    for (path, limit) in mocks {
        handles.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path).query_param("limit", limit);
                    then.status(200).json_body(page(json!([])));
                })
                .await,
        );
    }
    let no_limit = server
        .mock_async(|when, then| {
            when.method(GET)
                .matches(|req| req.path == "/api/entities/" || req.path == "/api/webhooks/alerts/")
                .matches(|req| {
                    !query_of(req)
                        .iter()
                        .any(|(k, _)| k == "limit" || k == "page_size")
                });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    c.list_naics(tango::ListNaicsOptions::default())
        .await
        .expect("naics");
    c.list_contract_transactions("K1", None)
        .await
        .expect("contract transactions");
    c.list_assistance_other_transactions("O1", None)
        .await
        .expect("assistance transactions");
    c.list_assistance_grant_listings("G1", None)
        .await
        .expect("assistance listings");
    c.list_webhook_endpoints(tango::ListWebhookEndpointsOptions::default())
        .await
        .expect("endpoints");
    c.list_agency_funding_contracts("9700", tango::AgencyContractsOptions::default())
        .await
        .expect("agency contracts");
    c.list_entities(tango::ListEntitiesOptions::builder().limit(0u32).build())
        .await
        .expect("entities");
    c.list_webhook_alerts(tango::ListWebhookAlertsOptions::default())
        .await
        .expect("alerts");
    for m in &handles {
        m.assert_async().await;
    }
    no_limit.assert_hits_async(2).await;
}

#[tokio::test]
async fn subgrant_routes() {
    let server = MockServer::start_async().await;
    let list = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/assistance/subgrants/")
                .matches(|req| {
                    query_is(
                        req,
                        &[
                            ("limit", "25"),
                            ("shape", tango::SHAPE_SUBGRANTS_MINIMAL),
                            ("assistance_listing", "12.300"),
                            ("fain", "N0001419C0001"),
                            ("fiscal_year_gte", "2024"),
                            ("include_retired", "true"),
                            ("prime_assistance_group", "grant|loan"),
                            ("sub_uei", "SUB123456789"),
                            ("ordering", "-last_modified_date"),
                        ],
                    )
                });
            then.status(200).json_body(page(
                json!([{"key": "0b7e4c1e-0000-4000-8000-000000000001"}]),
            ));
        })
        .await;
    let detail = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/assistance/subgrants/0b7e4c1e-0000-4000-8000-000000000001/")
                .matches(|req| query_is(req, &[("shape", tango::SHAPE_SUBGRANTS_MINIMAL)]));
            then.status(200).json_body(json!({
                "award_key": "ASST_NON_N0001419C0001",
                "prime_recipient": {"uei": "PRIME1234567", "display_name": "Prime"},
                "subgrant_recipient": {"uei": "SUB123456789", "display_name": "Sub"}
            }));
        })
        .await;
    let mut nested = Vec::new();
    for path in [
        "/api/assistance/grants/ASST%20G1/subgrants/",
        "/api/assistance/loans/L1/subgrants/",
        "/api/assistance/direct_payments/D1/subgrants/",
        "/api/assistance/other/O1/subgrants/",
        "/api/entities/SUB123456789/subgrants/",
    ] {
        nested.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path).matches(|req| {
                        query_is(
                            req,
                            &[
                                ("page", "2"),
                                ("limit", "25"),
                                ("shape", tango::SHAPE_SUBGRANTS_MINIMAL),
                            ],
                        )
                    });
                    then.status(200).json_body(page(json!([])));
                })
                .await,
        );
    }
    let c = make_client(&server);
    let p = c
        .list_subgrants(
            tango::ListSubgrantsOptions::builder()
                .assistance_listing("12.300")
                .fain("N0001419C0001")
                .fiscal_year_gte("2024")
                .include_retired(true)
                .prime_assistance_group("grant|loan")
                .sub_uei("SUB123456789")
                .ordering("-last_modified_date")
                .build(),
        )
        .await
        .expect("list");
    assert_eq!(p.results.len(), 1);
    let rec = c
        .get_subgrant("0b7e4c1e-0000-4000-8000-000000000001", None)
        .await
        .expect("detail");
    assert_eq!(
        rec.subgrant_recipient.and_then(|r| r.uei).as_deref(),
        Some("SUB123456789")
    );
    let page2 = || tango::ListSubgrantsOptions::builder().page(2u32).build();
    c.list_assistance_grant_subgrants("ASST G1", page2())
        .await
        .expect("grant");
    c.list_assistance_loan_subgrants("L1", page2())
        .await
        .expect("loan");
    c.list_assistance_direct_payment_subgrants("D1", page2())
        .await
        .expect("direct payment");
    c.list_assistance_other_subgrants("O1", page2())
        .await
        .expect("other");
    c.list_entity_subgrants("SUB123456789", page2())
        .await
        .expect("entity");
    list.assert_async().await;
    detail.assert_async().await;
    for m in &nested {
        m.assert_async().await;
    }
}

#[tokio::test]
async fn subgrant_iterators_walk_every_page() {
    let server = MockServer::start_async().await;
    let paths = [
        "/api/assistance/subgrants/",
        "/api/assistance/grants/G1/subgrants/",
        "/api/assistance/loans/L1/subgrants/",
        "/api/assistance/direct_payments/D1/subgrants/",
        "/api/assistance/other/O1/subgrants/",
        "/api/entities/SUB123456789/subgrants/",
    ];
    let mut mocks = Vec::new();
    for path in paths {
        let next = format!("{}{path}?page=2", server.base_url());
        mocks.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path).query_param("page", "2");
                    then.status(200)
                        .json_body(json!({"count": 2, "next": null, "results": [{"n": 2}]}));
                })
                .await,
        );
        mocks.push(
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path).matches(has_no_page);
                    then.status(200)
                        .json_body(json!({"count": 2, "next": next, "results": [{"n": 1}]}));
                })
                .await,
        );
    }
    let c = make_client(&server);
    let o = tango::ListSubgrantsOptions::default;
    for stream in [
        c.iterate_subgrants(o()),
        c.iterate_assistance_grant_subgrants("G1", o()),
        c.iterate_assistance_loan_subgrants("L1", o()),
        c.iterate_assistance_direct_payment_subgrants("D1", o()),
        c.iterate_assistance_other_subgrants("O1", o()),
        c.iterate_entity_subgrants("SUB123456789", o()),
    ] {
        assert_eq!(stream.collect_all().await.expect("walk").len(), 2);
    }
    for m in &mocks {
        m.assert_hits_async(1).await;
    }
}

fn shape_mode_client(server: &MockServer, mode: Option<tango::DefaultShapeMode>) -> Client {
    Client::builder()
        .api_key("test-key")
        .base_url(server.base_url())
        .retries(0u32)
        .timeout(Duration::from_secs(5))
        .maybe_default_shape_mode(mode)
        .build()
        .expect("client")
}

/// The contract row the API serves with its own default shape, wider than `SHAPE_CONTRACTS_MINIMAL`.
fn contract_api_default_row() -> serde_json::Value {
    let fixtures: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/records.json")).expect("fixtures parse");
    fixtures["ContractRecord"]["default"]["sent"].clone()
}

const BOTH_SHAPE_MODES: [tango::DefaultShapeMode; 2] = [
    tango::DefaultShapeMode::Minimal,
    tango::DefaultShapeMode::ApiDefault,
];

#[tokio::test]
async fn list_contracts_sends_the_preset_or_no_shape_per_default_shape_mode() {
    let server = MockServer::start_async().await;
    let preset = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/").matches(|req| {
                query_is(
                    req,
                    &[("limit", "25"), ("shape", tango::SHAPE_CONTRACTS_MINIMAL)],
                )
            });
            then.status(200)
                .json_body(page(json!([{"key": "K1", "piid": "P1"}])));
        })
        .await;
    let api_default = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .matches(|req| query_is(req, &[("limit", "25")]));
            then.status(200)
                .json_body(page(json!([contract_api_default_row()])));
        })
        .await;
    let opts = || tango::ListContractsOptions::builder().build();
    for mode in [None, Some(tango::DefaultShapeMode::Minimal)] {
        let page = shape_mode_client(&server, mode)
            .list_contracts(opts())
            .await
            .expect("minimal");
        assert_eq!(page.results[0].piid.as_deref(), Some("P1"));
    }
    let page = shape_mode_client(&server, Some(tango::DefaultShapeMode::ApiDefault))
        .list_contracts(opts())
        .await
        .expect("api default");
    preset.assert_hits_async(2).await;
    api_default.assert_hits_async(1).await;
    assert_eq!(page.results[0].key.as_deref(), Some("Sample key"));
    assert!(page.results[0].extra.is_empty());
}

#[tokio::test]
async fn list_contracts_explicit_shape_and_api_default_override_the_mode() {
    let server = MockServer::start_async().await;
    let custom = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .matches(|req| query_is(req, &[("limit", "25"), ("shape", "key,piid")]));
            then.status(200).json_body(page(json!([{"key": "K1"}])));
        })
        .await;
    let none = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .matches(|req| query_is(req, &[("limit", "25")]));
            then.status(200)
                .json_body(page(json!([contract_api_default_row()])));
        })
        .await;
    for mode in BOTH_SHAPE_MODES {
        let client = shape_mode_client(&server, Some(mode));
        for shape in ["key,piid", ""] {
            client
                .list_contracts(tango::ListContractsOptions::builder().shape(shape).build())
                .await
                .expect("list");
        }
    }
    custom.assert_hits_async(2).await;
    none.assert_hits_async(2).await;
}

#[tokio::test]
async fn get_contract_sends_the_preset_or_no_shape_per_default_shape_mode() {
    let server = MockServer::start_async().await;
    let preset = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/K1/")
                .matches(|req| query_is(req, &[("shape", tango::SHAPE_CONTRACTS_MINIMAL)]));
            then.status(200)
                .json_body(json!({"key": "K1", "piid": "P1"}));
        })
        .await;
    let api_default = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/K1/")
                .matches(|req| query_is(req, &[]));
            then.status(200).json_body(contract_api_default_row());
        })
        .await;
    for mode in [None, Some(tango::DefaultShapeMode::Minimal)] {
        let rec = shape_mode_client(&server, mode)
            .get_contract("K1", None)
            .await
            .expect("minimal");
        assert_eq!(rec.piid.as_deref(), Some("P1"));
    }
    let rec = shape_mode_client(&server, Some(tango::DefaultShapeMode::ApiDefault))
        .get_contract("K1", None)
        .await
        .expect("api default");
    preset.assert_hits_async(2).await;
    api_default.assert_hits_async(1).await;
    assert_eq!(rec.key.as_deref(), Some("Sample key"));
    assert!(rec.extra.is_empty());
}

#[tokio::test]
async fn get_contract_explicit_shape_and_api_default_override_the_mode() {
    let server = MockServer::start_async().await;
    let custom = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/K1/")
                .matches(|req| query_is(req, &[("shape", "key,piid")]));
            then.status(200).json_body(json!({"key": "K1"}));
        })
        .await;
    let none = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/K1/")
                .matches(|req| query_is(req, &[]));
            then.status(200).json_body(contract_api_default_row());
        })
        .await;
    for mode in BOTH_SHAPE_MODES {
        let client = shape_mode_client(&server, Some(mode));
        for shape in ["key,piid", ""] {
            client
                .get_contract(
                    "K1",
                    Some(tango::GetContractOptions::builder().shape(shape).build()),
                )
                .await
                .expect("get");
        }
    }
    custom.assert_hits_async(2).await;
    none.assert_hits_async(2).await;
}

#[tokio::test]
async fn iterate_contracts_follows_the_default_shape_mode() {
    let server = MockServer::start_async().await;
    let preset = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/").matches(|req| {
                query_is(
                    req,
                    &[("limit", "25"), ("shape", tango::SHAPE_CONTRACTS_MINIMAL)],
                )
            });
            then.status(200).json_body(page(json!([{"key": "K1"}])));
        })
        .await;
    let api_default = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/contracts/")
                .matches(|req| query_is(req, &[("limit", "25")]));
            then.status(200)
                .json_body(page(json!([contract_api_default_row()])));
        })
        .await;
    for mode in BOTH_SHAPE_MODES {
        let records: Vec<_> = shape_mode_client(&server, Some(mode))
            .iterate_contracts(tango::ListContractsOptions::builder().build())
            .try_collect()
            .await
            .expect("iterate");
        assert_eq!(records.len(), 1);
    }
    preset.assert_hits_async(1).await;
    api_default.assert_hits_async(1).await;
}

fn contract_row_with_mistyped_fields() -> serde_json::Value {
    json!({
        "key": "K2",
        "piid": "P2",
        "obligated": {"amount": 5},
        "awarding_office": ["4732"],
        "recipient": {"uei": "U2", "display_name": {"name": "Acme"}},
        "zz_not_in_the_contract": 1,
    })
}

fn assert_mistyped_fields_in_extra(rec: &tango::models::ContractRecord) {
    assert_eq!(rec.piid.as_deref(), Some("P2"));
    assert_eq!(rec.obligated, None);
    assert_eq!(rec.extra.get("obligated"), Some(&json!({"amount": 5})));
    assert_eq!(rec.awarding_office, None);
    assert_eq!(rec.extra.get("awarding_office"), Some(&json!(["4732"])));
    assert_eq!(rec.extra.get("zz_not_in_the_contract"), Some(&json!(1)));
    let recipient = rec.recipient.as_ref().expect("recipient");
    assert_eq!(recipient.uei.as_deref(), Some("U2"));
    assert_eq!(recipient.display_name, None);
    assert_eq!(
        recipient.extra.get("display_name"),
        Some(&json!({"name": "Acme"}))
    );
}

#[tokio::test]
async fn list_contracts_keeps_a_row_with_mistyped_fields() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/");
            then.status(200).json_body(page(json!([
                {"key": "K1", "piid": "P1", "obligated": 100.5},
                contract_row_with_mistyped_fields(),
                {"key": "K3", "piid": "P3", "obligated": "7"},
            ])));
        })
        .await;
    let page = make_client(&server)
        .list_contracts(tango::ListContractsOptions::default())
        .await
        .expect("list");
    assert_eq!(page.results.len(), 3);
    assert_eq!(page.results[0].obligated, Some(100.5));
    assert!(page.results[0].extra.is_empty());
    assert_mistyped_fields_in_extra(&page.results[1]);
    assert_eq!(page.results[2].piid.as_deref(), Some("P3"));
    assert_eq!(page.results[2].obligated, Some(7.0));
}

#[tokio::test]
async fn get_contract_keeps_mistyped_fields_in_extra() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/K2/");
            then.status(200)
                .json_body(contract_row_with_mistyped_fields());
        })
        .await;
    let rec = make_client(&server)
        .get_contract("K2", None)
        .await
        .expect("get");
    assert_mistyped_fields_in_extra(&rec);
}

#[tokio::test]
async fn extra_cannot_pin_an_iterator_to_one_page() {
    let server = MockServer::start_async().await;
    let any = server
        .mock_async(|when, then| {
            when.method(GET);
            then.status(200).json_body(json!({
                "count": 2,
                "next": format!("{}/api/contracts/?cursor=next", server.base_url()),
                "previous": null,
                "results": [{"key": "C1"}]
            }));
        })
        .await;
    let c = make_client(&server);
    let mut keyset = c.iterate_contracts(
        tango::ListContractsOptions::builder()
            .extra(std::collections::BTreeMap::from([(
                "cursor".to_string(),
                "abc".to_string(),
            )]))
            .build(),
    );
    match keyset.try_next().await {
        Err(Error::Validation { message, .. }) => assert!(message.contains("`cursor` option")),
        other => panic!("expected a validation error, got {other:?}"),
    }
    assert!(keyset.try_next().await.expect("ended").is_none());
    let mut paged = c.iterate_entities(
        tango::ListEntitiesOptions::builder()
            .extra(std::collections::BTreeMap::from([(
                "page".to_string(),
                "2".to_string(),
            )]))
            .build(),
    );
    match paged.try_next().await {
        Err(Error::Validation { message, .. }) => assert!(message.contains("`page` option")),
        other => panic!("expected a validation error, got {other:?}"),
    }
    assert!(paged.try_next().await.expect("ended").is_none());
    any.assert_hits_async(0).await;
}

#[tokio::test]
async fn typed_list_filters_encode_by_their_params_rule() {
    let server = MockServer::start_async().await;
    let contracts = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/").matches(|req| {
                query_is(
                    req,
                    &[
                        ("uei", "ABCDEF123456|GHIJKL789012"),
                        ("key", "K1|K2"),
                        ("limit", "25"),
                        ("shape", tango::SHAPE_CONTRACTS_MINIMAL),
                    ],
                )
            });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let budget = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/budget/accounts/")
                .matches(|req| {
                    query_is(
                        req,
                        &[
                            ("agency_code__in", "020,097"),
                            ("agency", "EPA|DOD"),
                            ("limit", "25"),
                            ("shape", tango::SHAPE_BUDGET_ACCOUNTS_MINIMAL),
                        ],
                    )
                });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    c.list_contracts(
        tango::ListContractsOptions::builder()
            .uei(["ABCDEF123456", "GHIJKL789012"])
            .key("K1|K2")
            .build(),
    )
    .await
    .expect("contracts");
    c.list_budget_accounts(
        ListBudgetAccountsOptions::builder()
            .agency_code_in(vec!["020", "097"])
            .agency(["EPA", "DOD"])
            .build(),
    )
    .await
    .expect("budget");
    contracts.assert_async().await;
    budget.assert_async().await;
}

#[tokio::test]
async fn list_filters_take_one_value_as_a_str_string_or_string_ref() {
    let server = MockServer::start_async().await;
    let m = server
        .mock_async(|when, then| {
            when.method(GET).path("/api/contracts/").matches(|req| {
                query_is(
                    req,
                    &[
                        ("uei", "ABCDEF123456"),
                        ("limit", "25"),
                        ("shape", tango::SHAPE_CONTRACTS_MINIMAL),
                    ],
                )
            });
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    let owned = String::from("ABCDEF123456");
    for opts in [
        tango::ListContractsOptions::builder()
            .uei("ABCDEF123456")
            .build(),
        tango::ListContractsOptions::builder()
            .uei(owned.clone())
            .build(),
        tango::ListContractsOptions::builder().uei(&owned).build(),
    ] {
        c.list_contracts(opts).await.expect("contracts");
    }
    m.assert_hits_async(3).await;
}

#[tokio::test]
async fn list_lcats_sends_its_options_to_the_owners_route() {
    fn sent_every_option(req: &HttpMockRequest) -> bool {
        query_is(
            req,
            &[
                ("page", "2"),
                ("limit", "50"),
                ("shape", "labor_category,rate"),
                ("flat", "true"),
                ("joiner", "__"),
                ("ordering", "labor_category"),
                ("search", "software engineer"),
                ("region", "west"),
            ],
        )
    }
    let server = MockServer::start_async().await;
    let entity = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/entities/UEI123456789/lcats/")
                .matches(sent_every_option);
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let idv = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/api/idvs/I1/lcats/")
                .matches(sent_every_option);
            then.status(200).json_body(page(json!([])));
        })
        .await;
    let c = make_client(&server);
    let extra = std::collections::BTreeMap::from([("region".to_string(), "west".to_string())]);
    c.list_lcats(
        tango::ListLcatsOptions::builder()
            .uei("UEI123456789")
            .page(2u32)
            .limit(50u32)
            .shape("labor_category,rate")
            .flat(true)
            .joiner("__")
            .ordering("labor_category")
            .search("software engineer")
            .extra(extra.clone())
            .build(),
    )
    .await
    .expect("entity lcats");
    c.list_lcats(
        tango::ListLcatsOptions::builder()
            .idv_key("I1")
            .page(2u32)
            .limit(50u32)
            .shape("labor_category,rate")
            .flat(true)
            .joiner("__")
            .ordering("labor_category")
            .search("software engineer")
            .extra(extra)
            .build(),
    )
    .await
    .expect("idv lcats");
    entity.assert_async().await;
    idv.assert_async().await;
}
