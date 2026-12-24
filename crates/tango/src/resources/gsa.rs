//! `GET /api/gsa_elibrary_contracts/` — GSA eLibrary contract listings.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, push_opt, push_opt_bool, push_page, push_shaping, shape_options, Query,
    DEFAULT_LIMIT,
};
use crate::models::GsaElibraryContractRecord;
use crate::pagination::{paged, Page, PageStream};
use crate::params::{Comma, Pipe};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use std::collections::BTreeMap;

/// Options for [`Client::list_gsa_elibrary_contracts`] and
/// [`Client::iterate_gsa_elibrary_contracts`].
///
/// The list returns only active contracts unless [`active`](Self::active) or [`delisted`](Self::delisted) is set; setting either replaces that default.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListGsaElibraryContractsOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size (server caps at 100).
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Comma-separated field selector. Use
    /// [`SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL`](crate::SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL)
    /// or roll your own.
    /// Unset sends [`SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL`](crate::SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    /// GSA schedule filter (e.g. `"MAS"`).
    #[builder(into)]
    pub schedule: Option<String>,
    /// Contract-number filter.
    #[builder(into)]
    pub contract_number: Option<String>,
    /// Internal Tango key filter.
    #[builder(into)]
    pub key: Option<String>,
    /// Procurement Instrument Identifier filter.
    #[builder(into)]
    pub piid: Option<String>,
    /// Recipient UEI filter.
    #[builder(into)]
    pub uei: Option<Pipe>,
    /// Special Item Number filter.
    #[builder(into)]
    pub sin: Option<Pipe>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<Pipe>,
    /// `Some(true)` keeps contracts GSA still lists whose current option period ends today or later; `Some(false)` keeps the rest. Unset, along with [`delisted`](Self::delisted), lists only active contracts.
    pub active: Option<bool>,
    /// `Some(true)` keeps contracts GSA no longer lists on eLibrary; `Some(false)` keeps those it still lists, whatever their option period.
    pub delisted: Option<bool>,
    /// Server-side sort spec (prefix `-` for descending).
    #[builder(into)]
    pub ordering: Option<Comma>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

impl ListGsaElibraryContractsOptions {
    pub(crate) fn to_query(&self) -> Result<Query> {
        let mut q = Query::default();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "schedule", self.schedule.as_deref());
        push_opt(&mut q, "contract_number", self.contract_number.as_deref());
        push_opt(&mut q, "key", self.key.as_deref());
        push_opt(&mut q, "piid", self.piid.as_deref());
        push_opt(&mut q, "uei", self.uei.as_deref());
        push_opt(&mut q, "sin", self.sin.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt_bool(&mut q, "active", self.active);
        push_opt_bool(&mut q, "delisted", self.delisted);
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra)?;
        Ok(q)
    }
}

shape_options!(
    /// Options for [`Client::get_gsa_elibrary_contract`].
    GetGsaElibraryContractOptions
);

paged!(page: ListGsaElibraryContractsOptions);

impl Client {
    /// `GET /api/gsa_elibrary_contracts/` — one page of GSA eLibrary contracts.
    ///
    /// Only active contracts come back unless `opts` sets [`active`](ListGsaElibraryContractsOptions::active) or [`delisted`](ListGsaElibraryContractsOptions::delisted).
    pub async fn list_gsa_elibrary_contracts(
        &self,
        opts: ListGsaElibraryContractsOptions,
    ) -> Result<Page<GsaElibraryContractRecord>> {
        let q = opts.to_query()?;
        self.get_page("/api/gsa_elibrary_contracts/", &q).await
    }

