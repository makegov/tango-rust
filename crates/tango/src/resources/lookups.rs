//! Reference / lookup endpoints — organizations, NAICS, PSC, MAS SINs,
//! Assistance Listings (CFDA), business types, offices, departments.
//!
//! These are read-only catalogues exposed by the Tango API for cross-referencing
//! contracts, IDVs, and other records.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, deprecated_ignored_setters, push_opt, push_opt_bool, push_page, push_shaping,
    shape_options, Paging, DEFAULT_LIMIT,
};
use crate::models::{
    AssistanceListingRecord, BusinessTypeRecord, DepartmentRecord, MasSinRecord, NaicsRecord,
    OfficeRecord, OrganizationRecord, PscRecord,
};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use std::collections::BTreeMap;
use std::sync::Arc;

// =====================================================================
// Organizations
// =====================================================================

/// Options for [`Client::list_organizations`] / [`Client::iterate_organizations`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListOrganizationsOptions {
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
    /// Unset sends [`SHAPE_ORGANIZATIONS_MINIMAL`](crate::SHAPE_ORGANIZATIONS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Organization types to match, any of them: `DEPARTMENT`, `AGENCY`, `MAJOR COMMAND`, `SUB COMMAND`, or `OFFICE`. Each is sent as its own `type=` key; the API ignores a value it doesn't know, so an unknown type matches nothing rather than failing.
    #[builder(default, with = |types: impl IntoIterator<Item = impl Into<String>>| types.into_iter().map(Into::into).collect())]
    pub r#type: Vec<String>,
    /// Filter by hierarchy level (e.g. `"1"` for departments).
    #[builder(into)]
    pub level: Option<String>,
    /// CGAC code filter.
    #[builder(into)]
    pub cgac: Option<String>,
    /// Parent organization filter.
    #[builder(into)]
    pub parent: Option<String>,
    /// When `Some(true)`, include inactive organizations; `Some(false)`
    /// excludes them. `None` leaves it to the server default.
    pub include_inactive: Option<bool>,

    /// Escape hatch for filter keys not first-classed here.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListOrganizationsOptionsBuilder, list_organizations_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListOrganizationsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_ORGANIZATIONS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "search", self.search.as_deref());
        for t in self.r#type.iter().filter(|t| !t.is_empty()) {
            q.push(("type".into(), t.clone()));
        }
        push_opt(&mut q, "level", self.level.as_deref());
        push_opt(&mut q, "cgac", self.cgac.as_deref());
        push_opt(&mut q, "parent", self.parent.as_deref());
        push_opt_bool(&mut q, "include_inactive", self.include_inactive);
        apply_extra(&mut q, &self.extra);
        q
    }
}

// =====================================================================
// NAICS
// =====================================================================

/// Options for [`Client::list_naics`] / [`Client::iterate_naics`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListNaicsOptions {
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

    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// SBA revenue size standard (exact match).
    #[builder(into)]
    pub revenue_limit: Option<String>,
    /// SBA employee size standard (exact match).
    #[builder(into)]
    pub employee_limit: Option<String>,
    /// Lower bound for SBA revenue size standard.
    #[builder(into)]
    pub revenue_limit_gte: Option<String>,
    /// Upper bound for SBA revenue size standard.
    #[builder(into)]
    pub revenue_limit_lte: Option<String>,
    /// Lower bound for SBA employee size standard.
    #[builder(into)]
    pub employee_limit_gte: Option<String>,
    /// Upper bound for SBA employee size standard.
    #[builder(into)]
    pub employee_limit_lte: Option<String>,

    /// Escape hatch for filter keys not first-classed here.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListNaicsOptionsBuilder, list_naics_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListNaicsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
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
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "revenue_limit", self.revenue_limit.as_deref());
        push_opt(&mut q, "employee_limit", self.employee_limit.as_deref());
        push_opt(
            &mut q,
            "revenue_limit_gte",
            self.revenue_limit_gte.as_deref(),
        );
        push_opt(
            &mut q,
            "revenue_limit_lte",
            self.revenue_limit_lte.as_deref(),
        );
        push_opt(
            &mut q,
            "employee_limit_gte",
            self.employee_limit_gte.as_deref(),
        );
        push_opt(
            &mut q,
            "employee_limit_lte",
            self.employee_limit_lte.as_deref(),
        );
        apply_extra(&mut q, &self.extra);
        q
    }
}

