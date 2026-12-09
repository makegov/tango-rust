//! `/api/opportunities/`, `/api/notices/`, `/api/forecasts/`, `/api/grants/`,
//! and the opportunity-attachment semantic-search endpoint.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, deprecated_ignored_setters, push_opt, push_opt_bool, push_page, push_shaping,
    shape_options, Paging, DEFAULT_LIMIT,
};
use crate::models::{ForecastRecord, GrantRecord, NoticeRecord, OpportunityRecord};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use std::collections::BTreeMap;
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Opportunities
// ---------------------------------------------------------------------------

/// Options for [`Client::list_opportunities`] and
/// [`Client::iterate_opportunities`]. Mirrors `ListOpportunitiesOptions`
/// in the Go SDK.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListOpportunitiesOptions {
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
    /// Comma-separated field selector.
    /// Unset sends [`SHAPE_OPPORTUNITIES_MINIMAL`](crate::SHAPE_OPPORTUNITIES_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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
    /// Ask for an exact `count` instead of the estimate the API reports past 1,000 matches; it costs the server a full count.
    #[builder(default)]
    pub exact: bool,

    // ----- Filters -----
    /// Tri-state: `Some(true)`/`Some(false)` to filter; `None` to omit.
    #[builder(into)]
    pub active: Option<bool>,
    /// Whether the opportunity has an award, either posted on it or linked to it from a separate award notice (Tango API 5.5.0). Searches every opportunity rather than only active ones, so pair it with [`active`](Self::active) to narrow to open opportunities. `Some(false)` reaches the server as a filter value.
    pub awarded: Option<bool>,
    /// The awardee's UEI, case-insensitive; OR several with `|` (Tango API 5.5.0). Searches every opportunity rather than only active ones.
    #[builder(into)]
    pub awardee_uei: Option<String>,
    /// Which listing to search; the API defaults to `"sam"` and returns a 400 for a value it doesn't accept.
    #[builder(into)]
    pub domain: Option<String>,
    /// Awarding agency CGAC code.
    #[builder(into)]
    pub agency: Option<String>,
    /// Lower bound for first-notice date (inclusive, ISO `YYYY-MM-DD`).
    #[builder(into)]
    pub first_notice_date_after: Option<String>,
    /// Upper bound for first-notice date (inclusive).
    #[builder(into)]
    pub first_notice_date_before: Option<String>,
    /// Lower bound for last-notice date (inclusive).
    #[builder(into)]
    pub last_notice_date_after: Option<String>,
    /// Upper bound for last-notice date (inclusive).
    #[builder(into)]
    pub last_notice_date_before: Option<String>,
    /// NAICS code filter.
    #[builder(into)]
    pub naics: Option<String>,
    /// Notice-type filter (e.g. `"PRESOL"`).
    #[builder(into)]
    pub notice_type: Option<String>,
    /// Server-side sort spec (prefix with `-` for descending).
    #[builder(into)]
    pub ordering: Option<String>,
    /// Place of performance filter (state code, etc.).
    #[builder(into)]
    pub place_of_performance: Option<String>,
    /// PSC code filter.
    #[builder(into)]
    pub psc: Option<String>,
    /// Lower bound for response deadline.
    #[builder(into)]
    pub response_deadline_after: Option<String>,
    /// Upper bound for response deadline.
    #[builder(into)]
    pub response_deadline_before: Option<String>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Set-aside filter.
    #[builder(into)]
    pub set_aside: Option<String>,
    /// Solicitation number filter.
    #[builder(into)]
    pub solicitation_number: Option<String>,

    /// Opportunity ID filter.
    #[builder(into)]
    pub opportunity_id: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListOpportunitiesOptionsBuilder, list_opportunities_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListOpportunitiesOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_OPPORTUNITIES_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        if self.exact {
            q.push(("exact".into(), "true".into()));
        }
        push_opt_bool(&mut q, "active", self.active);
        push_opt_bool(&mut q, "awarded", self.awarded);
        push_opt(&mut q, "awardee_uei", self.awardee_uei.as_deref());
        push_opt(&mut q, "domain", self.domain.as_deref());
        push_opt(&mut q, "agency", self.agency.as_deref());
        push_opt(
            &mut q,
            "first_notice_date_after",
            self.first_notice_date_after.as_deref(),
        );
        push_opt(
            &mut q,
            "first_notice_date_before",
            self.first_notice_date_before.as_deref(),
        );
        push_opt(
            &mut q,
            "last_notice_date_after",
            self.last_notice_date_after.as_deref(),
        );
        push_opt(
            &mut q,
            "last_notice_date_before",
            self.last_notice_date_before.as_deref(),
        );
        push_opt(&mut q, "naics", self.naics.as_deref());
        push_opt(&mut q, "notice_type", self.notice_type.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        push_opt(
            &mut q,
            "place_of_performance",
            self.place_of_performance.as_deref(),
        );
        push_opt(&mut q, "psc", self.psc.as_deref());
        push_opt(
            &mut q,
            "response_deadline_after",
            self.response_deadline_after.as_deref(),
        );
        push_opt(
            &mut q,
            "response_deadline_before",
            self.response_deadline_before.as_deref(),
        );
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "opportunity_id", self.opportunity_id.as_deref());
        push_opt(&mut q, "set_aside", self.set_aside.as_deref());
        push_opt(
            &mut q,
            "solicitation_number",
            self.solicitation_number.as_deref(),
        );
        apply_extra(&mut q, &self.extra);
        q
    }
}

