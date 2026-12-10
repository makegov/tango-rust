//! `/api/budget/accounts/` — federal-account x fiscal-year budget rollups.
//!
//! One row per `(federal_account_symbol, fiscal_year)` covering the full
//! budget lifecycle (requested → enacted → apportioned → obligated →
//! outlayed), pre-computed ratios + trends, the contract/assistance/unlinked
//! breakdown, and request-vs-actual contract spend.
//! Accounts decode into [`BudgetAccountRecord`](crate::models::BudgetAccountRecord), the quarters sub-route's rows into [`BudgetAccountQuarter`](crate::models::BudgetAccountQuarter), and the recipients sub-route's into [`BudgetAccountRecipient`](crate::models::BudgetAccountRecipient).

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, push_opt, push_opt_bool, push_page, push_shaping, shape_options, Query,
    DEFAULT_LIMIT,
};
use crate::models::{BudgetAccountQuarter, BudgetAccountRecipient, BudgetAccountRecord};
use crate::pagination::{paged, Page, PageStream};
use crate::params::{Comma, Pipe};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use std::collections::BTreeMap;

/// Options for [`Client::list_budget_accounts`] and [`Client::iterate_budget_accounts`].
///
/// The API rejects an unknown filter name with a 400 rather than ignoring it.
/// Each numeric lifecycle and ratio field takes an exact match (`enacted_ba`) and an inclusive range (`enacted_ba_gte` and `enacted_ba_lte`, sent as `enacted_ba__gte` and `enacted_ba__lte`).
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
    pub agency: Option<Pipe>,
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
    pub account_category_in: Option<Comma>,
    /// Several agency codes, comma-separated (sent as `agency_code__in`).
    #[builder(into)]
    pub agency_code_in: Option<Comma>,
    /// Several BEA categories, comma-separated (sent as `bea_category__in`).
    #[builder(into)]
    pub bea_category_in: Option<Comma>,
    /// Case-insensitive substring match on the bureau name (sent as `bureau_name__icontains`).
    #[builder(into)]
    pub bureau_name_icontains: Option<String>,
    /// Several bureau names, comma-separated (sent as `bureau_name__in`).
    #[builder(into)]
    pub bureau_name_in: Option<Comma>,
    /// Several federal account symbols, comma-separated (sent as `federal_account_symbol__in`).
    #[builder(into)]
    pub federal_account_symbol_in: Option<Comma>,
    /// Several fiscal years, comma-separated (sent as `fiscal_year__in`).
    #[builder(into)]
    pub fiscal_year_in: Option<Comma>,
    /// Several subfunction codes, comma-separated (sent as `subfunction_code__in`).
    #[builder(into)]
    pub subfunction_code_in: Option<Comma>,

    // ----- Exact and range filters on the numeric lifecycle and ratio fields -----
    /// `actual_vs_requested_contract` filter (exact).
    #[builder(into)]
    pub actual_vs_requested_contract: Option<String>,
    /// Lower bound for `actual_vs_requested_contract` (inclusive).
    #[builder(into)]
    pub actual_vs_requested_contract_gte: Option<String>,
    /// Upper bound for `actual_vs_requested_contract` (inclusive).
    #[builder(into)]
    pub actual_vs_requested_contract_lte: Option<String>,
    /// `actual_vs_requested_contract_capped` filter (exact).
    #[builder(into)]
    pub actual_vs_requested_contract_capped: Option<String>,
    /// Lower bound for `actual_vs_requested_contract_capped` (inclusive).
    #[builder(into)]
    pub actual_vs_requested_contract_capped_gte: Option<String>,
    /// Upper bound for `actual_vs_requested_contract_capped` (inclusive).
    #[builder(into)]
    pub actual_vs_requested_contract_capped_lte: Option<String>,
    /// `apportioned` filter (exact).
    #[builder(into)]
    pub apportioned: Option<String>,
    /// Lower bound for `apportioned` (inclusive).
    #[builder(into)]
    pub apportioned_gte: Option<String>,
    /// Upper bound for `apportioned` (inclusive).
    #[builder(into)]
    pub apportioned_lte: Option<String>,
    /// `apportioned_to_enacted_pct` filter (exact).
    #[builder(into)]
    pub apportioned_to_enacted_pct: Option<String>,
    /// Lower bound for `apportioned_to_enacted_pct` (inclusive).
    #[builder(into)]
    pub apportioned_to_enacted_pct_gte: Option<String>,
    /// Upper bound for `apportioned_to_enacted_pct` (inclusive).
    #[builder(into)]
    pub apportioned_to_enacted_pct_lte: Option<String>,
    /// `apportioned_to_enacted_pct_capped` filter (exact).
    #[builder(into)]
    pub apportioned_to_enacted_pct_capped: Option<String>,
    /// Lower bound for `apportioned_to_enacted_pct_capped` (inclusive).
    #[builder(into)]
    pub apportioned_to_enacted_pct_capped_gte: Option<String>,
    /// Upper bound for `apportioned_to_enacted_pct_capped` (inclusive).
    #[builder(into)]
    pub apportioned_to_enacted_pct_capped_lte: Option<String>,
    /// `assistance_obligated` filter (exact).
    #[builder(into)]
    pub assistance_obligated: Option<String>,
    /// Lower bound for `assistance_obligated` (inclusive).
    #[builder(into)]
    pub assistance_obligated_gte: Option<String>,
    /// Upper bound for `assistance_obligated` (inclusive).
    #[builder(into)]
    pub assistance_obligated_lte: Option<String>,
    /// `assistance_outlayed` filter (exact).
    #[builder(into)]
    pub assistance_outlayed: Option<String>,
    /// Lower bound for `assistance_outlayed` (inclusive).
    #[builder(into)]
    pub assistance_outlayed_gte: Option<String>,
    /// Upper bound for `assistance_outlayed` (inclusive).
    #[builder(into)]
    pub assistance_outlayed_lte: Option<String>,
    /// `ba_growth_next_year_pct` filter (exact).
    #[builder(into)]
    pub ba_growth_next_year_pct: Option<String>,
    /// Lower bound for `ba_growth_next_year_pct` (inclusive).
    #[builder(into)]
    pub ba_growth_next_year_pct_gte: Option<String>,
    /// Upper bound for `ba_growth_next_year_pct` (inclusive).
    #[builder(into)]
    pub ba_growth_next_year_pct_lte: Option<String>,
    /// `contract_obligated` filter (exact).
    #[builder(into)]
    pub contract_obligated: Option<String>,
    /// Lower bound for `contract_obligated` (inclusive).
    #[builder(into)]
    pub contract_obligated_gte: Option<String>,
    /// Upper bound for `contract_obligated` (inclusive).
    #[builder(into)]
    pub contract_obligated_lte: Option<String>,
    /// `contract_outlayed` filter (exact).
    #[builder(into)]
    pub contract_outlayed: Option<String>,
    /// Lower bound for `contract_outlayed` (inclusive).
    #[builder(into)]
    pub contract_outlayed_gte: Option<String>,
    /// Upper bound for `contract_outlayed` (inclusive).
    #[builder(into)]
    pub contract_outlayed_lte: Option<String>,
    /// `contract_share_of_obligated_capped` filter (exact).
    #[builder(into)]
    pub contract_share_of_obligated_capped: Option<String>,
    /// Lower bound for `contract_share_of_obligated_capped` (inclusive).
    #[builder(into)]
    pub contract_share_of_obligated_capped_gte: Option<String>,
    /// Upper bound for `contract_share_of_obligated_capped` (inclusive).
    #[builder(into)]
    pub contract_share_of_obligated_capped_lte: Option<String>,
    /// `enacted_ba` filter (exact).
    #[builder(into)]
    pub enacted_ba: Option<String>,
    /// Lower bound for `enacted_ba` (inclusive).
    #[builder(into)]
    pub enacted_ba_gte: Option<String>,
    /// Upper bound for `enacted_ba` (inclusive).
    #[builder(into)]
    pub enacted_ba_lte: Option<String>,
    /// `enacted_ba_5yr_cagr` filter (exact).
    #[builder(into)]
    pub enacted_ba_5yr_cagr: Option<String>,
    /// Lower bound for `enacted_ba_5yr_cagr` (inclusive).
    #[builder(into)]
    pub enacted_ba_5yr_cagr_gte: Option<String>,
    /// Upper bound for `enacted_ba_5yr_cagr` (inclusive).
    #[builder(into)]
    pub enacted_ba_5yr_cagr_lte: Option<String>,
    /// `enacted_ba_yoy_pct` filter (exact).
    #[builder(into)]
    pub enacted_ba_yoy_pct: Option<String>,
    /// Lower bound for `enacted_ba_yoy_pct` (inclusive).
    #[builder(into)]
    pub enacted_ba_yoy_pct_gte: Option<String>,
    /// Upper bound for `enacted_ba_yoy_pct` (inclusive).
    #[builder(into)]
    pub enacted_ba_yoy_pct_lte: Option<String>,
    /// `obligated_to_apportioned_pct` filter (exact).
    #[builder(into)]
    pub obligated_to_apportioned_pct: Option<String>,
    /// Lower bound for `obligated_to_apportioned_pct` (inclusive).
    #[builder(into)]
    pub obligated_to_apportioned_pct_gte: Option<String>,
    /// Upper bound for `obligated_to_apportioned_pct` (inclusive).
    #[builder(into)]
    pub obligated_to_apportioned_pct_lte: Option<String>,
    /// `obligated_to_apportioned_pct_capped` filter (exact).
    #[builder(into)]
    pub obligated_to_apportioned_pct_capped: Option<String>,
    /// Lower bound for `obligated_to_apportioned_pct_capped` (inclusive).
    #[builder(into)]
    pub obligated_to_apportioned_pct_capped_gte: Option<String>,
    /// Upper bound for `obligated_to_apportioned_pct_capped` (inclusive).
    #[builder(into)]
    pub obligated_to_apportioned_pct_capped_lte: Option<String>,
    /// `obligated_to_enacted_pct` filter (exact).
    #[builder(into)]
    pub obligated_to_enacted_pct: Option<String>,
    /// Lower bound for `obligated_to_enacted_pct` (inclusive).
    #[builder(into)]
    pub obligated_to_enacted_pct_gte: Option<String>,
    /// Upper bound for `obligated_to_enacted_pct` (inclusive).
    #[builder(into)]
    pub obligated_to_enacted_pct_lte: Option<String>,
    /// `obligated_to_enacted_pct_capped` filter (exact).
    #[builder(into)]
    pub obligated_to_enacted_pct_capped: Option<String>,
    /// Lower bound for `obligated_to_enacted_pct_capped` (inclusive).
    #[builder(into)]
    pub obligated_to_enacted_pct_capped_gte: Option<String>,
    /// Upper bound for `obligated_to_enacted_pct_capped` (inclusive).
    #[builder(into)]
    pub obligated_to_enacted_pct_capped_lte: Option<String>,
    /// `obligated_total` filter (exact).
    #[builder(into)]
    pub obligated_total: Option<String>,
    /// Lower bound for `obligated_total` (inclusive).
    #[builder(into)]
    pub obligated_total_gte: Option<String>,
    /// Upper bound for `obligated_total` (inclusive).
    #[builder(into)]
    pub obligated_total_lte: Option<String>,
    /// `obligated_yoy_pct` filter (exact).
    #[builder(into)]
    pub obligated_yoy_pct: Option<String>,
    /// Lower bound for `obligated_yoy_pct` (inclusive).
    #[builder(into)]
    pub obligated_yoy_pct_gte: Option<String>,
    /// Upper bound for `obligated_yoy_pct` (inclusive).
    #[builder(into)]
    pub obligated_yoy_pct_lte: Option<String>,
    /// `outlayed_to_obligated_pct` filter (exact).
    #[builder(into)]
    pub outlayed_to_obligated_pct: Option<String>,
    /// Lower bound for `outlayed_to_obligated_pct` (inclusive).
    #[builder(into)]
    pub outlayed_to_obligated_pct_gte: Option<String>,
    /// Upper bound for `outlayed_to_obligated_pct` (inclusive).
    #[builder(into)]
    pub outlayed_to_obligated_pct_lte: Option<String>,
    /// `outlayed_to_obligated_pct_capped` filter (exact).
    #[builder(into)]
    pub outlayed_to_obligated_pct_capped: Option<String>,
    /// Lower bound for `outlayed_to_obligated_pct_capped` (inclusive).
    #[builder(into)]
    pub outlayed_to_obligated_pct_capped_gte: Option<String>,
    /// Upper bound for `outlayed_to_obligated_pct_capped` (inclusive).
    #[builder(into)]
    pub outlayed_to_obligated_pct_capped_lte: Option<String>,
    /// `outlayed_total` filter (exact).
    #[builder(into)]
    pub outlayed_total: Option<String>,
    /// Lower bound for `outlayed_total` (inclusive).
    #[builder(into)]
    pub outlayed_total_gte: Option<String>,
    /// Upper bound for `outlayed_total` (inclusive).
    #[builder(into)]
    pub outlayed_total_lte: Option<String>,
    /// `requested_ba` filter (exact).
    #[builder(into)]
    pub requested_ba: Option<String>,
    /// Lower bound for `requested_ba` (inclusive).
    #[builder(into)]
    pub requested_ba_gte: Option<String>,
    /// Upper bound for `requested_ba` (inclusive).
    #[builder(into)]
    pub requested_ba_lte: Option<String>,
    /// `unobligated_balance` filter (exact).
    #[builder(into)]
    pub unobligated_balance: Option<String>,
    /// Lower bound for `unobligated_balance` (inclusive).
    #[builder(into)]
    pub unobligated_balance_gte: Option<String>,
    /// Upper bound for `unobligated_balance` (inclusive).
    #[builder(into)]
    pub unobligated_balance_lte: Option<String>,
    /// `unobligated_pct` filter (exact).
    #[builder(into)]
    pub unobligated_pct: Option<String>,
    /// Lower bound for `unobligated_pct` (inclusive).
    #[builder(into)]
    pub unobligated_pct_gte: Option<String>,
    /// Upper bound for `unobligated_pct` (inclusive).
    #[builder(into)]
    pub unobligated_pct_lte: Option<String>,

    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Server-side sort spec (prefix `-` for descending).
    /// The default is latest fiscal year first, then largest `enacted_ba`, with null `enacted_ba` last and `id` breaking ties.
    #[builder(into)]
    pub ordering: Option<Comma>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