// =====================================================================
// PSC
// =====================================================================

/// Options for [`Client::list_psc`] / [`Client::iterate_psc`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListPscOptions {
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

    /// Not sent: `/api/psc/` has no search, and the API returns 400 for a query param it doesn't read. Page through the list and match client-side.
    #[deprecated(
        note = "ignored and never sent; the endpoint has no search. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = search_internal))]
    pub search: Option<String>,
    /// `Some(true)` returns only codes with contract award history. `Some(false)` is the same as unset: the server applies no filter.
    pub has_awards: Option<bool>,

    /// Escape hatch for filter keys not first-classed here.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListPscOptionsBuilder, list_psc_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

deprecated_ignored_setters!(ListPscOptionsBuilder, list_psc_options_builder::SetSearch, Search, search / maybe_search => search_internal / maybe_search_internal, "ignored and never sent: /api/psc/ has no search. Removed in the next major version.");

impl ListPscOptions {
    fn to_query(&self) -> Vec<(String, String)> {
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
        push_opt_bool(&mut q, "has_awards", self.has_awards);
        apply_extra(&mut q, &self.extra);
        q
    }
}

// =====================================================================
// MAS SINs
// =====================================================================

/// Options for [`Client::list_mas_sins`] / [`Client::iterate_mas_sins`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListMasSinsOptions {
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
    /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
    #[builder(into)]
    pub joiner: Option<String>,

    /// Free-text search filter (SIN number, title, description).
    #[builder(into)]
    pub search: Option<String>,

    /// Escape hatch for filter keys not first-classed here.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListMasSinsOptionsBuilder, list_mas_sins_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListMasSinsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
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
        push_opt(&mut q, "search", self.search.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

// =====================================================================
// Assistance Listings (CFDA)
// =====================================================================

/// Options for [`Client::list_assistance_listings`] / [`Client::iterate_assistance_listings`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListAssistanceListingsOptions {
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
    /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
    #[builder(into)]
    pub joiner: Option<String>,

    /// Not sent: `/api/assistance_listings/` has no search, and the API returns 400 for a query param it doesn't read. Page through the list and match client-side.
    #[deprecated(
        note = "ignored and never sent; the endpoint has no search. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = search_internal))]
    pub search: Option<String>,

    /// Escape hatch for filter keys not first-classed here.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListAssistanceListingsOptionsBuilder, list_assistance_listings_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

deprecated_ignored_setters!(ListAssistanceListingsOptionsBuilder, list_assistance_listings_options_builder::SetSearch, Search, search / maybe_search => search_internal / maybe_search_internal, "ignored and never sent: /api/assistance_listings/ has no search. Removed in the next major version.");

impl ListAssistanceListingsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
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
        apply_extra(&mut q, &self.extra);
        q
    }
}

// =====================================================================
// Business Types
// =====================================================================

/// Options for [`Client::list_business_types`] / [`Client::iterate_business_types`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListBusinessTypesOptions {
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
    /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
    #[builder(into)]
    pub joiner: Option<String>,

    /// Not sent: `/api/business_types/` has no search, and the API returns 400 for a query param it doesn't read. Page through the list and match client-side.
    #[deprecated(
        note = "ignored and never sent; the endpoint has no search. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = search_internal))]
    pub search: Option<String>,

    /// Escape hatch for filter keys not first-classed here.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListBusinessTypesOptionsBuilder, list_business_types_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

deprecated_ignored_setters!(ListBusinessTypesOptionsBuilder, list_business_types_options_builder::SetSearch, Search, search / maybe_search => search_internal / maybe_search_internal, "ignored and never sent: /api/business_types/ has no search. Removed in the next major version.");

impl ListBusinessTypesOptions {
    fn to_query(&self) -> Vec<(String, String)> {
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
        apply_extra(&mut q, &self.extra);
        q
    }
}

// =====================================================================
// Offices
// =====================================================================