// ---------------------------------------------------------------------------
// Notices
// ---------------------------------------------------------------------------

/// Options for [`Client::list_notices`] and [`Client::iterate_notices`].
/// Mirrors `ListNoticesOptions` in the Go SDK. The server rejects every
/// `?ordering=` value on this endpoint, so the field is intentionally
/// omitted.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListNoticesOptions {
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
    /// Unset sends [`SHAPE_NOTICES_MINIMAL`](crate::SHAPE_NOTICES_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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
    /// Ask for an exact `count` instead of the estimate the API reports past 1,000 matches; it costs the server a full count.
    #[builder(default)]
    pub exact: bool,

    /// Tri-state active/inactive filter.
    #[builder(into)]
    pub active: Option<bool>,
    /// Awarding agency CGAC code.
    #[builder(into)]
    pub agency: Option<String>,
    /// NAICS code filter.
    #[builder(into)]
    pub naics: Option<String>,
    /// Notice-type filter.
    #[builder(into)]
    pub notice_type: Option<String>,
    /// Lower bound for posted date (inclusive).
    #[builder(into)]
    pub posted_date_after: Option<String>,
    /// Upper bound for posted date (inclusive).
    #[builder(into)]
    pub posted_date_before: Option<String>,
    /// PSC code filter.
    #[builder(into)]
    pub psc: Option<String>,
    /// Lower bound for response deadline.
    #[builder(into)]
    pub response_deadline_after: Option<String>,
    /// Upper bound for response deadline.
    #[builder(into)]
    pub response_deadline_before: Option<String>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Set-aside filter.
    #[builder(into)]
    pub set_aside: Option<String>,
    /// Solicitation number filter.
    #[builder(into)]
    pub solicitation_number: Option<String>,

    /// Not sent: `/api/notices/` has no `notice_id` filter, and the API returns 400 for a query param it doesn't read. Fetch one notice with [`Client::get_notice`].
    #[deprecated(
        note = "ignored and never sent; use `Client::get_notice`. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = notice_id_internal))]
    pub notice_id: Option<String>,

    /// Not sent: `/api/notices/` has no `department` filter, and the API returns 400 for a query param it doesn't read. Use [`agency`](Self::agency), which resolves a department's name, code, or abbreviation.
    #[deprecated(
        note = "ignored and never sent; use `agency`. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = department_internal))]
    pub department: Option<String>,

    /// Not sent: `/api/notices/` has no `office` filter, and the API returns 400 for a query param it doesn't read. Use [`agency`](Self::agency) with the office's organization UUID.
    #[deprecated(
        note = "ignored and never sent; use `agency` with the office's organization UUID. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = office_internal))]
    pub office: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListNoticesOptionsBuilder, list_notices_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

