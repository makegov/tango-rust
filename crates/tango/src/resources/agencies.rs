//! `GET /api/agencies/` and `GET /api/agencies/{code}/contracts/{which}/`.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    push_cursor, push_opt, push_page, push_shaping, shape_options, Query, DEFAULT_LIMIT,
};
use crate::models::{AgencyRecord, ContractRecord};
use crate::pagination::{paged, Page, PageStream};
use crate::params::{Comma, Pipe};
use bon::Builder;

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
    /// Comma-separated field selector; unset or empty sends none, so the API applies its own default.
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
    pub search: Option<Pipe>,
}

impl ListAgenciesOptions {
    fn to_query(&self) -> Query {
        let mut q = Query::default();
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
    pub ordering: Option<Comma>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
}

impl AgencyContractsOptions {
    fn to_query(&self) -> Query {
        let mut q = Query::default();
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

paged!(page: ListAgenciesOptions);
paged!(cursor: AgencyContractsOptions);

impl Client {
    /// `GET /api/agencies/` — list federal agencies.
    pub async fn list_agencies(&self, opts: ListAgenciesOptions) -> Result<Page<AgencyRecord>> {
        let q = opts.to_query();
        self.get_page("/api/agencies/", &q).await
    }

    /// Stream every agency matching `opts`, following the server's `page`.
    pub fn iterate_agencies(&self, opts: ListAgenciesOptions) -> PageStream<AgencyRecord> {
        PageStream::over(self, opts, move |client, next| async move {
            client.list_agencies(next).await
        })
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
    PageStream::over(client, opts, move |client, next| {
        let code = code.clone();
        async move { list_agency_contracts(&client, &code, which, next).await }
    })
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
    fn list_agencies_emits_shaping() {
        let opts = ListAgenciesOptions::builder()
            .shape("code,name")
            .flat(true)
            .joiner("__")
            .build();
        let q = opts.to_query();
        for pair in [("shape", "code,name"), ("flat", "true"), ("joiner", "__")] {
            assert!(q.contains(&(pair.0.into(), pair.1.into())), "{pair:?}");
        }
        assert_eq!(
            ListAgenciesOptions::default().to_query().default_shape(),
            None
        );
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