    /// `GET /api/gsa_elibrary_contracts/{uuid}/` — fetch a single GSA eLibrary
    /// contract by UUID.
    ///
    /// Returns the contract whether or not it is active or still listed.
    ///
    /// Sends [`SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL`](crate::SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_gsa_elibrary_contract(
        &self,
        uuid: &str,
        opts: Option<GetGsaElibraryContractOptions>,
    ) -> Result<GsaElibraryContractRecord> {
        if uuid.is_empty() {
            return Err(Error::Validation {
                message: "get_gsa_elibrary_contract: uuid is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL));
        let path = format!("/api/gsa_elibrary_contracts/{}/", urlencoding(uuid));
        self.get_json::<GsaElibraryContractRecord>(&path, &q).await
    }

    /// Stream every GSA eLibrary contract matching `opts`, active ones only unless `opts` sets [`active`](ListGsaElibraryContractsOptions::active) or [`delisted`](ListGsaElibraryContractsOptions::delisted).
    pub fn iterate_gsa_elibrary_contracts(
        &self,
        opts: ListGsaElibraryContractsOptions,
    ) -> PageStream<GsaElibraryContractRecord> {
        PageStream::over(self, opts, move |client, next| async move {
            client.list_gsa_elibrary_contracts(next).await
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
    fn list_gsa_all_filters_emit() {
        let opts = ListGsaElibraryContractsOptions::builder()
            .schedule("MAS")
            .contract_number("GS-35F-0119Y")
            .key("internal-key")
            .piid("GS35F0119Y")
            .uei("UEI12345")
            .sin("54151S")
            .search("cyber")
            .active(true)
            .delisted(false)
            .ordering("-contract_number")
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "schedule").as_deref(), Some("MAS"));
        assert_eq!(
            get_q(&q, "contract_number").as_deref(),
            Some("GS-35F-0119Y")
        );
        assert_eq!(get_q(&q, "key").as_deref(), Some("internal-key"));
        assert_eq!(get_q(&q, "piid").as_deref(), Some("GS35F0119Y"));
        assert_eq!(get_q(&q, "uei").as_deref(), Some("UEI12345"));
        assert_eq!(get_q(&q, "sin").as_deref(), Some("54151S"));
        assert_eq!(get_q(&q, "search").as_deref(), Some("cyber"));
        assert_eq!(get_q(&q, "active").as_deref(), Some("true"));
        assert_eq!(get_q(&q, "delisted").as_deref(), Some("false"));
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("-contract_number"));
    }

    #[test]
    fn list_gsa_unset_options_send_only_the_defaults() {
        let opts = ListGsaElibraryContractsOptions::builder().build();
        let q = opts.to_query().expect("query");
        assert_eq!(
            q.default_shape(),
            Some(crate::SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL)
        );
        assert_eq!(q, vec![("limit".to_string(), "25".to_string())]);
    }

    #[test]
    fn list_gsa_false_status_filters_reach_the_server() {
        let opts = ListGsaElibraryContractsOptions::builder()
            .active(false)
            .delisted(true)
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "active").as_deref(), Some("false"));
        assert_eq!(get_q(&q, "delisted").as_deref(), Some("true"));
    }

    #[test]
    fn list_gsa_shape_emits() {
        let opts = ListGsaElibraryContractsOptions::builder()
            .shape(crate::SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL)
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(
            get_q(&q, "shape").as_deref(),
            Some(crate::SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL)
        );
    }

    #[test]
    fn list_gsa_sends_page() {
        let opts = ListGsaElibraryContractsOptions::builder()
            .page(4u32)
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "page").as_deref(), Some("4"));
    }

    #[test]
    fn list_gsa_extra_emits() {
        let mut extra = BTreeMap::new();
        extra.insert("custom_x".to_string(), "xv".to_string());
        let opts = ListGsaElibraryContractsOptions::builder()
            .extra(extra)
            .build();
        let q = opts.to_query().expect("query");
        assert!(q.contains(&("custom_x".into(), "xv".into())));
    }

    #[tokio::test]
    async fn get_gsa_validates_empty_uuid() {
        let client = Client::builder().api_key("x").build().expect("client");
        let err = client
            .get_gsa_elibrary_contract("", None)
            .await
            .unwrap_err();
        match err {
            Error::Validation { message, .. } => {
                assert!(message.contains("uuid is required"));
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }
}