deprecated_ignored_setters!(ListNoticesOptionsBuilder, list_notices_options_builder::SetNoticeId, NoticeId, notice_id / maybe_notice_id => notice_id_internal / maybe_notice_id_internal, "ignored and never sent: /api/notices/ has no notice_id filter; use `Client::get_notice`. Removed in the next major version.");
deprecated_ignored_setters!(ListNoticesOptionsBuilder, list_notices_options_builder::SetDepartment, Department, department / maybe_department => department_internal / maybe_department_internal, "ignored and never sent: /api/notices/ has no department filter; use `agency`. Removed in the next major version.");
deprecated_ignored_setters!(ListNoticesOptionsBuilder, list_notices_options_builder::SetOffice, Office, office / maybe_office => office_internal / maybe_office_internal, "ignored and never sent: /api/notices/ has no office filter; use `agency` with the office's organization UUID. Removed in the next major version.");

impl ListNoticesOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_NOTICES_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        if self.exact {
            q.push(("exact".into(), "true".into()));
        }
        push_opt_bool(&mut q, "active", self.active);
        push_opt(&mut q, "agency", self.agency.as_deref());
        push_opt(&mut q, "naics", self.naics.as_deref());
        push_opt(&mut q, "notice_type", self.notice_type.as_deref());
        push_opt(
            &mut q,
            "posted_date_after",
            self.posted_date_after.as_deref(),
        );
        push_opt(
            &mut q,
            "posted_date_before",
            self.posted_date_before.as_deref(),
        );
        push_opt(&mut q, "psc", self.psc.as_deref());
        push_opt(
            &mut q,
            "response_deadline_after",
            self.response_deadline_after.as_deref(),
        );
        push_opt(
            &mut q,
            "response_deadline_before",
            self.response_deadline_before.as_deref(),
        );
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "set_aside", self.set_aside.as_deref());
        push_opt(
            &mut q,
            "solicitation_number",
            self.solicitation_number.as_deref(),
        );
        apply_extra(&mut q, &self.extra);
        q
    }
}

// ---------------------------------------------------------------------------
// Forecasts
// ---------------------------------------------------------------------------