/// Options for [`Client::list_offices`] / [`Client::iterate_offices`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListOfficesOptions {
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
    /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
    #[builder(into)]
    pub joiner: Option<String>,

    /// Free-text search filter (office name, code).
    #[builder(into)]
    pub search: Option<String>,

    /// Escape hatch for filter keys not first-classed here.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListOfficesOptionsBuilder, list_offices_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListOfficesOptions {
    fn to_query(&self) -> Vec<(String, String)> {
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
        push_opt(&mut q, "search", self.search.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

// =====================================================================
// Departments (deprecated)
// =====================================================================

/// Options for [`Client::list_departments`] / [`Client::iterate_departments`].
///
/// Deprecated in spirit: prefer [`ListOrganizationsOptions`] with `level = "1"`.
/// The standalone `/api/departments/` endpoint is retained for backward
/// compatibility.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListDepartmentsOptions {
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
    /// Separator between flattened keys, sent only with [`flat`](Self::flat); the API defaults to `.`.
    #[builder(into)]
    pub joiner: Option<String>,

    /// Not sent: `/api/departments/` has no search, and the API returns 400 for a query param it doesn't read. Use [`ListOrganizationsOptions`] with `search` and `level = "1"`.
    #[deprecated(
        note = "ignored and never sent; use `list_organizations` with `search` and `level = \"1\"`. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = search_internal))]
    pub search: Option<String>,

    /// Escape hatch for filter keys not first-classed here.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListDepartmentsOptionsBuilder, list_departments_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

deprecated_ignored_setters!(ListDepartmentsOptionsBuilder, list_departments_options_builder::SetSearch, Search, search / maybe_search => search_internal / maybe_search_internal, "ignored and never sent: /api/departments/ has no search; use `list_organizations` with `search` and `level = \"1\"`. Removed in the next major version.");

impl ListDepartmentsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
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
        apply_extra(&mut q, &self.extra);
        q
    }
}

// =====================================================================
// Client methods
// =====================================================================

shape_options!(
    /// Options for [`Client::get_organization`].
    GetOrganizationOptions
);

shape_options!(
    /// Options for [`Client::get_naics`].
    GetNaicsOptions
);

shape_options!(
    /// Options for [`Client::get_psc`].
    GetPscOptions
);

shape_options!(
    /// Options for [`Client::get_mas_sin`].
    GetMasSinOptions
);

shape_options!(
    /// Options for [`Client::get_assistance_listing`].
    GetAssistanceListingOptions
);

shape_options!(
    /// Options for [`Client::get_business_type`].
    GetBusinessTypeOptions
);

impl Client {
    // ----- Organizations -----

    /// `GET /api/organizations/` — one page of organization records.
    pub async fn list_organizations(
        &self,
        opts: ListOrganizationsOptions,
    ) -> Result<Page<OrganizationRecord>> {
        let q = opts.to_query();
        self.get_page("/api/organizations/", &q).await
    }

