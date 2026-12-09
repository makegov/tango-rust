//! IDV sub-resources: awards, child IDVs, transactions, LCATs.
//!
//! Awards take [`ListIdvAwardsOptions`], child IDVs [`ListIdvChildIdvsOptions`], transactions [`ListTransactionsOptions`], and LCATs [`IdvSubresourceOptions`].

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, deprecated_ignored_setters, push_cursor, push_opt, push_page, push_shaping,
    Paging, DEFAULT_LIMIT,
};
use crate::models::{ContractRecord, IDVRecord, LcatRecord};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use crate::resources::contracts::ListTransactionsOptions;
use crate::Record;
use bon::Builder;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Options for [`Client::list_idv_awards`] and [`Client::iterate_idv_awards`]: the awards (task and delivery orders) under one IDV, filtered like [`Client::list_contracts`].
///
/// The route is keyset-paginated, so it pages with `cursor`, never `page`.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListIdvAwardsOptions {
    /// Page size.
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Keyset cursor: pass the `cursor` from the previous [`Page`](crate::Page).
    #[builder(into)]
    pub cursor: Option<String>,
    /// Comma-separated field selector.
    /// Unset sends [`SHAPE_CONTRACTS_MINIMAL`](crate::SHAPE_CONTRACTS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
    #[builder(into)]
    pub shape: Option<String>,
    /// Collapse nested objects into dot-separated keys.
    #[builder(default)]
    pub flat: bool,
    /// When [`flat`](Self::flat) is also true, flatten list-valued fields.
    #[builder(default)]
    pub flat_lists: bool,
    /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
    #[builder(into)]
    pub joiner: Option<String>,

    /// Single-day `award_date` filter (ISO `YYYY-MM-DD`).
    #[builder(into)]
    pub award_date: Option<String>,
    /// Lower bound for `award_date` (inclusive).
    #[builder(into)]
    pub award_date_gte: Option<String>,
    /// Upper bound for `award_date` (inclusive).
    #[builder(into)]
    pub award_date_lte: Option<String>,
    /// `award_type` filter (e.g. `"BPA Call"`).
    #[builder(into)]
    pub award_type: Option<String>,
    /// Awarding agency (name, abbreviation, or code).
    #[builder(into)]
    pub awarding_agency: Option<String>,
    /// Funding agency (name, abbreviation, or code).
    #[builder(into)]
    pub funding_agency: Option<String>,
    /// FPDS commercial item acquisition procedures code (`A` through `E`); OR several with `|`.
    #[builder(into)]
    pub commercial_item_acquisition_procedures: Option<String>,
    /// Lower bound for the expiration date.
    #[builder(into)]
    pub expiring_gte: Option<String>,
    /// Upper bound for the expiration date.
    #[builder(into)]
    pub expiring_lte: Option<String>,
    /// `fiscal_year` filter.
    #[builder(into)]
    pub fiscal_year: Option<String>,
    /// Lower bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_gte: Option<String>,
    /// Upper bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_lte: Option<String>,
    /// Tango award key; OR several with `|`.
    #[builder(into)]
    pub key: Option<String>,
    /// NAICS code.
    #[builder(into)]
    pub naics: Option<String>,
    /// Lower bound for `obligated` (dollars).
    #[builder(into)]
    pub obligated_gte: Option<String>,
    /// Upper bound for `obligated` (dollars).
    #[builder(into)]
    pub obligated_lte: Option<String>,
    /// Procurement Instrument Identifier.
    #[builder(into)]
    pub piid: Option<String>,
    /// Lower bound for the period-of-performance end date.
    #[builder(into)]
    pub pop_end_date_gte: Option<String>,
    /// Upper bound for the period-of-performance end date.
    #[builder(into)]
    pub pop_end_date_lte: Option<String>,
    /// Lower bound for the period-of-performance start date.
    #[builder(into)]
    pub pop_start_date_gte: Option<String>,
    /// Upper bound for the period-of-performance start date.
    #[builder(into)]
    pub pop_start_date_lte: Option<String>,
    /// PSC code.
    #[builder(into)]
    pub psc: Option<String>,
    /// Recipient name.
    #[builder(into)]
    pub recipient: Option<String>,
    /// Set-aside code.
    #[builder(into)]
    pub set_aside: Option<String>,
    /// Recipient UEI; OR several with `|`.
    #[builder(into)]
    pub uei: Option<String>,
    /// Free-text search.
    #[builder(into)]
    pub search: Option<String>,
    /// Server-side sort spec (prefix `-` for descending).
    #[builder(into)]
    pub ordering: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