/// Options for [`Client::list_forecasts`] and [`Client::iterate_forecasts`].
/// Mirrors `ListForecastsOptions` in the Go SDK.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListForecastsOptions {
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
    /// Unset sends [`SHAPE_FORECASTS_MINIMAL`](crate::SHAPE_FORECASTS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    /// Awarding agency CGAC code.
    #[builder(into)]
    pub agency: Option<String>,
    /// Lower bound for award date.
    #[builder(into)]
    pub award_date_after: Option<String>,
    /// Upper bound for award date.
    #[builder(into)]
    pub award_date_before: Option<String>,
    /// `fiscal_year` filter.
    #[builder(into)]
    pub fiscal_year: Option<String>,
    /// Lower bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_gte: Option<String>,
    /// Upper bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_lte: Option<String>,
    /// Lower bound for last-modified timestamp.
    #[builder(into)]
    pub modified_after: Option<String>,
    /// Upper bound for last-modified timestamp.
    #[builder(into)]
    pub modified_before: Option<String>,
    /// NAICS code filter (exact).
    #[builder(into)]
    pub naics_code: Option<String>,
    /// NAICS prefix filter.
    #[builder(into)]
    pub naics_starts_with: Option<String>,
    /// Server-side sort spec.
    #[builder(into)]
    pub ordering: Option<String>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Source-system filter (e.g. `"SAM"`).
    #[builder(into)]
    pub source_system: Option<String>,
    /// Status filter (e.g. `"active"`).
    #[builder(into)]
    pub status: Option<String>,

    /// Forecast ID filter.
    #[builder(into)]
    pub id: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListForecastsOptionsBuilder, list_forecasts_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListForecastsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_FORECASTS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "agency", self.agency.as_deref());
        push_opt(&mut q, "award_date_after", self.award_date_after.as_deref());
        push_opt(
            &mut q,
            "award_date_before",
            self.award_date_before.as_deref(),
        );
        push_opt(&mut q, "fiscal_year", self.fiscal_year.as_deref());
        push_opt(&mut q, "fiscal_year_gte", self.fiscal_year_gte.as_deref());
        push_opt(&mut q, "fiscal_year_lte", self.fiscal_year_lte.as_deref());
        push_opt(&mut q, "modified_after", self.modified_after.as_deref());
        push_opt(&mut q, "modified_before", self.modified_before.as_deref());
        push_opt(&mut q, "naics_code", self.naics_code.as_deref());
        push_opt(
            &mut q,
            "naics_starts_with",
            self.naics_starts_with.as_deref(),
        );
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "id", self.id.as_deref());
        push_opt(&mut q, "source_system", self.source_system.as_deref());
        push_opt(&mut q, "status", self.status.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

// ---------------------------------------------------------------------------
// Grants
// ---------------------------------------------------------------------------

/// Options for [`Client::list_grants`] and [`Client::iterate_grants`].
/// Mirrors `ListGrantsOptions` in the Go SDK.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListGrantsOptions {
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
    /// Unset sends [`SHAPE_GRANTS_MINIMAL`](crate::SHAPE_GRANTS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    /// Awarding agency filter.
    #[builder(into)]
    pub agency: Option<String>,
    /// Applicant-types filter (CSV of grants.gov codes).
    #[builder(into)]
    pub applicant_types: Option<String>,
    /// CFDA number filter.
    #[builder(into)]
    pub cfda_number: Option<String>,
    /// Grant identifier filter (exact match on `grant_id`).
    #[builder(into)]
    pub grant_id: Option<String>,
    /// Funding-categories filter (CSV).
    #[builder(into)]
    pub funding_categories: Option<String>,
    /// Funding-instruments filter (CSV).
    #[builder(into)]
    pub funding_instruments: Option<String>,
    /// Opportunity number filter.
    #[builder(into)]
    pub opportunity_number: Option<String>,
    /// Server-side sort spec.
    #[builder(into)]
    pub ordering: Option<String>,
    /// Lower bound for posted date.
    #[builder(into)]
    pub posted_date_after: Option<String>,
    /// Upper bound for posted date.
    #[builder(into)]
    pub posted_date_before: Option<String>,
    /// Lower bound for response date.
    #[builder(into)]
    pub response_date_after: Option<String>,
    /// Upper bound for response date.
    #[builder(into)]
    pub response_date_before: Option<String>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Status filter (e.g. `"posted"`).
    #[builder(into)]
    pub status: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListGrantsOptionsBuilder, list_grants_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListGrantsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_GRANTS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "agency", self.agency.as_deref());
        push_opt(&mut q, "applicant_types", self.applicant_types.as_deref());
        push_opt(&mut q, "cfda_number", self.cfda_number.as_deref());
        push_opt(&mut q, "grant_id", self.grant_id.as_deref());
        push_opt(
            &mut q,
            "funding_categories",
            self.funding_categories.as_deref(),
        );
        push_opt(
            &mut q,
            "funding_instruments",
            self.funding_instruments.as_deref(),
        );
        push_opt(
            &mut q,
            "opportunity_number",
            self.opportunity_number.as_deref(),
        );
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        push_opt(
            &mut q,
            "posted_date_after",
            self.posted_date_after.as_deref(),
        );
        push_opt(
            &mut q,
            "posted_date_before",
            self.posted_date_before.as_deref(),
        );
        push_opt(
            &mut q,
            "response_date_after",
            self.response_date_after.as_deref(),
        );
        push_opt(
            &mut q,
            "response_date_before",
            self.response_date_before.as_deref(),
        );
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "status", self.status.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

// ---------------------------------------------------------------------------
// Client methods
// ---------------------------------------------------------------------------

