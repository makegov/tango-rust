//! `GET /api/agencies/` and `GET /api/agencies/{code}/contracts/{which}/`.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    deprecated_ignored_setters, push_cursor, push_opt, push_page, push_shaping, shape_options,
    Paging, DEFAULT_LIMIT,
};
use crate::models::{AgencyRecord, ContractRecord};
use crate::pagination::{FetchFn, Page, PageStream};
use bon::Builder;
use std::sync::Arc;

/// Options for [`Client::list_agencies`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListAgenciesOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size, sent as given; the API caps it at 100.
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
}

impl ListAgenciesOptions {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_opt(&mut q, "search", self.search.as_deref());
        q
    }
}

/// Options for the agency contract sub-resources
/// (`list_agency_awarding_contracts` / `list_agency_funding_contracts`).
///
/// Mirrors `AgencyContractsOptions` in the Node SDK.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct AgencyContractsOptions {
    /// Not sent: the route is keyset-paginated, so a page number is ignored. Use [`cursor`](Self::cursor).
    #[deprecated(
        note = "ignored and never sent; the route is keyset-paginated. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = page_internal))]
    pub page: Option<u32>,
    /// Page size (server caps at 100).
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
    /// Joiner used between flattened keys when `flat=true`. Defaults to `.` server-side.
    #[builder(into)]
    pub joiner: Option<String>,
    /// Server-side sort spec (endpoint-specific allowlist; prefix with `-` for descending).
    #[builder(into)]
    pub ordering: Option<String>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
}

deprecated_ignored_setters!(AgencyContractsOptionsBuilder, agency_contracts_options_builder::SetPage, Page, page / maybe_page => page_internal / maybe_page_internal, impl Into<u32>, "ignored and never sent: the route is keyset-paginated. Removed in the next major version.");

impl AgencyContractsOptions {
    fn to_query(&self) -> Vec<(String, String)> {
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
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        q
    }
}

/// Alias matching the plan's `R-01` naming — same as [`AgencyContractsOptions`].
pub type ListAgencyAwardingContractsOptions = AgencyContractsOptions;
/// Alias matching the plan's `R-01` naming — same as [`AgencyContractsOptions`].
pub type ListAgencyFundingContractsOptions = AgencyContractsOptions;

shape_options!(
    /// Per-agency get options.
    GetAgencyOptions
);

impl Client {
    /// `GET /api/agencies/` — list federal agencies.
    pub async fn list_agencies(&self, opts: ListAgenciesOptions) -> Result<Page<AgencyRecord>> {
        let q = opts.to_query();
        self.get_page("/api/agencies/", &q).await
    }

    /// Stream every agency matching `opts`, following the server's `page`.
    pub fn iterate_agencies(&self, opts: ListAgenciesOptions) -> PageStream<AgencyRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<AgencyRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_agencies(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/agencies/{code}/` — fetch a single agency.
    ///
    /// `code` is typically a CGAC code (e.g. `"9700"` for the Department of
    /// Defense). Returns a typed [`AgencyRecord`]; forward-compatible server
    /// fields land in [`AgencyRecord::extra`].
    pub async fn get_agency(
        &self,
        code: &str,
        opts: Option<GetAgencyOptions>,
    ) -> Result<AgencyRecord> {
        if code.is_empty() {
            return Err(Error::Validation {
                message: "agency code is required".into(),
                response: None,
            });
        }
        let q = opts.unwrap_or_default().to_query(None);
        let path = format!("/api/agencies/{}/", urlencoding(code));
        self.get_json::<AgencyRecord>(&path, &q).await
    }

    /// `GET /api/agencies/{code}/contracts/awarding/` — contracts where this
    /// agency is the **awarding** agency.
    pub async fn list_agency_awarding_contracts(
        &self,
        code: &str,
        opts: AgencyContractsOptions,
    ) -> Result<Page<ContractRecord>> {
        list_agency_contracts(self, code, "awarding", opts).await
    }

    /// `GET /api/agencies/{code}/contracts/funding/` — contracts where this
    /// agency is the **funding** agency.
    pub async fn list_agency_funding_contracts(
        &self,
        code: &str,
        opts: AgencyContractsOptions,
    ) -> Result<Page<ContractRecord>> {
        list_agency_contracts(self, code, "funding", opts).await
    }

    /// Stream every contract where `code` is the awarding agency.
    pub fn iterate_agency_awarding_contracts(
        &self,
        code: &str,
        opts: AgencyContractsOptions,
    ) -> PageStream<ContractRecord> {
        iterate_agency_contracts(self, code.to_string(), "awarding", opts)
    }

    /// Stream every contract where `code` is the funding agency.
    pub fn iterate_agency_funding_contracts(
        &self,
        code: &str,
        opts: AgencyContractsOptions,
    ) -> PageStream<ContractRecord> {
        iterate_agency_contracts(self, code.to_string(), "funding", opts)
    }
}

async fn list_agency_contracts(
    client: &Client,
    code: &str,
    which: &str,
    opts: AgencyContractsOptions,
) -> Result<Page<ContractRecord>> {
    if code.is_empty() {
        return Err(Error::Validation {
            message: "agency code is required".into(),
            response: None,
        });
    }
    let q = opts.to_query();
    let path = format!("/api/agencies/{}/contracts/{which}/", urlencoding(code));
    client.get_page(&path, &q).await
}

fn iterate_agency_contracts(
    client: &Client,
    code: String,
    which: &'static str,
    opts: AgencyContractsOptions,
) -> PageStream<ContractRecord> {
    let opts = Arc::new(opts);
    let code = Arc::new(code);
    let fetch: FetchFn<ContractRecord> = Box::new(move |client, _page, cursor| {
        let opts = (*opts).clone();
        let mut next = opts;
        next.cursor = cursor;
        let code = code.clone();
        Box::pin(async move { list_agency_contracts(&client, &code, which, next).await })
    });
    PageStream::new(client.clone(), fetch, Paging::Cursor)
}

/// Minimal path-segment escaping. The Tango API rejects `+` as a space
/// substitute, so we percent-encode like `url::PathEscape` (using `%20`).
pub(crate) fn urlencoding(s: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(s.len());
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => write!(&mut out, "%{byte:02X}").expect("write to String never fails"),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_agencies_sends_limit_uncapped() {
        let opts = ListAgenciesOptions::builder().limit(500u32).build();
        let q = opts.to_query();
        assert_eq!(
            q.iter()
                .find(|(k, _)| k == "limit")
                .map(|(_, v)| v.as_str()),
            Some("500")
        );
    }

    #[test]
    fn list_agencies_emits_search() {
        let opts = ListAgenciesOptions::builder().search("defense").build();
        let q = opts.to_query();
        assert!(q.contains(&("search".into(), "defense".into())));
    }

    #[test]
    fn agency_contracts_emits_joiner_only_when_flat() {
        let opts = AgencyContractsOptions::builder()
            .joiner("__".to_string())
            .build();
        let q = opts.to_query();
        assert!(!q.iter().any(|(k, _)| k == "joiner"));

        let opts = AgencyContractsOptions::builder()
            .flat(true)
            .joiner("__".to_string())
            .build();
        let q = opts.to_query();
        assert!(q.contains(&("joiner".into(), "__".into())));
    }

    #[test]
    fn urlencoding_handles_special_chars() {
        assert_eq!(urlencoding("9700"), "9700");
        assert_eq!(urlencoding("AB CD"), "AB%20CD");
        assert_eq!(urlencoding("a/b"), "a%2Fb");
        assert_eq!(urlencoding("foo+bar"), "foo%2Bbar");
    }
}