    /// Stream every organization record matching `opts`.
    pub fn iterate_organizations(
        &self,
        opts: ListOrganizationsOptions,
    ) -> PageStream<OrganizationRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<OrganizationRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_organizations(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/organizations/{key}/` — fetch a single organization.
    ///
    /// Sends [`SHAPE_ORGANIZATIONS_MINIMAL`](crate::SHAPE_ORGANIZATIONS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_organization(
        &self,
        key: &str,
        opts: Option<GetOrganizationOptions>,
    ) -> Result<OrganizationRecord> {
        if key.is_empty() {
            return Err(Error::Validation {
                message: "get_organization: organization key is required".into(),
                response: None,
            });
        }
        let path = format!("/api/organizations/{}/", urlencoding(key));
        self.get_json::<OrganizationRecord>(
            &path,
            &opts
                .unwrap_or_default()
                .to_query(Some(crate::SHAPE_ORGANIZATIONS_MINIMAL)),
        )
        .await
    }

    // ----- NAICS -----

    /// `GET /api/naics/` — one page of NAICS records.
    pub async fn list_naics(&self, opts: ListNaicsOptions) -> Result<Page<NaicsRecord>> {
        let q = opts.to_query();
        self.get_page("/api/naics/", &q).await
    }

    /// Stream every NAICS record matching `opts`.
    pub fn iterate_naics(&self, opts: ListNaicsOptions) -> PageStream<NaicsRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<NaicsRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_naics(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/naics/{code}/` — fetch a single NAICS record.
    pub async fn get_naics(
        &self,
        code: &str,
        opts: Option<GetNaicsOptions>,
    ) -> Result<NaicsRecord> {
        if code.is_empty() {
            return Err(Error::Validation {
                message: "get_naics: NAICS code is required".into(),
                response: None,
            });
        }
        let path = format!("/api/naics/{}/", urlencoding(code));
        self.get_json::<NaicsRecord>(&path, &opts.unwrap_or_default().to_query(None))
            .await
    }

    // ----- PSC -----

    /// `GET /api/psc/` — one page of PSC (Product/Service Code) records.
    pub async fn list_psc(&self, opts: ListPscOptions) -> Result<Page<PscRecord>> {
        let q = opts.to_query();
        self.get_page("/api/psc/", &q).await
    }

    /// Stream every PSC record matching `opts`.
    pub fn iterate_psc(&self, opts: ListPscOptions) -> PageStream<PscRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<PscRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_psc(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/psc/{code}/` — fetch a single PSC record.
    pub async fn get_psc(&self, code: &str, opts: Option<GetPscOptions>) -> Result<PscRecord> {
        if code.is_empty() {
            return Err(Error::Validation {
                message: "get_psc: PSC code is required".into(),
                response: None,
            });
        }
        let path = format!("/api/psc/{}/", urlencoding(code));
        self.get_json::<PscRecord>(&path, &opts.unwrap_or_default().to_query(None))
            .await
    }

    // ----- MAS SINs -----

    /// `GET /api/mas_sins/` — one page of GSA MAS Special Item Number records.
    pub async fn list_mas_sins(&self, opts: ListMasSinsOptions) -> Result<Page<MasSinRecord>> {
        let q = opts.to_query();
        self.get_page("/api/mas_sins/", &q).await
    }

    /// Stream every MAS SIN record matching `opts`.
    pub fn iterate_mas_sins(&self, opts: ListMasSinsOptions) -> PageStream<MasSinRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<MasSinRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_mas_sins(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/mas_sins/{sin}/` — fetch a single MAS SIN record.
    pub async fn get_mas_sin(
        &self,
        sin: &str,
        opts: Option<GetMasSinOptions>,
    ) -> Result<MasSinRecord> {
        if sin.is_empty() {
            return Err(Error::Validation {
                message: "get_mas_sin: MAS SIN is required".into(),
                response: None,
            });
        }
        let path = format!("/api/mas_sins/{}/", urlencoding(sin));
        self.get_json::<MasSinRecord>(&path, &opts.unwrap_or_default().to_query(None))
            .await
    }

    // ----- Assistance Listings -----

    /// `GET /api/assistance_listings/` — one page of CFDA program records.
    pub async fn list_assistance_listings(
        &self,
        opts: ListAssistanceListingsOptions,
    ) -> Result<Page<AssistanceListingRecord>> {
        let q = opts.to_query();
        self.get_page("/api/assistance_listings/", &q).await
    }

    /// Stream every Assistance Listing record matching `opts`.
    pub fn iterate_assistance_listings(
        &self,
        opts: ListAssistanceListingsOptions,
    ) -> PageStream<AssistanceListingRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<AssistanceListingRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_assistance_listings(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/assistance_listings/{number}/` — fetch a single Assistance
    /// Listing (CFDA program) by its CFDA number (e.g. `"10.001"`).
    pub async fn get_assistance_listing(
        &self,
        number: &str,
        opts: Option<GetAssistanceListingOptions>,
    ) -> Result<AssistanceListingRecord> {
        if number.is_empty() {
            return Err(Error::Validation {
                message: "get_assistance_listing: assistance listing number is required".into(),
                response: None,
            });
        }
        let path = format!("/api/assistance_listings/{}/", urlencoding(number));
        self.get_json::<AssistanceListingRecord>(&path, &opts.unwrap_or_default().to_query(None))
            .await
    }

    // ----- Business Types -----

    /// `GET /api/business_types/` — one page of business-type reference
    /// records (SBA / SAM.gov socioeconomic designations).
    pub async fn list_business_types(
        &self,
        opts: ListBusinessTypesOptions,
    ) -> Result<Page<BusinessTypeRecord>> {
        let q = opts.to_query();
        self.get_page("/api/business_types/", &q).await
    }

    /// Stream every business-type record matching `opts`.
    pub fn iterate_business_types(
        &self,
        opts: ListBusinessTypesOptions,
    ) -> PageStream<BusinessTypeRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<BusinessTypeRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_business_types(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/business_types/{code}/` — fetch a single business-type
    /// reference record by its short code.
    pub async fn get_business_type(
        &self,
        code: &str,
        opts: Option<GetBusinessTypeOptions>,
    ) -> Result<BusinessTypeRecord> {
        if code.is_empty() {
            return Err(Error::Validation {
                message: "get_business_type: business type code is required".into(),
                response: None,
            });
        }
        let path = format!("/api/business_types/{}/", urlencoding(code));
        self.get_json::<BusinessTypeRecord>(&path, &opts.unwrap_or_default().to_query(None))
            .await
    }

    // ----- Offices -----

    /// `GET /api/offices/` — one page of federal contracting office records.
    pub async fn list_offices(&self, opts: ListOfficesOptions) -> Result<Page<OfficeRecord>> {
        let q = opts.to_query();
        self.get_page("/api/offices/", &q).await
    }

    /// Stream every office record matching `opts`.
    pub fn iterate_offices(&self, opts: ListOfficesOptions) -> PageStream<OfficeRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<OfficeRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_offices(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/offices/{code}/` — fetch a single office record by its
    /// FPDS-NG office code.
    pub async fn get_office(&self, code: &str) -> Result<OfficeRecord> {
        if code.is_empty() {
            return Err(Error::Validation {
                message: "get_office: office code is required".into(),
                response: None,
            });
        }
        let path = format!("/api/offices/{}/", urlencoding(code));
        self.get_json::<OfficeRecord>(&path, &[]).await
    }

    // ----- Departments -----

    /// `GET /api/departments/` — one page of department records.
    ///
    /// Prefer [`Client::list_organizations`] with `level = "1"` for new code.
    /// The standalone `/api/departments/` endpoint is retained for backward
    /// compatibility.
    pub async fn list_departments(
        &self,
        opts: ListDepartmentsOptions,
    ) -> Result<Page<DepartmentRecord>> {
        let q = opts.to_query();
        self.get_page("/api/departments/", &q).await
    }

    /// Stream every department record matching `opts`.
    pub fn iterate_departments(
        &self,
        opts: ListDepartmentsOptions,
    ) -> PageStream<DepartmentRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<DepartmentRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_departments(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/departments/{code}/` — fetch a single department by code (e.g. `"97"` for DoD).
    ///
    /// The API's department `code` is an integer, so the returned record carries it as a JSON number (`97`), not a string.
    /// An agency's nested `department.code` is the same integer, while the agency's own `code` is a string (`"9700"`).
    pub async fn get_department(&self, code: &str) -> Result<DepartmentRecord> {
        if code.is_empty() {
            return Err(Error::Validation {
                message: "get_department: department code is required".into(),
                response: None,
            });
        }
        let path = format!("/api/departments/{}/", urlencoding(code));
        self.get_json::<DepartmentRecord>(&path, &[]).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_q(q: &[(String, String)], k: &str) -> Option<String> {
        q.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone())
    }

    #[test]
    fn psc_has_awards_emits() {
        let q = ListPscOptions::builder()
            .has_awards(true)
            .build()
            .to_query();
        assert_eq!(get_q(&q, "has_awards").as_deref(), Some("true"));
        assert_eq!(
            ListPscOptions::builder().build().to_query(),
            vec![("limit".to_string(), "25".to_string())]
        );
    }

    // ----- Organizations -----

    #[test]
    fn organizations_emits_filters() {
        let opts = ListOrganizationsOptions::builder()
            .search("Defense")
            .r#type(["AGENCY"])
            .level("1")
            .cgac("097")
            .parent("DOD")
            .include_inactive(false)
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "search").as_deref(), Some("Defense"));
        assert_eq!(get_q(&q, "type").as_deref(), Some("AGENCY"));
        assert_eq!(get_q(&q, "level").as_deref(), Some("1"));
        assert_eq!(get_q(&q, "cgac").as_deref(), Some("097"));
        assert_eq!(get_q(&q, "parent").as_deref(), Some("DOD"));
        assert_eq!(get_q(&q, "include_inactive").as_deref(), Some("false"));
    }

    #[tokio::test]
    async fn get_organization_empty_key_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c.get_organization("", None).await.expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ----- NAICS -----

    #[test]
    fn naics_emits_size_filters() {
        let opts = ListNaicsOptions::builder()
            .search("software")
            .revenue_limit_gte("1000000")
            .employee_limit_lte("500")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "search").as_deref(), Some("software"));
        assert_eq!(get_q(&q, "revenue_limit_gte").as_deref(), Some("1000000"));
        assert_eq!(get_q(&q, "employee_limit_lte").as_deref(), Some("500"));
    }