shape_options!(
    /// Options for [`Client::get_opportunity`]: shaping only, since a detail route takes no paging params.
    GetOpportunityOptions
);

shape_options!(
    /// Options for [`Client::get_notice`]: shaping only, since a detail route takes no paging params.
    GetNoticeOptions
);

shape_options!(
    /// Options for [`Client::get_forecast`]: shaping only, since a detail route takes no paging params.
    GetForecastOptions
);

shape_options!(
    /// Options for [`Client::get_grant`]: shaping only, since a detail route takes no paging params.
    GetGrantOptions
);

impl Client {
    /// `GET /api/opportunities/` — one page of opportunity records.
    ///
    /// The shape leaves documented on [`get_opportunity`](Self::get_opportunity) (award fields, attachment counts, `attachments(extraction_status)`) are accepted on the list too.
    ///
    /// **eBuy rows.** The request's `domain` picks the listing: `sam` (the default), `ebuy`, or `sam,ebuy`.
    /// `domain=ebuy` needs eBuy access (a linked GSA Schedule contract): without it the API returns 403, and where eBuy isn't enabled it returns 400.
    /// Rows of the default SAM listing carry no `domain` key and follow `shape` as usual.
    /// The eBuy listing ignores `shape`: its rows carry `domain: "ebuy"` and a fixed set of fields, which [`EbuyOpportunity::from_opportunity`](crate::models::EbuyOpportunity::from_opportunity) decodes.
    /// In the combined `sam,ebuy` listing the SAM rows come first, also unshaped: each carries `domain: "sam"` and the API's plain opportunity fields, with `notice_id` in place of `opportunity_id` on a notice that has no parent opportunity.
    /// Every row decodes as an [`OpportunityRecord`], with the keys it does not model (`domain`, the eBuy fields) in its `extra`, and [`Page::upstream_warnings`] lists the parts of a combined listing the API couldn't include in the page, such as `ebuy: unavailable`.
    pub async fn list_opportunities(
        &self,
        opts: ListOpportunitiesOptions,
    ) -> Result<Page<OpportunityRecord>> {
        let q = opts.to_query();
        self.get_page("/api/opportunities/", &q).await
    }

