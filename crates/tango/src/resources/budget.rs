//! `/api/budget/accounts/` — federal-account x fiscal-year budget rollups.
//!
//! One row per `(federal_account_symbol, fiscal_year)` covering the full
//! budget lifecycle (requested → enacted → apportioned → obligated →
//! outlayed), pre-computed ratios + trends, the contract/assistance/unlinked
//! breakdown, and request-vs-actual contract spend. The schema is wide
//! (~63 fields) and shape-driven, so every method returns the untyped
//! [`Record`] map like the other resource families.
//! The `source_anomalies` list in each row decodes with
//! [`BudgetSourceAnomaly::from_record`](crate::models::BudgetSourceAnomaly::from_record),
//! and [`budget_data_through_period`](crate::models::budget_data_through_period) reads `data_through_period`.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, deprecated_ignored_setters, push_opt, push_opt_bool, push_page, push_shaping,
    shape_options, Paging, DEFAULT_LIMIT,
};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use crate::Record;
use bon::Builder;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Options for [`Client::list_budget_accounts`] and [`Client::iterate_budget_accounts`].
///
/// The API rejects an unknown filter name with a 400 rather than ignoring it.
/// The `__gte` and `__lte` range filters on the numeric lifecycle and ratio fields (e.g. `enacted_ba__gte`) are reachable via the [`extra`](Self::extra) map.
/// There is no filter on `source_anomalies`; it is in the default shape, so every row already carries it.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListBudgetAccountsOptions {
    // ----- Pagination + shape -----
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size (server caps at 100).
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Not sent: the route is page-numbered, so a cursor is ignored. Use [`page`](Self::page).
    #[deprecated(
        note = "ignored and never sent; the route is page-numbered. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = cursor_internal))]
    pub cursor: Option<String>,
    /// Comma-separated field selector. Use
    /// [`SHAPE_BUDGET_ACCOUNTS_MINIMAL`](crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL)
    /// or roll your own.
    /// Unset sends [`SHAPE_BUDGET_ACCOUNTS_MINIMAL`](crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    // ----- Resource filters -----
    /// Federal account symbol filter (exact, e.g. `"097-0100"`).
    #[builder(into)]
    pub federal_account_symbol: Option<String>,
    /// `fiscal_year` filter (exact).
    #[builder(into)]
    pub fiscal_year: Option<String>,
    /// Lower bound for `fiscal_year` (inclusive).
    #[builder(into)]
    pub fiscal_year_gte: Option<String>,
    /// Upper bound for `fiscal_year` (inclusive).
    #[builder(into)]
    pub fiscal_year_lte: Option<String>,
    /// `data_through_period` filter (exact): the File A fiscal period (1-12) the account-year's figures run through.
    #[builder(into)]
    pub data_through_period: Option<String>,
    /// Lower bound for `data_through_period` (inclusive).
    #[builder(into)]
    pub data_through_period_gte: Option<String>,
    /// Upper bound for `data_through_period` (inclusive).
    #[builder(into)]
    pub data_through_period_lte: Option<String>,
    /// `Some(true)` keeps only rows with no File A data (null `data_through_period`), `Some(false)` only rows with it (sent as `data_through_period__isnull`).
    pub data_through_period_isnull: Option<bool>,
    /// A Tango agency name, abbreviation, code or organization key (e.g. `EPA`), matched against the account's resolved organization. Matches by name, abbreviation, or code (CGAC, FPDS, Federal Hierarchy key or AAC) and includes every sub-agency and office beneath it; OR several with `|`. A token that does not resolve falls back to an exact match on `agency_code`.
    #[builder(into)]
    pub agency: Option<String>,
    /// Agency code filter (exact).
    #[builder(into)]
    pub agency_code: Option<String>,
    /// Bureau name filter (exact).
    #[builder(into)]
    pub bureau_name: Option<String>,
    /// Case-insensitive substring match on the account title (sent as `account_title__icontains`).
    #[builder(into)]
    pub account_title: Option<String>,
    /// Budget subfunction code filter (exact).
    #[builder(into)]
    pub subfunction_code: Option<String>,
    /// Bureau of Economic Analysis category filter (exact).
    #[builder(into)]
    pub bea_category: Option<String>,
    /// On/off-budget flag filter (exact).
    #[builder(into)]
    pub on_off_budget: Option<String>,
    /// Account category filter (exact): `budgetary` or `credit_financing` today.
    /// Credit financing accounts have no enacted budget authority (`enacted_ba` is null) and are left out of organization budget totals.
    #[builder(into)]
    pub account_category: Option<String>,
    /// Several account categories, comma-separated (sent as `account_category__in`).
    #[builder(into)]
    pub account_category_in: Option<String>,
    /// Several agency codes, comma-separated (sent as `agency_code__in`).
    #[builder(into)]
    pub agency_code_in: Option<String>,
    /// Several BEA categories, comma-separated (sent as `bea_category__in`).
    #[builder(into)]
    pub bea_category_in: Option<String>,
    /// Case-insensitive substring match on the bureau name (sent as `bureau_name__icontains`).
    #[builder(into)]
    pub bureau_name_icontains: Option<String>,
    /// Several bureau names, comma-separated (sent as `bureau_name__in`).
    #[builder(into)]
    pub bureau_name_in: Option<String>,
    /// Several federal account symbols, comma-separated (sent as `federal_account_symbol__in`).
    #[builder(into)]
    pub federal_account_symbol_in: Option<String>,
    /// Several fiscal years, comma-separated (sent as `fiscal_year__in`).
    #[builder(into)]
    pub fiscal_year_in: Option<String>,
    /// Several subfunction codes, comma-separated (sent as `subfunction_code__in`).
    #[builder(into)]
    pub subfunction_code_in: Option<String>,

    // ----- Exact-match filters on the numeric lifecycle and ratio fields -----
    /// `actual_vs_requested_contract` filter (exact).
    #[builder(into)]
    pub actual_vs_requested_contract: Option<String>,
    /// `actual_vs_requested_contract_capped` filter (exact).
    #[builder(into)]
    pub actual_vs_requested_contract_capped: Option<String>,
    /// `apportioned` filter (exact).
    #[builder(into)]
    pub apportioned: Option<String>,
    /// `apportioned_to_enacted_pct` filter (exact).
    #[builder(into)]
    pub apportioned_to_enacted_pct: Option<String>,
    /// `apportioned_to_enacted_pct_capped` filter (exact).
    #[builder(into)]
    pub apportioned_to_enacted_pct_capped: Option<String>,
    /// `assistance_obligated` filter (exact).
    #[builder(into)]
    pub assistance_obligated: Option<String>,
    /// `assistance_outlayed` filter (exact).
    #[builder(into)]
    pub assistance_outlayed: Option<String>,
    /// `ba_growth_next_year_pct` filter (exact).
    #[builder(into)]
    pub ba_growth_next_year_pct: Option<String>,
    /// `contract_obligated` filter (exact).
    #[builder(into)]
    pub contract_obligated: Option<String>,
    /// `contract_outlayed` filter (exact).
    #[builder(into)]
    pub contract_outlayed: Option<String>,
    /// `contract_share_of_obligated_capped` filter (exact).
    #[builder(into)]
    pub contract_share_of_obligated_capped: Option<String>,
    /// `enacted_ba` filter (exact).
    #[builder(into)]
    pub enacted_ba: Option<String>,
    /// `enacted_ba_5yr_cagr` filter (exact).
    #[builder(into)]
    pub enacted_ba_5yr_cagr: Option<String>,
    /// `enacted_ba_yoy_pct` filter (exact).
    #[builder(into)]
    pub enacted_ba_yoy_pct: Option<String>,
    /// `obligated_to_apportioned_pct` filter (exact).
    #[builder(into)]
    pub obligated_to_apportioned_pct: Option<String>,
    /// `obligated_to_apportioned_pct_capped` filter (exact).
    #[builder(into)]
    pub obligated_to_apportioned_pct_capped: Option<String>,
    /// `obligated_to_enacted_pct` filter (exact).
    #[builder(into)]
    pub obligated_to_enacted_pct: Option<String>,
    /// `obligated_to_enacted_pct_capped` filter (exact).
    #[builder(into)]
    pub obligated_to_enacted_pct_capped: Option<String>,
    /// `obligated_total` filter (exact).
    #[builder(into)]
    pub obligated_total: Option<String>,
    /// `obligated_yoy_pct` filter (exact).
    #[builder(into)]
    pub obligated_yoy_pct: Option<String>,
    /// `outlayed_to_obligated_pct` filter (exact).
    #[builder(into)]
    pub outlayed_to_obligated_pct: Option<String>,
    /// `outlayed_to_obligated_pct_capped` filter (exact).
    #[builder(into)]
    pub outlayed_to_obligated_pct_capped: Option<String>,
    /// `outlayed_total` filter (exact).
    #[builder(into)]
    pub outlayed_total: Option<String>,
    /// `requested_ba` filter (exact).
    #[builder(into)]
    pub requested_ba: Option<String>,
    /// `unobligated_balance` filter (exact).
    #[builder(into)]
    pub unobligated_balance: Option<String>,
    /// `unobligated_pct` filter (exact).
    #[builder(into)]
    pub unobligated_pct: Option<String>,

    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Server-side sort spec (prefix `-` for descending).
    /// The default is latest fiscal year first, then largest `enacted_ba`, with null `enacted_ba` last and `id` breaking ties.
    #[builder(into)]
    pub ordering: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct
    /// (e.g. the `__gte` / `__lte` range filters on the numeric metrics).
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListBudgetAccountsOptionsBuilder, list_budget_accounts_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListBudgetAccountsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(
            &mut q,
            "federal_account_symbol",
            self.federal_account_symbol.as_deref(),
        );
        push_opt(&mut q, "fiscal_year", self.fiscal_year.as_deref());
        push_opt(&mut q, "fiscal_year__gte", self.fiscal_year_gte.as_deref());
        push_opt(&mut q, "fiscal_year__lte", self.fiscal_year_lte.as_deref());
        push_opt(
            &mut q,
            "data_through_period",
            self.data_through_period.as_deref(),
        );
        push_opt(
            &mut q,
            "data_through_period__gte",
            self.data_through_period_gte.as_deref(),
        );
        push_opt(
            &mut q,
            "data_through_period__lte",
            self.data_through_period_lte.as_deref(),
        );
        push_opt_bool(
            &mut q,
            "data_through_period__isnull",
            self.data_through_period_isnull,
        );
        push_opt(&mut q, "agency", self.agency.as_deref());
        push_opt(&mut q, "agency_code", self.agency_code.as_deref());
        push_opt(&mut q, "bureau_name", self.bureau_name.as_deref());
        push_opt(
            &mut q,
            "account_title__icontains",
            self.account_title.as_deref(),
        );
        push_opt(&mut q, "subfunction_code", self.subfunction_code.as_deref());
        push_opt(&mut q, "bea_category", self.bea_category.as_deref());
        push_opt(&mut q, "on_off_budget", self.on_off_budget.as_deref());
        push_opt(&mut q, "account_category", self.account_category.as_deref());
        push_opt(
            &mut q,
            "account_category__in",
            self.account_category_in.as_deref(),
        );
        push_opt(&mut q, "agency_code__in", self.agency_code_in.as_deref());
        push_opt(&mut q, "bea_category__in", self.bea_category_in.as_deref());
        push_opt(
            &mut q,
            "bureau_name__icontains",
            self.bureau_name_icontains.as_deref(),
        );
        push_opt(&mut q, "bureau_name__in", self.bureau_name_in.as_deref());
        push_opt(
            &mut q,
            "federal_account_symbol__in",
            self.federal_account_symbol_in.as_deref(),
        );
        push_opt(&mut q, "fiscal_year__in", self.fiscal_year_in.as_deref());
        push_opt(
            &mut q,
            "subfunction_code__in",
            self.subfunction_code_in.as_deref(),
        );
        push_opt(
            &mut q,
            "actual_vs_requested_contract",
            self.actual_vs_requested_contract.as_deref(),
        );
        push_opt(
            &mut q,
            "actual_vs_requested_contract_capped",
            self.actual_vs_requested_contract_capped.as_deref(),
        );
        push_opt(&mut q, "apportioned", self.apportioned.as_deref());
        push_opt(
            &mut q,
            "apportioned_to_enacted_pct",
            self.apportioned_to_enacted_pct.as_deref(),
        );
        push_opt(
            &mut q,
            "apportioned_to_enacted_pct_capped",
            self.apportioned_to_enacted_pct_capped.as_deref(),
        );
        push_opt(
            &mut q,
            "assistance_obligated",
            self.assistance_obligated.as_deref(),
        );
        push_opt(
            &mut q,
            "assistance_outlayed",
            self.assistance_outlayed.as_deref(),
        );
        push_opt(
            &mut q,
            "ba_growth_next_year_pct",
            self.ba_growth_next_year_pct.as_deref(),
        );
        push_opt(
            &mut q,
            "contract_obligated",
            self.contract_obligated.as_deref(),
        );
        push_opt(
            &mut q,
            "contract_outlayed",
            self.contract_outlayed.as_deref(),
        );
        push_opt(
            &mut q,
            "contract_share_of_obligated_capped",
            self.contract_share_of_obligated_capped.as_deref(),
        );
        push_opt(&mut q, "enacted_ba", self.enacted_ba.as_deref());
        push_opt(
            &mut q,
            "enacted_ba_5yr_cagr",
            self.enacted_ba_5yr_cagr.as_deref(),
        );
        push_opt(
            &mut q,
            "enacted_ba_yoy_pct",
            self.enacted_ba_yoy_pct.as_deref(),
        );
        push_opt(
            &mut q,
            "obligated_to_apportioned_pct",
            self.obligated_to_apportioned_pct.as_deref(),
        );
        push_opt(
            &mut q,
            "obligated_to_apportioned_pct_capped",
            self.obligated_to_apportioned_pct_capped.as_deref(),
        );
        push_opt(
            &mut q,
            "obligated_to_enacted_pct",
            self.obligated_to_enacted_pct.as_deref(),
        );
        push_opt(
            &mut q,
            "obligated_to_enacted_pct_capped",
            self.obligated_to_enacted_pct_capped.as_deref(),
        );
        push_opt(&mut q, "obligated_total", self.obligated_total.as_deref());
        push_opt(
            &mut q,
            "obligated_yoy_pct",
            self.obligated_yoy_pct.as_deref(),
        );
        push_opt(
            &mut q,
            "outlayed_to_obligated_pct",
            self.outlayed_to_obligated_pct.as_deref(),
        );
        push_opt(
            &mut q,
            "outlayed_to_obligated_pct_capped",
            self.outlayed_to_obligated_pct_capped.as_deref(),
        );
        push_opt(&mut q, "outlayed_total", self.outlayed_total.as_deref());
        push_opt(&mut q, "requested_ba", self.requested_ba.as_deref());
        push_opt(
            &mut q,
            "unobligated_balance",
            self.unobligated_balance.as_deref(),
        );
        push_opt(&mut q, "unobligated_pct", self.unobligated_pct.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

/// Options for [`Client::get_budget_account_quarters`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct BudgetAccountQuartersOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size (default 25, server caps at 100).
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Narrow to a single Treasury Account Symbol. Omit to get every TAS that rolls up under the federal account.
    #[builder(into)]
    pub tas: Option<String>,
}