impl ListBudgetAccountsOptions {
    fn to_query(&self) -> Result<Query> {
        let mut q = Query::default();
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
        for (name, exact, gte, lte) in [
            (
                "actual_vs_requested_contract",
                &self.actual_vs_requested_contract,
                &self.actual_vs_requested_contract_gte,
                &self.actual_vs_requested_contract_lte,
            ),
            (
                "actual_vs_requested_contract_capped",
                &self.actual_vs_requested_contract_capped,
                &self.actual_vs_requested_contract_capped_gte,
                &self.actual_vs_requested_contract_capped_lte,
            ),
            (
                "apportioned",
                &self.apportioned,
                &self.apportioned_gte,
                &self.apportioned_lte,
            ),
            (
                "apportioned_to_enacted_pct",
                &self.apportioned_to_enacted_pct,
                &self.apportioned_to_enacted_pct_gte,
                &self.apportioned_to_enacted_pct_lte,
            ),
            (
                "apportioned_to_enacted_pct_capped",
                &self.apportioned_to_enacted_pct_capped,
                &self.apportioned_to_enacted_pct_capped_gte,
                &self.apportioned_to_enacted_pct_capped_lte,
            ),
            (
                "assistance_obligated",
                &self.assistance_obligated,
                &self.assistance_obligated_gte,
                &self.assistance_obligated_lte,
            ),
            (
                "assistance_outlayed",
                &self.assistance_outlayed,
                &self.assistance_outlayed_gte,
                &self.assistance_outlayed_lte,
            ),
            (
                "ba_growth_next_year_pct",
                &self.ba_growth_next_year_pct,
                &self.ba_growth_next_year_pct_gte,
                &self.ba_growth_next_year_pct_lte,
            ),
            (
                "contract_obligated",
                &self.contract_obligated,
                &self.contract_obligated_gte,
                &self.contract_obligated_lte,
            ),
            (
                "contract_outlayed",
                &self.contract_outlayed,
                &self.contract_outlayed_gte,
                &self.contract_outlayed_lte,
            ),
            (
                "contract_share_of_obligated_capped",
                &self.contract_share_of_obligated_capped,
                &self.contract_share_of_obligated_capped_gte,
                &self.contract_share_of_obligated_capped_lte,
            ),
            (
                "enacted_ba",
                &self.enacted_ba,
                &self.enacted_ba_gte,
                &self.enacted_ba_lte,
            ),
            (
                "enacted_ba_5yr_cagr",
                &self.enacted_ba_5yr_cagr,
                &self.enacted_ba_5yr_cagr_gte,
                &self.enacted_ba_5yr_cagr_lte,
            ),
            (
                "enacted_ba_yoy_pct",
                &self.enacted_ba_yoy_pct,
                &self.enacted_ba_yoy_pct_gte,
                &self.enacted_ba_yoy_pct_lte,
            ),
            (
                "obligated_to_apportioned_pct",
                &self.obligated_to_apportioned_pct,
                &self.obligated_to_apportioned_pct_gte,
                &self.obligated_to_apportioned_pct_lte,
            ),
            (
                "obligated_to_apportioned_pct_capped",
                &self.obligated_to_apportioned_pct_capped,
                &self.obligated_to_apportioned_pct_capped_gte,
                &self.obligated_to_apportioned_pct_capped_lte,
            ),
            (
                "obligated_to_enacted_pct",
                &self.obligated_to_enacted_pct,
                &self.obligated_to_enacted_pct_gte,
                &self.obligated_to_enacted_pct_lte,
            ),
            (
                "obligated_to_enacted_pct_capped",
                &self.obligated_to_enacted_pct_capped,
                &self.obligated_to_enacted_pct_capped_gte,
                &self.obligated_to_enacted_pct_capped_lte,
            ),
            (
                "obligated_total",
                &self.obligated_total,
                &self.obligated_total_gte,
                &self.obligated_total_lte,
            ),
            (
                "obligated_yoy_pct",
                &self.obligated_yoy_pct,
                &self.obligated_yoy_pct_gte,
                &self.obligated_yoy_pct_lte,
            ),
            (
                "outlayed_to_obligated_pct",
                &self.outlayed_to_obligated_pct,
                &self.outlayed_to_obligated_pct_gte,
                &self.outlayed_to_obligated_pct_lte,
            ),
            (
                "outlayed_to_obligated_pct_capped",
                &self.outlayed_to_obligated_pct_capped,
                &self.outlayed_to_obligated_pct_capped_gte,
                &self.outlayed_to_obligated_pct_capped_lte,
            ),
            (
                "outlayed_total",
                &self.outlayed_total,
                &self.outlayed_total_gte,
                &self.outlayed_total_lte,
            ),
            (
                "requested_ba",
                &self.requested_ba,
                &self.requested_ba_gte,
                &self.requested_ba_lte,
            ),
            (
                "unobligated_balance",
                &self.unobligated_balance,
                &self.unobligated_balance_gte,
                &self.unobligated_balance_lte,
            ),
            (
                "unobligated_pct",
                &self.unobligated_pct,
                &self.unobligated_pct_gte,
                &self.unobligated_pct_lte,
            ),
        ] {
            push_opt(&mut q, name, exact.as_deref());
            push_opt(&mut q, &format!("{name}__gte"), gte.as_deref());
            push_opt(&mut q, &format!("{name}__lte"), lte.as_deref());
        }
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra)?;
        Ok(q)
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
    fn to_query(&self) -> Query {
        let mut q = Query::default();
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
    fn to_query(&self) -> Query {
        let mut q = Query::default();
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

paged!(page: ListBudgetAccountsOptions, BudgetAccountQuartersOptions, BudgetAccountRecipientsOptions);

impl Client {
    /// `GET /api/budget/accounts/` — one page of budget-account rollups.
    pub async fn list_budget_accounts(
        &self,
        opts: ListBudgetAccountsOptions,
    ) -> Result<Page<BudgetAccountRecord>> {
        let q = opts.to_query()?;
        self.get_page("/api/budget/accounts/", &q).await
    }

    /// Stream every budget-account rollup matching `opts`.
    pub fn iterate_budget_accounts(
        &self,
        opts: ListBudgetAccountsOptions,
    ) -> PageStream<BudgetAccountRecord> {
        PageStream::over(self, opts, move |client, next| async move {
            client.list_budget_accounts(next).await
        })
    }

    /// `GET /api/budget/accounts/{id}/` — a single budget-account rollup by its numeric `id` (from a list row's `id` field).
    ///
    /// Sends [`SHAPE_BUDGET_ACCOUNTS_MINIMAL`](crate::SHAPE_BUDGET_ACCOUNTS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_budget_account(
        &self,
        id: &str,
        opts: Option<GetBudgetAccountOptions>,
    ) -> Result<BudgetAccountRecord> {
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
        self.get_json::<BudgetAccountRecord>(&path, &q).await
    }

    /// `GET /api/budget/accounts/{id}/quarters/` — one row per (TAS, quarter) of obligation and outlay flow for a single account-year.
    ///
    /// Coverage starts at FY2021; earlier years return an empty page.
    /// The page's [`federal_account_symbol`](Page::federal_account_symbol) and [`fiscal_year`](Page::fiscal_year) name the account-year.
    pub async fn get_budget_account_quarters(
        &self,
        id: &str,
        opts: Option<BudgetAccountQuartersOptions>,
    ) -> Result<Page<BudgetAccountQuarter>> {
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
    ) -> PageStream<BudgetAccountQuarter> {
        let id = id.to_string();
        PageStream::over(self, opts.unwrap_or_default(), move |client, next| {
            let id = id.clone();
            async move { client.get_budget_account_quarters(&id, Some(next)).await }
        })
    }

    /// `GET /api/budget/accounts/{id}/recipients/` — funding-office x recipient contract flows for a single account-year, largest `contract_obligated` first.
    ///
    /// Contract flows only. Each row carries the resolved `funding_office` and `recipient`, plus a capped `contracts` list; a row that hits the cap sets `contracts_truncated`.
    /// The page's [`federal_account_symbol`](Page::federal_account_symbol) and [`fiscal_year`](Page::fiscal_year) name the account-year.
    pub async fn get_budget_account_recipients(
        &self,
        id: &str,
        opts: Option<BudgetAccountRecipientsOptions>,
    ) -> Result<Page<BudgetAccountRecipient>> {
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
    ) -> PageStream<BudgetAccountRecipient> {
        let id = id.to_string();
        PageStream::over(self, opts.unwrap_or_default(), move |client, next| {
            let id = id.clone();
            async move { client.get_budget_account_recipients(&id, Some(next)).await }
        })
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
        let q = opts.to_query().expect("query");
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
        let q = opts.to_query().expect("query");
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
        let q = opts.to_query().expect("query");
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
            .to_query()
            .expect("query");
        assert_eq!(get_q(&q, "agency").as_deref(), Some("EPA"));
    }
}