    /// Stream every opportunity matching `opts`.
    ///
    /// Rows come back as [`list_opportunities`](Self::list_opportunities) returns them, so an eBuy row decodes with [`EbuyOpportunity::from_opportunity`](crate::models::EbuyOpportunity::from_opportunity).
    pub fn iterate_opportunities(
        &self,
        opts: ListOpportunitiesOptions,
    ) -> PageStream<OpportunityRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<OpportunityRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_opportunities(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/notices/` — one page of notice records.
    ///
    /// The shape leaves documented on [`get_notice`](Self::get_notice) are accepted on the list too.
    pub async fn list_notices(&self, opts: ListNoticesOptions) -> Result<Page<NoticeRecord>> {
        let q = opts.to_query();
        self.get_page("/api/notices/", &q).await
    }

    /// Stream every notice matching `opts`.
    pub fn iterate_notices(&self, opts: ListNoticesOptions) -> PageStream<NoticeRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<NoticeRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_notices(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/forecasts/` — one page of forecast records.
    pub async fn list_forecasts(&self, opts: ListForecastsOptions) -> Result<Page<ForecastRecord>> {
        let q = opts.to_query();
        self.get_page("/api/forecasts/", &q).await
    }

    /// Stream every forecast matching `opts`.
    pub fn iterate_forecasts(&self, opts: ListForecastsOptions) -> PageStream<ForecastRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<ForecastRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_forecasts(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/grants/` — one page of grant records.
    pub async fn list_grants(&self, opts: ListGrantsOptions) -> Result<Page<GrantRecord>> {
        let q = opts.to_query();
        self.get_page("/api/grants/", &q).await
    }

    /// Stream every grant matching `opts`.
    pub fn iterate_grants(&self, opts: ListGrantsOptions) -> PageStream<GrantRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<GrantRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_grants(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/opportunities/{opportunity_id}/` — a single opportunity.
    ///
    /// None of the fields below is in the SDK's default shape, so name the ones you want.
    ///
    /// **Award fields** (Tango API 5.5.0): `awarded`, `award_date`, `award_amount`, `awardee`, `awardee_uei`, `award_count`, `solicitation_opportunity_id` and the `awards(opportunity_id,notice_id,award_number,award_date,award_amount,awardee,awardee_uei)` expand.
    /// `award_date`, `award_amount`, `awardee` and `awardee_uei` are filled only where SAM.gov posted an award notice, and `award_amount` is the text SAM.gov published, not a number.
    /// When an award is posted as its own opportunity and references its solicitation, the award's `solicitation_opportunity_id` points back to the solicitation, whose `awards(...)` lists up to ten of the most recent linked awards; `award_count` is the full count.
    /// `awarded` is true when the opportunity has an award of its own or has linked awards.
    ///
    /// **Attachment counts** (Tango API 5.9.0): `meta(attachments_count,files_count,links_count)`.
    /// A `file` is a document attached to the notice (only files have extracted text) and a `link` is a URL the notice lists; `meta.attachments_count` still counts every attachment, so files plus links need not equal it.
    /// `files_count` and `links_count` are null until the record has been counted: treat null as unknown, not zero.
    ///
    /// **`attachments(extraction_status)`** (Tango API 5.11.0) reports `pending`, `extracting`, `completed`, `failed` or `unsupported` for each attachment, which says why `extracted_text` is missing. It is available on every plan and returned only when named; `attachments(*)` does not carry it.
    ///
    /// ```text
    /// opportunity_id,title,awarded,award_count,awards(notice_id,award_date,awardee_uei),meta(files_count,links_count),attachments(name,extraction_status)
    /// ```
    ///
    /// Sends [`SHAPE_OPPORTUNITIES_MINIMAL`](crate::SHAPE_OPPORTUNITIES_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_opportunity(
        &self,
        opportunity_id: &str,
        opts: Option<GetOpportunityOptions>,
    ) -> Result<OpportunityRecord> {
        if opportunity_id.is_empty() {
            return Err(Error::Validation {
                message: "get_opportunity: opportunity_id is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_OPPORTUNITIES_MINIMAL));
        let path = format!("/api/opportunities/{}/", urlencoding(opportunity_id));
        self.get_json::<OpportunityRecord>(&path, &q).await
    }

    /// `GET /api/notices/{notice_id}/` — a single notice.
    ///
    /// None of the fields below is in the SDK's default shape, so name the ones you want.
    ///
    /// - **Award fields** (Tango API 5.5.0): `award_date`, `award_amount`, `awardee` and `awardee_uei`, filled only where the notice posted an award.
    /// - **Attachment counts** (Tango API 5.9.0): `file_count` and `link_count` beside `attachment_count`, which still counts every attachment, links included. The new counts are null until the record has been counted: treat null as unknown, not zero.
    /// - **`attachments(extraction_status)`** (Tango API 5.11.0): `pending`, `extracting`, `completed`, `failed` or `unsupported` per attachment, on every plan, returned only when named.
    ///
    /// Sends [`SHAPE_NOTICES_MINIMAL`](crate::SHAPE_NOTICES_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_notice(
        &self,
        notice_id: &str,
        opts: Option<GetNoticeOptions>,
    ) -> Result<NoticeRecord> {
        if notice_id.is_empty() {
            return Err(Error::Validation {
                message: "get_notice: notice_id is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_NOTICES_MINIMAL));
        let path = format!("/api/notices/{}/", urlencoding(notice_id));
        self.get_json::<NoticeRecord>(&path, &q).await
    }

    /// `GET /api/forecasts/{id}/` — a single procurement forecast.
    ///
    /// Sends [`SHAPE_FORECASTS_MINIMAL`](crate::SHAPE_FORECASTS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_forecast(
        &self,
        id: &str,
        opts: Option<GetForecastOptions>,
    ) -> Result<ForecastRecord> {
        if id.is_empty() {
            return Err(Error::Validation {
                message: "get_forecast: id is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_FORECASTS_MINIMAL));
        let path = format!("/api/forecasts/{}/", urlencoding(id));
        self.get_json::<ForecastRecord>(&path, &q).await
    }

    /// `GET /api/grants/{grant_id}/` — a single grant opportunity.
    ///
    /// Sends [`SHAPE_GRANTS_MINIMAL`](crate::SHAPE_GRANTS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_grant(
        &self,
        grant_id: &str,
        opts: Option<GetGrantOptions>,
    ) -> Result<GrantRecord> {
        if grant_id.is_empty() {
            return Err(Error::Validation {
                message: "get_grant: grant_id is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_GRANTS_MINIMAL));
        let path = format!("/api/grants/{}/", urlencoding(grant_id));
        self.get_json::<GrantRecord>(&path, &q).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_q(q: &[(String, String)], k: &str) -> Option<String> {
        q.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone())
    }

    #[test]
    fn opportunities_emits_all_string_filters() {
        let opts = ListOpportunitiesOptions::builder()
            .active(true)
            .agency("9700")
            .first_notice_date_after("2024-01-01")
            .last_notice_date_before("2024-12-31")
            .naics("541512")
            .notice_type("PRESOL")
            .ordering("-response_deadline")
            .place_of_performance("VA")
            .psc("D302")
            .response_deadline_after("2024-01-15")
            .response_deadline_before("2024-03-31")
            .search("cloud computing")
            .set_aside("8A")
            .solicitation_number("W15P7T24R0001")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "active").as_deref(), Some("true"));
        assert_eq!(get_q(&q, "agency").as_deref(), Some("9700"));
        assert_eq!(
            get_q(&q, "first_notice_date_after").as_deref(),
            Some("2024-01-01")
        );
        assert_eq!(
            get_q(&q, "last_notice_date_before").as_deref(),
            Some("2024-12-31")
        );
        assert_eq!(get_q(&q, "naics").as_deref(), Some("541512"));
        assert_eq!(get_q(&q, "notice_type").as_deref(), Some("PRESOL"));
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("-response_deadline"));
        assert_eq!(get_q(&q, "place_of_performance").as_deref(), Some("VA"));
        assert_eq!(get_q(&q, "psc").as_deref(), Some("D302"));
        assert_eq!(get_q(&q, "search").as_deref(), Some("cloud computing"));
        assert_eq!(get_q(&q, "set_aside").as_deref(), Some("8A"));
        assert_eq!(
            get_q(&q, "solicitation_number").as_deref(),
            Some("W15P7T24R0001")
        );
    }

    #[test]
    fn opportunities_active_false_emits_false() {
        let opts = ListOpportunitiesOptions::builder().active(false).build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "active").as_deref(), Some("false"));
    }

    #[test]
    fn opportunities_award_filters_emit() {
        let q = ListOpportunitiesOptions::builder()
            .awarded(false)
            .awardee_uei("ABCDEF123456|ZYXWVU654321")
            .build()
            .to_query();
        assert_eq!(get_q(&q, "awarded").as_deref(), Some("false"));
        assert_eq!(
            get_q(&q, "awardee_uei").as_deref(),
            Some("ABCDEF123456|ZYXWVU654321")
        );
        let q = ListOpportunitiesOptions::default().to_query();
        assert!(!q.iter().any(|(k, _)| k == "awarded" || k == "awardee_uei"));
    }

    #[test]
    fn opportunities_domain_emits() {
        let q = ListOpportunitiesOptions::builder()
            .domain("sam")
            .build()
            .to_query();
        assert_eq!(get_q(&q, "domain").as_deref(), Some("sam"));
        let q = ListOpportunitiesOptions::default().to_query();
        assert!(!q.iter().any(|(k, _)| k == "domain"));
    }

    #[test]
    fn opportunities_active_none_omits() {
        let opts = ListOpportunitiesOptions::default();
        let q = opts.to_query();
        assert!(!q.iter().any(|(k, _)| k == "active"));
    }

    #[test]
    fn notices_emits_filters_without_ordering_field() {
        let opts = ListNoticesOptions::builder()
            .active(true)
            .agency("9700")
            .naics("541512")
            .notice_type("AWARD")
            .posted_date_after("2024-01-01")
            .posted_date_before("2024-12-31")
            .search("cybersecurity")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "active").as_deref(), Some("true"));
        assert_eq!(get_q(&q, "agency").as_deref(), Some("9700"));
        assert_eq!(get_q(&q, "notice_type").as_deref(), Some("AWARD"));
        assert_eq!(get_q(&q, "search").as_deref(), Some("cybersecurity"));
    }

    #[test]
    fn forecasts_emits_all_filters() {
        let opts = ListForecastsOptions::builder()
            .agency("9700")
            .fiscal_year("2024")
            .fiscal_year_gte("2023")
            .fiscal_year_lte("2025")
            .naics_code("541512")
            .naics_starts_with("5415")
            .ordering("award_date")
            .source_system("SAM")
            .status("active")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "agency").as_deref(), Some("9700"));
        assert_eq!(get_q(&q, "fiscal_year").as_deref(), Some("2024"));
        assert_eq!(get_q(&q, "naics_starts_with").as_deref(), Some("5415"));
        assert_eq!(get_q(&q, "source_system").as_deref(), Some("SAM"));
        assert_eq!(get_q(&q, "status").as_deref(), Some("active"));
    }

    #[test]
    fn grants_emits_all_filters() {
        let opts = ListGrantsOptions::builder()
            .agency("9700")
            .applicant_types("11")
            .cfda_number("10.001")
            .grant_id("GRANT-123")
            .funding_categories("AR")
            .funding_instruments("G")
            .opportunity_number("OPP-001")
            .ordering("response_date")
            .posted_date_after("2024-01-01")
            .response_date_before("2024-11-30")
            .search("environment")
            .status("posted")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "applicant_types").as_deref(), Some("11"));
        assert_eq!(get_q(&q, "cfda_number").as_deref(), Some("10.001"));
        assert_eq!(get_q(&q, "grant_id").as_deref(), Some("GRANT-123"));
        assert_eq!(get_q(&q, "funding_categories").as_deref(), Some("AR"));
        assert_eq!(get_q(&q, "funding_instruments").as_deref(), Some("G"));
        assert_eq!(get_q(&q, "opportunity_number").as_deref(), Some("OPP-001"));
        assert_eq!(get_q(&q, "status").as_deref(), Some("posted"));
    }

    #[tokio::test]
    async fn get_grant_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client.get_grant("", None).await.expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("grant_id")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn get_opportunity_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .get_opportunity("", None)
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("opportunity_id")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn get_forecast_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client.get_forecast("", None).await.expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("id")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn get_notice_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client.get_notice("", None).await.expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("notice_id")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    #[allow(deprecated)]
    fn notices_never_send_deprecated_identifier_and_org_filters() {
        let q = ListNoticesOptions::builder()
            .agency("DOD")
            .notice_id("n1")
            .department("DOD")
            .office("W912")
            .build()
            .to_query();
        assert_eq!(
            q,
            vec![
                ("limit".to_string(), "25".to_string()),
                (
                    crate::internal::SDK_DEFAULT_SHAPE_KEY.to_string(),
                    crate::SHAPE_NOTICES_MINIMAL.to_string()
                ),
                ("agency".to_string(), "DOD".to_string())
            ]
        );
    }

    #[test]
    fn identifier_filters_emit() {
        let q = ListOpportunitiesOptions::builder()
            .opportunity_id("o1")
            .build()
            .to_query();
        assert_eq!(get_q(&q, "opportunity_id").as_deref(), Some("o1"));
        let q = ListForecastsOptions::builder().id("42").build().to_query();
        assert_eq!(get_q(&q, "id").as_deref(), Some("42"));
    }
}