impl ListIdvAwardsOptions {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_cursor(
            &mut q,
            self.cursor.as_deref(),
            self.limit,
            Some(DEFAULT_LIMIT),
        );
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_CONTRACTS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "award_date", self.award_date.as_deref());
        push_opt(&mut q, "award_date_gte", self.award_date_gte.as_deref());
        push_opt(&mut q, "award_date_lte", self.award_date_lte.as_deref());
        push_opt(&mut q, "award_type", self.award_type.as_deref());
        push_opt(&mut q, "awarding_agency", self.awarding_agency.as_deref());
        push_opt(&mut q, "funding_agency", self.funding_agency.as_deref());
        push_opt(
            &mut q,
            "commercial_item_acquisition_procedures",
            self.commercial_item_acquisition_procedures.as_deref(),
        );
        push_opt(&mut q, "expiring_gte", self.expiring_gte.as_deref());
        push_opt(&mut q, "expiring_lte", self.expiring_lte.as_deref());
        push_opt(&mut q, "fiscal_year", self.fiscal_year.as_deref());
        push_opt(&mut q, "fiscal_year_gte", self.fiscal_year_gte.as_deref());
        push_opt(&mut q, "fiscal_year_lte", self.fiscal_year_lte.as_deref());
        push_opt(&mut q, "key", self.key.as_deref());
        push_opt(&mut q, "naics", self.naics.as_deref());
        push_opt(&mut q, "obligated_gte", self.obligated_gte.as_deref());
        push_opt(&mut q, "obligated_lte", self.obligated_lte.as_deref());
        push_opt(&mut q, "piid", self.piid.as_deref());
        push_opt(&mut q, "pop_end_date_gte", self.pop_end_date_gte.as_deref());
        push_opt(&mut q, "pop_end_date_lte", self.pop_end_date_lte.as_deref());
        push_opt(
            &mut q,
            "pop_start_date_gte",
            self.pop_start_date_gte.as_deref(),
        );
        push_opt(
            &mut q,
            "pop_start_date_lte",
            self.pop_start_date_lte.as_deref(),
        );
        push_opt(&mut q, "psc", self.psc.as_deref());
        push_opt(&mut q, "recipient", self.recipient.as_deref());
        push_opt(&mut q, "set_aside", self.set_aside.as_deref());
        push_opt(&mut q, "uei", self.uei.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

/// Options for [`Client::list_idv_child_idvs`] and [`Client::iterate_idv_child_idvs`]: the IDVs nested under one IDV, filtered like [`Client::list_idvs`].
///
/// The route is keyset-paginated, so it pages with `cursor`, never `page`.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListIdvChildIdvsOptions {
    /// Page size.
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Keyset cursor: pass the `cursor` from the previous [`Page`](crate::Page).
    #[builder(into)]
    pub cursor: Option<String>,
    /// Comma-separated field selector.
    /// Unset sends [`SHAPE_IDVS_MINIMAL`](crate::SHAPE_IDVS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
    #[builder(into)]
    pub shape: Option<String>,
    /// Collapse nested objects into dot-separated keys.
    #[builder(default)]
    pub flat: bool,
    /// When [`flat`](Self::flat) is also true, flatten list-valued fields.
    #[builder(default)]
    pub flat_lists: bool,
    /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
    #[builder(into)]
    pub joiner: Option<String>,

    /// Single-day `award_date` filter (ISO `YYYY-MM-DD`).
    #[builder(into)]
    pub award_date: Option<String>,
    /// Lower bound for `award_date` (inclusive).
    #[builder(into)]
    pub award_date_gte: Option<String>,
    /// Upper bound for `award_date` (inclusive).
    #[builder(into)]
    pub award_date_lte: Option<String>,
    /// Awarding agency (name, abbreviation, or code).
    #[builder(into)]
    pub awarding_agency: Option<String>,
    /// Funding agency (name, abbreviation, or code).
    #[builder(into)]
    pub funding_agency: Option<String>,
    /// FPDS commercial item acquisition procedures code (`A` through `E`); OR several with `|`.
    #[builder(into)]
    pub commercial_item_acquisition_procedures: Option<String>,
    /// Lower bound for the expiration date.
    #[builder(into)]
    pub expiring_gte: Option<String>,
    /// Upper bound for the expiration date.
    #[builder(into)]
    pub expiring_lte: Option<String>,
    /// `fiscal_year` filter.
    #[builder(into)]
    pub fiscal_year: Option<String>,
    /// Lower bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_gte: Option<String>,
    /// Upper bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_lte: Option<String>,
    /// IDV type code.
    #[builder(into)]
    pub idv_type: Option<String>,
    /// Tango award key; OR several with `|`.
    #[builder(into)]
    pub key: Option<String>,
    /// Lower bound for the last date to order.
    #[builder(into)]
    pub last_date_to_order_gte: Option<String>,
    /// Upper bound for the last date to order.
    #[builder(into)]
    pub last_date_to_order_lte: Option<String>,
    /// NAICS code.
    #[builder(into)]
    pub naics: Option<String>,
    /// Procurement Instrument Identifier.
    #[builder(into)]
    pub piid: Option<String>,
    /// Lower bound for the period-of-performance start date.
    #[builder(into)]
    pub pop_start_date_gte: Option<String>,
    /// Upper bound for the period-of-performance start date.
    #[builder(into)]
    pub pop_start_date_lte: Option<String>,
    /// PSC code.
    #[builder(into)]
    pub psc: Option<String>,
    /// Recipient name.
    #[builder(into)]
    pub recipient: Option<String>,
    /// Set-aside code.
    #[builder(into)]
    pub set_aside: Option<String>,
    /// Recipient UEI; OR several with `|`.
    #[builder(into)]
    pub uei: Option<String>,
    /// Free-text search.
    #[builder(into)]
    pub search: Option<String>,
    /// Server-side sort spec (prefix `-` for descending).
    #[builder(into)]
    pub ordering: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

impl ListIdvChildIdvsOptions {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_cursor(
            &mut q,
            self.cursor.as_deref(),
            self.limit,
            Some(DEFAULT_LIMIT),
        );
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_IDVS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "award_date", self.award_date.as_deref());
        push_opt(&mut q, "award_date_gte", self.award_date_gte.as_deref());
        push_opt(&mut q, "award_date_lte", self.award_date_lte.as_deref());
        push_opt(&mut q, "awarding_agency", self.awarding_agency.as_deref());
        push_opt(&mut q, "funding_agency", self.funding_agency.as_deref());
        push_opt(
            &mut q,
            "commercial_item_acquisition_procedures",
            self.commercial_item_acquisition_procedures.as_deref(),
        );
        push_opt(&mut q, "expiring_gte", self.expiring_gte.as_deref());
        push_opt(&mut q, "expiring_lte", self.expiring_lte.as_deref());
        push_opt(&mut q, "fiscal_year", self.fiscal_year.as_deref());
        push_opt(&mut q, "fiscal_year_gte", self.fiscal_year_gte.as_deref());
        push_opt(&mut q, "fiscal_year_lte", self.fiscal_year_lte.as_deref());
        push_opt(&mut q, "idv_type", self.idv_type.as_deref());
        push_opt(&mut q, "key", self.key.as_deref());
        push_opt(
            &mut q,
            "last_date_to_order_gte",
            self.last_date_to_order_gte.as_deref(),
        );
        push_opt(
            &mut q,
            "last_date_to_order_lte",
            self.last_date_to_order_lte.as_deref(),
        );
        push_opt(&mut q, "naics", self.naics.as_deref());
        push_opt(&mut q, "piid", self.piid.as_deref());
        push_opt(
            &mut q,
            "pop_start_date_gte",
            self.pop_start_date_gte.as_deref(),
        );
        push_opt(
            &mut q,
            "pop_start_date_lte",
            self.pop_start_date_lte.as_deref(),
        );
        push_opt(&mut q, "psc", self.psc.as_deref());
        push_opt(&mut q, "recipient", self.recipient.as_deref());
        push_opt(&mut q, "set_aside", self.set_aside.as_deref());
        push_opt(&mut q, "uei", self.uei.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

/// Options for [`Client::list_idv_lcats`] and [`Client::iterate_idv_lcats`].
///
/// Carries pagination + shape + ordering + search + joiner. Use the `extra`
/// field to forward filters not yet first-classed on this struct.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct IdvSubresourceOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size.
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Not sent: the route is page-numbered, so a cursor is ignored. Use [`page`](Self::page).
    #[deprecated(
        note = "ignored and never sent; the route is page-numbered. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = cursor_internal))]
    pub cursor: Option<String>,
    /// Comma-separated field selector.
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
    /// Server-side sort spec (prefix `-` for descending).
    #[builder(into)]
    pub ordering: Option<String>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Escape hatch for filter keys not yet first-classed.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(IdvSubresourceOptionsBuilder, idv_subresource_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl IdvSubresourceOptions {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            None,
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
    /// `GET /api/idvs/{key}/awards/` — task-order awards under a parent IDV.
    pub async fn list_idv_awards(
        &self,
        key: &str,
        opts: ListIdvAwardsOptions,
    ) -> Result<Page<ContractRecord>> {
        list_idv_child(self, key, "awards", opts.to_query()).await
    }

    /// Stream every task-order award under `key`.
    pub fn iterate_idv_awards(
        &self,
        key: &str,
        opts: ListIdvAwardsOptions,
    ) -> PageStream<ContractRecord> {
        let opts = Arc::new(opts);
        let key = Arc::new(key.to_string());
        let fetch: FetchFn<ContractRecord> = Box::new(move |client, _page, cursor| {
            let mut next = (*opts).clone();
            next.cursor = cursor;
            let key = key.clone();
            Box::pin(async move { client.list_idv_awards(&key, next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Cursor)
    }

    /// `GET /api/idvs/{key}/idvs/` — child IDVs nested under a parent IDV.
    pub async fn list_idv_child_idvs(
        &self,
        key: &str,
        opts: ListIdvChildIdvsOptions,
    ) -> Result<Page<IDVRecord>> {
        list_idv_child(self, key, "idvs", opts.to_query()).await
    }

    /// Stream every child IDV under `key`.
    pub fn iterate_idv_child_idvs(
        &self,
        key: &str,
        opts: ListIdvChildIdvsOptions,
    ) -> PageStream<IDVRecord> {
        let opts = Arc::new(opts);
        let key = Arc::new(key.to_string());
        let fetch: FetchFn<IDVRecord> = Box::new(move |client, _page, cursor| {
            let mut next = (*opts).clone();
            next.cursor = cursor;
            let key = key.clone();
            Box::pin(async move { client.list_idv_child_idvs(&key, next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Cursor)
    }

    /// `GET /api/idvs/{key}/transactions/` — raw transaction history backing
    /// an IDV. The route takes only `page` and `limit`.
    pub async fn list_idv_transactions(
        &self,
        key: &str,
        opts: ListTransactionsOptions,
    ) -> Result<Page<Record>> {
        if key.is_empty() {
            return Err(Error::Validation {
                message: "list_idv_transactions: key is required".into(),
                response: None,
            });
        }
        let q = opts.to_query();
        let path = format!("/api/idvs/{}/transactions/", urlencoding(key));
        self.get_page(&path, &q).await
    }

    /// Stream every transaction backing `key`.
    pub fn iterate_idv_transactions(
        &self,
        key: &str,
        opts: ListTransactionsOptions,
    ) -> PageStream<Record> {
        let opts = Arc::new(opts);
        let key = Arc::new(key.to_string());
        let fetch: FetchFn<Record> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            let key = key.clone();
            Box::pin(async move { client.list_idv_transactions(&key, next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/idvs/{key}/lcats/` — Labor Categories (LCATs) under an IDV.
    pub async fn list_idv_lcats(
        &self,
        key: &str,
        opts: IdvSubresourceOptions,
    ) -> Result<Page<LcatRecord>> {
        list_idv_subresource(self, key, "lcats", opts).await
    }

    /// Stream every LCAT under `key`.
    pub fn iterate_idv_lcats(
        &self,
        key: &str,
        opts: IdvSubresourceOptions,
    ) -> PageStream<LcatRecord> {
        iterate_idv_subresource(self, key.to_string(), "lcats", opts)
    }
}

async fn list_idv_subresource<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    key: &str,
    segment: &str,
    opts: IdvSubresourceOptions,
) -> Result<Page<T>> {
    list_idv_child(client, key, segment, opts.to_query()).await
}

async fn list_idv_child<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    key: &str,
    segment: &str,
    q: Vec<(String, String)>,
) -> Result<Page<T>> {
    if key.is_empty() {
        return Err(Error::Validation {
            message: "IDV sub-resource: key is required".into(),
            response: None,
        });
    }
    let path = format!("/api/idvs/{}/{segment}/", urlencoding(key));
    client.get_page(&path, &q).await
}

fn iterate_idv_subresource<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    key: String,
    segment: &'static str,
    opts: IdvSubresourceOptions,
) -> PageStream<T> {
    let opts = Arc::new(opts);
    let key = Arc::new(key);
    let fetch: FetchFn<T> = Box::new(move |client, page, _cursor| {
        let mut next = (*opts).clone();
        next.page = page;
        let key = key.clone();
        Box::pin(async move { list_idv_subresource(&client, &key, segment, next).await })
    });
    PageStream::new(client.clone(), fetch, Paging::Page)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_q(q: &[(String, String)], k: &str) -> Option<String> {
        q.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone())
    }

    #[test]
    fn options_emit_pagination_and_search() {
        let opts = IdvSubresourceOptions::builder()
            .limit(10u32)
            .ordering("-award_date")
            .search("software")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "limit").as_deref(), Some("10"));
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("-award_date"));
        assert_eq!(get_q(&q, "search").as_deref(), Some("software"));
    }

    #[test]
    fn joiner_only_when_flat() {
        let opts = IdvSubresourceOptions::builder()
            .joiner("__".to_string())
            .build();
        let q = opts.to_query();
        assert!(!q.iter().any(|(k, _)| k == "joiner"));

        let opts = IdvSubresourceOptions::builder()
            .flat(true)
            .joiner("__".to_string())
            .build();
        let q = opts.to_query();
        assert!(q.contains(&("joiner".into(), "__".into())));
    }

    #[test]
    fn extra_forwards_arbitrary_params() {
        let mut extra = BTreeMap::new();
        extra.insert("region".to_string(), "west".to_string());
        let opts = IdvSubresourceOptions::builder().extra(extra).build();
        let q = opts.to_query();
        assert!(q.contains(&("region".into(), "west".into())));
    }

    #[tokio::test]
    async fn list_idv_awards_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_idv_awards("", ListIdvAwardsOptions::default())
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("key")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn list_idv_lcats_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_idv_lcats("", IdvSubresourceOptions::default())
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("key")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }
}