impl BudgetAccountQuartersOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_opt(&mut q, "tas", self.tas.as_deref());
        q
    }
}

/// Options for [`Client::get_budget_account_recipients`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct BudgetAccountRecipientsOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size (default 25, server caps at 100).
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Narrow to a single funding office (an organization UUID).
    #[builder(into)]
    pub funding_organization_id: Option<String>,
}

impl BudgetAccountRecipientsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_opt(
            &mut q,
            "funding_organization_id",
            self.funding_organization_id.as_deref(),
        );
        q
    }
}

shape_options!(
    /// Options for [`Client::get_budget_account`]: shaping only, since a detail route takes no paging params.
    GetBudgetAccountOptions
);

impl Client {
    /// `GET /api/budget/accounts/` — one page of budget-account rollups.
    pub async fn list_budget_accounts(
        &self,
        opts: ListBudgetAccountsOptions,
    ) -> Result<Page<Record>> {
        let q = opts.to_query();
        self.get_page("/api/budget/accounts/", &q).await
    }

    /// Stream every budget-account rollup matching `opts`.
    pub fn iterate_budget_accounts(&self, opts: ListBudgetAccountsOptions) -> PageStream<Record> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<Record> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_budget_accounts(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/budget/accounts/{id}/` — a single budget-account rollup by its numeric `id` (from a list row's `id` field).
    ///
    /// Sends [`SHAPE_BUDGET_ACCOUNTS_MINIMAL`](crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_budget_account(
        &self,
        id: &str,
        opts: Option<GetBudgetAccountOptions>,
    ) -> Result<Record> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "get_budget_account: id is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL));
        let path = format!("/api/budget/accounts/{}/", urlencoding(id));
        self.get_json::<Record>(&path, &q).await
    }

    /// `GET /api/budget/accounts/{id}/quarters/` — one row per (TAS, quarter) of obligation and outlay flow for a single account-year.
    ///
    /// Coverage starts at FY2021; earlier years return an empty page.
    /// The envelope also carries `federal_account_symbol` and `fiscal_year`, which [`Page`] does not surface.
    pub async fn get_budget_account_quarters(
        &self,
        id: &str,
        opts: Option<BudgetAccountQuartersOptions>,
    ) -> Result<Page<Record>> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "get_budget_account_quarters: id is required".into(),
                response: None,
            });
        }
        let q = opts.unwrap_or_default().to_query();
        let path = format!("/api/budget/accounts/{}/quarters/", urlencoding(id));
        self.get_page(&path, &q).await
    }

    /// Stream every (TAS, quarter) row of one account-year, following the server's `page`.
    pub fn iterate_budget_account_quarters(
        &self,
        id: &str,
        opts: Option<BudgetAccountQuartersOptions>,
    ) -> PageStream<Record> {
        let opts = Arc::new(opts.unwrap_or_default());
        let id = Arc::new(id.to_string());
        let fetch: FetchFn<Record> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            let id = id.clone();
            Box::pin(async move { client.get_budget_account_quarters(&id, Some(next)).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/budget/accounts/{id}/recipients/` — funding-office x recipient contract flows for a single account-year, largest `contract_obligated` first.
    ///
    /// Contract flows only. Each row carries the resolved `funding_office` and `recipient`, plus a capped `contracts` list; a row that hits the cap sets `contracts_truncated`.
    /// The envelope also carries `federal_account_symbol` and `fiscal_year`, which [`Page`] does not surface.
    pub async fn get_budget_account_recipients(
        &self,
        id: &str,
        opts: Option<BudgetAccountRecipientsOptions>,
    ) -> Result<Page<Record>> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "get_budget_account_recipients: id is required".into(),
                response: None,
            });
        }
        let q = opts.unwrap_or_default().to_query();
        let path = format!("/api/budget/accounts/{}/recipients/", urlencoding(id));
        self.get_page(&path, &q).await
    }

    /// Stream every funding-office x recipient row of one account-year, following the server's `page`.
    pub fn iterate_budget_account_recipients(
        &self,
        id: &str,
        opts: Option<BudgetAccountRecipientsOptions>,
    ) -> PageStream<Record> {
        let opts = Arc::new(opts.unwrap_or_default());
        let id = Arc::new(id.to_string());
        let fetch: FetchFn<Record> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            let id = id.clone();
            Box::pin(async move { client.get_budget_account_recipients(&id, Some(next)).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_q(q: &[(String, String)], k: &str) -> Option<String> {
        q.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone())
    }

    #[test]
    fn options_emit_all_filters() {
        let opts = ListBudgetAccountsOptions::builder()
            .federal_account_symbol("097-0100")
            .fiscal_year("2024")
            .fiscal_year_gte("2020")
            .fiscal_year_lte("2025")
            .data_through_period("9")
            .data_through_period_gte("3")
            .data_through_period_lte("11")
            .data_through_period_isnull(false)
            .agency_code("9700")
            .bureau_name("Operation and Maintenance")
            .account_title("readiness")
            .subfunction_code("051")
            .bea_category("discretionary")
            .on_off_budget("on")
            .account_category("credit_financing")
            .account_category_in("budgetary,credit_financing")
            .search("operations")
            .ordering("-enacted_ba")
            .build();
        let q = opts.to_query();
        assert_eq!(
            get_q(&q, "federal_account_symbol").as_deref(),
            Some("097-0100")
        );
        assert_eq!(get_q(&q, "fiscal_year").as_deref(), Some("2024"));
        assert_eq!(get_q(&q, "fiscal_year__gte").as_deref(), Some("2020"));
        assert_eq!(get_q(&q, "fiscal_year__lte").as_deref(), Some("2025"));
        assert_eq!(get_q(&q, "data_through_period").as_deref(), Some("9"));
        assert_eq!(get_q(&q, "data_through_period__gte").as_deref(), Some("3"));
        assert_eq!(get_q(&q, "data_through_period__lte").as_deref(), Some("11"));
        assert_eq!(
            get_q(&q, "data_through_period__isnull").as_deref(),
            Some("false")
        );
        assert_eq!(get_q(&q, "agency_code").as_deref(), Some("9700"));
        assert_eq!(
            get_q(&q, "bureau_name").as_deref(),
            Some("Operation and Maintenance")
        );
        assert_eq!(
            get_q(&q, "account_title__icontains").as_deref(),
            Some("readiness")
        );
        assert_eq!(get_q(&q, "subfunction_code").as_deref(), Some("051"));
        assert_eq!(get_q(&q, "bea_category").as_deref(), Some("discretionary"));
        assert_eq!(get_q(&q, "on_off_budget").as_deref(), Some("on"));
        assert_eq!(
            get_q(&q, "account_category").as_deref(),
            Some("credit_financing")
        );
        assert_eq!(
            get_q(&q, "account_category__in").as_deref(),
            Some("budgetary,credit_financing")
        );
        assert_eq!(get_q(&q, "search").as_deref(), Some("operations"));
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("-enacted_ba"));
    }

    #[test]
    fn pagination_and_shape_emit() {
        let opts = ListBudgetAccountsOptions::builder()
            .page(2u32)
            .limit(50u32)
            .shape(crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL)
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "page").as_deref(), Some("2"));
        assert_eq!(get_q(&q, "limit").as_deref(), Some("50"));
        assert_eq!(
            get_q(&q, "shape").as_deref(),
            Some(crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL)
        );
    }

    #[test]
    fn minimal_shape_carries_category_and_anomalies() {
        let fields: Vec<&str> = crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL.split(',').collect();
        assert!(fields.contains(&"account_category"));
        assert!(fields.contains(&"source_anomalies"));
    }

    #[test]
    fn minimal_shape_puts_data_through_period_after_fiscal_year() {
        let fields: Vec<&str> = crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL.split(',').collect();
        let fy = fields.iter().position(|f| *f == "fiscal_year").unwrap();
        assert_eq!(fields[fy + 1], "data_through_period");
    }

    #[test]
    fn extra_forwards_range_filters() {
        let mut extra = BTreeMap::new();
        extra.insert("enacted_ba__gte".to_string(), "1000000".to_string());
        let opts = ListBudgetAccountsOptions::builder().extra(extra).build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "enacted_ba__gte").as_deref(), Some("1000000"));
    }

    #[test]
    fn quarters_options_emit_tas_and_pagination() {
        let q = BudgetAccountQuartersOptions::builder()
            .page(2u32)
            .limit(50u32)
            .tas("097-2020/2021-0100")
            .build()
            .to_query();
        assert_eq!(get_q(&q, "page").as_deref(), Some("2"));
        assert_eq!(get_q(&q, "limit").as_deref(), Some("50"));
        assert_eq!(get_q(&q, "tas").as_deref(), Some("097-2020/2021-0100"));
        assert_eq!(q.len(), 3);
    }

    #[test]
    fn recipients_options_emit_funding_organization_id() {
        let q = BudgetAccountRecipientsOptions::builder()
            .funding_organization_id("0b7e4c1e-0000-4000-8000-000000000000")
            .build()
            .to_query();
        assert_eq!(
            q,
            vec![
                ("limit".to_string(), "25".to_string()),
                (
                    "funding_organization_id".to_string(),
                    "0b7e4c1e-0000-4000-8000-000000000000".to_string()
                )
            ]
        );
    }

    #[tokio::test]
    async fn get_budget_account_empty_id_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .get_budget_account("", None)
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("id")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn get_budget_account_quarters_empty_id_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .get_budget_account_quarters("", None)
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("id")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn get_budget_account_recipients_empty_id_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .get_budget_account_recipients("", None)
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("id")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn list_budget_accounts_agency_filter_emits() {
        let q = ListBudgetAccountsOptions::builder()
            .agency("EPA")
            .build()
            .to_query();
        assert_eq!(get_q(&q, "agency").as_deref(), Some("EPA"));
    }
}
