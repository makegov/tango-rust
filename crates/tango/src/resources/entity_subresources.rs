//! Entity sub-resources: contracts, IDVs, OTAs, OTIDVs, subawards, LCATs,
//! metrics.
//!
//! Endpoints under `/api/entities/{uei}/…/`. Subawards take [`ListSubawardsOptions`]; contracts, IDVs, OTAs, OTIDVs, and LCATs share [`EntitySubresourceOptions`].

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, push_cursor, push_opt, push_page, push_shaping, Paging, DEFAULT_LIMIT,
};
use crate::models::{
    ContractRecord, IDVRecord, LcatRecord, OTARecord, OTIDVRecord, SubawardRecord,
};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use crate::resources::metrics::MetricsOptions;
use crate::resources::subawards::ListSubawardsOptions;
use crate::Record;
use bon::Builder;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Options for [`Client::get_entity_budget_flows`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct EntityBudgetFlowsOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size (default 25, server caps at 100).
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Restrict to one fiscal year (e.g. `2024`).
    pub fiscal_year: Option<u32>,
}

impl EntityBudgetFlowsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        if let Some(fy) = self.fiscal_year {
            q.push(("fiscal_year".into(), fy.to_string()));
        }
        q
    }
}

/// Options shared by the entity sub-resource lists
/// (`/api/entities/{uei}/contracts/`, `/idvs/`, `/otas/`, `/otidvs/`,
/// `/lcats/`).
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct EntitySubresourceOptions {
    /// 1-based page number, read only by the page-numbered LCATs list; the keyset routes ignore it and it is not sent to them.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size.
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Keyset cursor for the contracts, IDVs, OTAs, and OT IDVs lists; not sent to the page-numbered LCATs list.
    #[builder(into)]
    pub cursor: Option<String>,
    /// Comma-separated field selector.
    /// Unset sends the route's default: [`SHAPE_CONTRACTS_MINIMAL`](crate::SHAPE_CONTRACTS_MINIMAL), [`SHAPE_IDVS_MINIMAL`](crate::SHAPE_IDVS_MINIMAL), [`SHAPE_OTAS_MINIMAL`](crate::SHAPE_OTAS_MINIMAL), or [`SHAPE_OTIDVS_MINIMAL`](crate::SHAPE_OTIDVS_MINIMAL), and none on LCATs. An empty string sends no `shape`.
    #[builder(into)]
    pub shape: Option<String>,
    /// Collapse nested objects into dot-separated keys.
    #[builder(default)]
    pub flat: bool,
    /// When [`flat`](Self::flat) is also true, flatten list-valued fields.
    #[builder(default)]
    pub flat_lists: bool,
    /// Joiner for flattened keys (only sent when `flat=true`).
    #[builder(into)]
    pub joiner: Option<String>,
    /// Server-side sort spec. Endpoint-specific allowlist; prefix `-` for
    /// descending. The subawards endpoint enforces a stricter allowlist than
    /// most — pass values verbatim and let the server validate.
    #[builder(into)]
    pub ordering: Option<String>,
    /// Free-text search filter where supported by the endpoint.
    #[builder(into)]
    pub search: Option<String>,
    /// Escape hatch for filter keys not yet first-classed.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

impl EntitySubresourceOptions {
    pub(crate) fn to_query(
        &self,
        paging: Paging,
        default_shape: Option<&str>,
    ) -> Vec<(String, String)> {
        let mut q = Vec::new();
        match paging {
            Paging::Page => push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT)),
            Paging::Cursor => push_cursor(
                &mut q,
                self.cursor.as_deref(),
                self.limit,
                Some(DEFAULT_LIMIT),
            ),
        }
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            default_shape,
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

impl Client {
    /// `GET /api/entities/{uei}/contracts/` — contracts awarded to this entity.
    ///
    /// Sends [`SHAPE_CONTRACTS_MINIMAL`](crate::SHAPE_CONTRACTS_MINIMAL) unless `opts` names a `shape`.
    pub async fn list_entity_contracts(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> Result<Page<ContractRecord>> {
        list_entity_subresource(
            self,
            uei,
            "contracts",
            opts,
            Paging::Cursor,
            Some(crate::SHAPE_CONTRACTS_MINIMAL),
        )
        .await
    }

    /// Stream every contract awarded to `uei`.
    pub fn iterate_entity_contracts(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> PageStream<ContractRecord> {
        iterate_entity_subresource(
            self,
            uei.to_string(),
            "contracts",
            opts,
            Paging::Cursor,
            Some(crate::SHAPE_CONTRACTS_MINIMAL),
        )
    }

    /// `GET /api/entities/{uei}/idvs/` — IDVs held by this entity.
    ///
    /// Sends [`SHAPE_IDVS_MINIMAL`](crate::SHAPE_IDVS_MINIMAL) unless `opts` names a `shape`.
    pub async fn list_entity_idvs(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> Result<Page<IDVRecord>> {
        list_entity_subresource(
            self,
            uei,
            "idvs",
            opts,
            Paging::Cursor,
            Some(crate::SHAPE_IDVS_MINIMAL),
        )
        .await
    }

    /// Stream every IDV held by `uei`.
    pub fn iterate_entity_idvs(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> PageStream<IDVRecord> {
        iterate_entity_subresource(
            self,
            uei.to_string(),
            "idvs",
            opts,
            Paging::Cursor,
            Some(crate::SHAPE_IDVS_MINIMAL),
        )
    }

    /// `GET /api/entities/{uei}/otas/` — Other Transaction Awards held by this
    /// entity.
    ///
    /// Sends [`SHAPE_OTAS_MINIMAL`](crate::SHAPE_OTAS_MINIMAL) unless `opts` names a `shape`.
    pub async fn list_entity_otas(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> Result<Page<OTARecord>> {
        list_entity_subresource(
            self,
            uei,
            "otas",
            opts,
            Paging::Cursor,
            Some(crate::SHAPE_OTAS_MINIMAL),
        )
        .await
    }

    /// Stream every OTA held by `uei`.
    pub fn iterate_entity_otas(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> PageStream<OTARecord> {
        iterate_entity_subresource(
            self,
            uei.to_string(),
            "otas",
            opts,
            Paging::Cursor,
            Some(crate::SHAPE_OTAS_MINIMAL),
        )
    }

    /// `GET /api/entities/{uei}/otidvs/` — Other Transaction IDVs held by this
    /// entity.
    ///
    /// Sends [`SHAPE_OTIDVS_MINIMAL`](crate::SHAPE_OTIDVS_MINIMAL) unless `opts` names a `shape`.
    pub async fn list_entity_otidvs(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> Result<Page<OTIDVRecord>> {
        list_entity_subresource(
            self,
            uei,
            "otidvs",
            opts,
            Paging::Cursor,
            Some(crate::SHAPE_OTIDVS_MINIMAL),
        )
        .await
    }

    /// Stream every OTIDV held by `uei`.
    pub fn iterate_entity_otidvs(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> PageStream<OTIDVRecord> {
        iterate_entity_subresource(
            self,
            uei.to_string(),
            "otidvs",
            opts,
            Paging::Cursor,
            Some(crate::SHAPE_OTIDVS_MINIMAL),
        )
    }

    /// `GET /api/entities/{uei}/subawards/` — subawards reported against
    /// contracts held by this entity. Takes the [`ListSubawardsOptions`] filters; the route has no `search`.
    pub async fn list_entity_subawards(
        &self,
        uei: &str,
        opts: ListSubawardsOptions,
    ) -> Result<Page<SubawardRecord>> {
        if uei.is_empty() {
            return Err(Error::Validation {
                message: "list_entity_subawards: uei is required".into(),
                response: None,
            });
        }
        let q = opts.to_query();
        let path = format!("/api/entities/{}/subawards/", urlencoding(uei));
        self.get_page(&path, &q).await
    }

    /// Stream every subaward reported under `uei`.
    pub fn iterate_entity_subawards(
        &self,
        uei: &str,
        opts: ListSubawardsOptions,
    ) -> PageStream<SubawardRecord> {
        let opts = Arc::new(opts);
        let uei = Arc::new(uei.to_string());
        let fetch: FetchFn<SubawardRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            let uei = uei.clone();
            Box::pin(async move { client.list_entity_subawards(&uei, next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/entities/{uei}/lcats/` — Labor Categories advertised by this
    /// entity.
    pub async fn list_entity_lcats(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> Result<Page<LcatRecord>> {
        list_entity_subresource(self, uei, "lcats", opts, Paging::Page, None).await
    }

    /// Stream every LCAT advertised by `uei`.
    pub fn iterate_entity_lcats(
        &self,
        uei: &str,
        opts: EntitySubresourceOptions,
    ) -> PageStream<LcatRecord> {
        iterate_entity_subresource(self, uei.to_string(), "lcats", opts, Paging::Page, None)
    }

    /// `GET /api/entities/{uei}/budget-flows/` — the federal accounts that paid this entity, largest `contract_obligated` first, each with its budget-account context.
    ///
    /// Contract flows only: grant and assistance flows are not in this index.
    pub async fn get_entity_budget_flows(
        &self,
        uei: &str,
        opts: Option<EntityBudgetFlowsOptions>,
    ) -> Result<Page<Record>> {
        if uei.is_empty() {
            return Err(Error::Validation {
                message: "get_entity_budget_flows: uei is required".into(),
                response: None,
            });
        }
        let q = opts.unwrap_or_default().to_query();
        let path = format!("/api/entities/{}/budget-flows/", urlencoding(uei));
        self.get_page(&path, &q).await
    }

    /// Stream every federal account that paid `uei`, following the server's `page`.
    pub fn iterate_entity_budget_flows(
        &self,
        uei: &str,
        opts: Option<EntityBudgetFlowsOptions>,
    ) -> PageStream<Record> {
        let opts = Arc::new(opts.unwrap_or_default());
        let uei = Arc::new(uei.to_string());
        let fetch: FetchFn<Record> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            let uei = uei.clone();
            Box::pin(async move { client.get_entity_budget_flows(&uei, Some(next)).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/entities/{uei}/metrics/{months}/{period_grouping}/` — rolling
    /// windowed metrics for this entity. Mirrors the signature of the sibling
    /// SDKs (Node / Python / Go).
    ///
    /// `months` is the rolling-window length (must be > 0). `period_grouping`
    /// is typically `"month"` or `"quarter"`. `opts` carries `fiscal_year`, `group_by`, and `rolling`.
    pub async fn get_entity_metrics(
        &self,
        uei: &str,
        months: u32,
        period_grouping: &str,
        opts: Option<MetricsOptions>,
    ) -> Result<Record> {
        if uei.is_empty() {
            return Err(Error::Validation {
                message: "get_entity_metrics: uei is required".into(),
                response: None,
            });
        }
        if months == 0 {
            return Err(Error::Validation {
                message: "get_entity_metrics: months must be > 0".into(),
                response: None,
            });
        }
        if period_grouping.is_empty() {
            return Err(Error::Validation {
                message: "get_entity_metrics: period_grouping is required".into(),
                response: None,
            });
        }
        let path = format!(
            "/api/entities/{}/metrics/{}/{}/",
            urlencoding(uei),
            months,
            urlencoding(period_grouping),
        );
        let q = opts.unwrap_or_default().to_query();
        self.get_json::<Record>(&path, &q).await
    }
}

async fn list_entity_subresource<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    uei: &str,
    segment: &str,
    opts: EntitySubresourceOptions,
    paging: Paging,
    default_shape: Option<&str>,
) -> Result<Page<T>> {
    if uei.is_empty() {
        return Err(Error::Validation {
            message: "entity sub-resource: uei is required".into(),
            response: None,
        });
    }
    let q = opts.to_query(paging, default_shape);
    let path = format!("/api/entities/{}/{segment}/", urlencoding(uei));
    client.get_page(&path, &q).await
}

fn iterate_entity_subresource<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    uei: String,
    segment: &'static str,
    opts: EntitySubresourceOptions,
    paging: Paging,
    default_shape: Option<&'static str>,
) -> PageStream<T> {
    let opts = Arc::new(opts);
    let uei = Arc::new(uei);
    let fetch: FetchFn<T> = Box::new(move |client, page, cursor| {
        let mut next = (*opts).clone();
        next.page = page;
        next.cursor = cursor;
        let uei = uei.clone();
        Box::pin(async move {
            list_entity_subresource(&client, &uei, segment, next, paging, default_shape).await
        })
    });
    PageStream::new(client.clone(), fetch, paging)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_q(q: &[(String, String)], k: &str) -> Option<String> {
        q.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone())
    }

    #[test]
    fn options_emit_pagination_shape_and_search() {
        let opts = EntitySubresourceOptions::builder()
            .limit(10u32)
            .shape("contracts(minimal)")
            .ordering("-award_date")
            .search("software")
            .build();
        let q = opts.to_query(Paging::Cursor, None);
        assert_eq!(get_q(&q, "limit").as_deref(), Some("10"));
        assert_eq!(get_q(&q, "shape").as_deref(), Some("contracts(minimal)"));
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("-award_date"));
        assert_eq!(get_q(&q, "search").as_deref(), Some("software"));
        assert!(!q.iter().any(|(k, _)| k == "joiner"));
    }

    #[test]
    fn each_route_gets_only_its_own_paging_param() {
        let opts = EntitySubresourceOptions::builder()
            .page(2u32)
            .cursor("abc")
            .build();
        let keyset = opts.to_query(Paging::Cursor, None);
        assert_eq!(get_q(&keyset, "cursor").as_deref(), Some("abc"));
        assert_eq!(get_q(&keyset, "page"), None);
        let paged = opts.to_query(Paging::Page, None);
        assert_eq!(get_q(&paged, "page").as_deref(), Some("2"));
        assert_eq!(get_q(&paged, "cursor"), None);
    }

    #[test]
    fn joiner_only_when_flat() {
        let opts = EntitySubresourceOptions::builder()
            .joiner("__".to_string())
            .build();
        let q = opts.to_query(Paging::Cursor, None);
        assert!(!q.iter().any(|(k, _)| k == "joiner"));

        let opts = EntitySubresourceOptions::builder()
            .flat(true)
            .joiner("__".to_string())
            .build();
        let q = opts.to_query(Paging::Cursor, None);
        assert!(q.contains(&("joiner".into(), "__".into())));
    }

    #[test]
    fn extra_forwards_arbitrary_params() {
        let mut extra = BTreeMap::new();
        extra.insert("custom_x".to_string(), "val".to_string());
        let opts = EntitySubresourceOptions::builder().extra(extra).build();
        let q = opts.to_query(Paging::Cursor, None);
        assert!(q.contains(&("custom_x".into(), "val".into())));
    }

    #[tokio::test]
    async fn list_entity_contracts_empty_uei_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_entity_contracts("", EntitySubresourceOptions::default())
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("uei")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn list_entity_subawards_empty_uei_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_entity_subawards("", ListSubawardsOptions::default())
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("uei")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn budget_flows_options_emit_fiscal_year() {
        let q = EntityBudgetFlowsOptions::builder()
            .fiscal_year(2024u32)
            .limit(10u32)
            .build()
            .to_query();
        assert_eq!(
            q,
            vec![
                ("limit".to_string(), "10".to_string()),
                ("fiscal_year".to_string(), "2024".to_string())
            ]
        );
    }

    #[tokio::test]
    async fn get_entity_budget_flows_empty_uei_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .get_entity_budget_flows("", None)
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("uei")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn get_entity_metrics_empty_uei_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .get_entity_metrics("", 12, "month", None)
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("uei")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn get_entity_metrics_zero_months_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .get_entity_metrics("ABC123DEF456", 0, "month", None)
            .await
            .expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    #[tokio::test]
    async fn get_entity_metrics_empty_period_grouping_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .get_entity_metrics("ABC123DEF456", 12, "", None)
            .await
            .expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }
}