    #[tokio::test]
    async fn get_naics_empty_code_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c.get_naics("", None).await.expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ----- PSC -----

    #[test]
    #[allow(deprecated)]
    fn lookups_without_search_never_send_it() {
        let only_limit = vec![("limit".to_string(), "5".to_string())];
        let q = ListPscOptions::builder()
            .limit(5u32)
            .search("services")
            .build()
            .to_query();
        assert_eq!(q, only_limit);
        let q = ListAssistanceListingsOptions::builder()
            .limit(5u32)
            .search("10.001")
            .build()
            .to_query();
        assert_eq!(q, only_limit);
        let q = ListBusinessTypesOptions::builder()
            .limit(5u32)
            .search("8(a)")
            .build()
            .to_query();
        assert_eq!(q, only_limit);
        let q = ListDepartmentsOptions::builder()
            .limit(5u32)
            .search("Defense")
            .build()
            .to_query();
        assert_eq!(q, only_limit);
    }

    #[tokio::test]
    async fn get_psc_empty_code_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c.get_psc("", None).await.expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ----- MAS SINs -----

    #[test]
    fn mas_sins_emits_search() {
        let opts = ListMasSinsOptions::builder().search("54151S").build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "search").as_deref(), Some("54151S"));
    }

    #[tokio::test]
    async fn get_mas_sin_empty_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c.get_mas_sin("", None).await.expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ----- Assistance Listings -----

    #[test]
    fn assistance_listings_paginates() {
        let opts = ListAssistanceListingsOptions::builder()
            .page(2u32)
            .limit(50u32)
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "page").as_deref(), Some("2"));
        assert_eq!(get_q(&q, "limit").as_deref(), Some("50"));
    }

    #[tokio::test]
    async fn get_assistance_listing_empty_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c
            .get_assistance_listing("", None)
            .await
            .expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ----- Business Types -----

    #[test]
    fn business_types_passes_shape() {
        let opts = ListBusinessTypesOptions::builder()
            .shape("code,name")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "shape").as_deref(), Some("code,name"));
    }

    #[tokio::test]
    async fn get_business_type_empty_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c.get_business_type("", None).await.expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ----- Offices -----

    #[test]
    fn offices_emits_search() {
        let opts = ListOfficesOptions::builder().search("FA8650").build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "search").as_deref(), Some("FA8650"));
    }

    #[tokio::test]
    async fn get_office_empty_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c.get_office("").await.expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ----- Departments -----

    #[test]
    #[allow(deprecated)]
    fn departments_never_sends_cursor() {
        let opts = ListDepartmentsOptions::builder()
            .cursor("abc".to_string())
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "cursor"), None);
    }

    #[tokio::test]
    async fn get_department_empty_is_validation() {
        let c = Client::builder().api_key("k").build().expect("client");
        let err = c.get_department("").await.expect_err("must error");
        assert!(matches!(err, Error::Validation { .. }));
    }

    // ----- Extra escape hatch -----

    #[test]
    fn extra_keys_pass_through() {
        let mut extra = BTreeMap::new();
        extra.insert("custom".into(), "value".into());
        let opts = ListNaicsOptions::builder().extra(extra).build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "custom").as_deref(), Some("value"));
    }

    #[test]
    fn empty_extra_value_is_skipped() {
        let mut extra = BTreeMap::new();
        extra.insert("skip".into(), String::new());
        let opts = ListPscOptions::builder().extra(extra).build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "skip"), None);
    }
}
