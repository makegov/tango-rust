//! `GET /api/contracts/` — list and stream federal contract records.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, push_opt, push_page, replace_opt, shape_options, Query, TRANSACTIONS_DEFAULT_LIMIT,
};
use crate::models::{AwardTransaction, ContractRecord, SubawardRecord};
use crate::pagination::{paged, Page, PageStream};
use crate::params::{Comma, Pipe};
use crate::resources::agencies::urlencoding;
use crate::resources::award_filters::award_list_options;
use crate::resources::subawards::ListSubawardsOptions;
use bon::Builder;

award_list_options!(
    contract,
    /// Options for [`Client::list_contracts`] and [`Client::iterate_contracts`].
    ///
    /// SDK-friendly aliases (`naics_code`, `psc_code`, `recipient_name`,
    /// `recipient_uei`, `set_aside_type`) map to the canonical API names —
    /// passing both prefers the SDK alias to mirror the Node and Python SDKs.
    ListContractsOptions,
    SHAPE_CONTRACTS_MINIMAL {
    /// Ask for an exact `count` instead of the estimate the API reports past 1,000 matches; it costs the server a full count.
    #[builder(default)]
    exact: bool,
    /// Solicitation identifier filter.
    #[builder(into)]
    solicitation_identifier: Option<Pipe>,
    /// SDK-friendly alias for [`naics`](Self::naics).
    #[builder(into)]
    naics_code: Option<Pipe>,
    /// SDK-friendly alias for [`psc`](Self::psc).
    #[builder(into)]
    psc_code: Option<Pipe>,
    /// SDK-friendly alias for [`recipient`](Self::recipient).
    #[builder(into)]
    recipient_name: Option<String>,
    /// SDK-friendly alias for [`uei`](Self::uei). Several UEIs joined by `|` match awards to any of them, up to 500 (Tango API 5.11.0).
    #[builder(into)]
    recipient_uei: Option<Pipe>,
    /// SDK-friendly alias for [`set_aside`](Self::set_aside).
    #[builder(into)]
    set_aside_type: Option<Pipe>,
    /// SDK-friendly alias for [`search`](Self::search).
    #[builder(into)]
    keyword: Option<String>,
    /// Sort field — combined with [`order`](Self::order) into `ordering`.
    #[builder(into)]
    sort: Option<String>,
    /// `"asc"` or `"desc"`. Only meaningful when `sort` is set.
    #[builder(into)]
    order: Option<String>,
    }
);

impl ListContractsOptions {
    fn to_query(&self) -> Result<Query> {
        let mut q = Query::default();
        self.push_award_params(&mut q);
        if self.exact {
            q.push(("exact".into(), "true".into()));
        }
        push_opt(
            &mut q,
            "solicitation_identifier",
            self.solicitation_identifier.as_deref(),
        );
        // The SDK aliases win over the canonical names they stand for.
        for (key, alias) in [
            ("naics", self.naics_code.as_deref()),
            ("psc", self.psc_code.as_deref()),
            ("recipient", self.recipient_name.as_deref()),
            ("uei", self.recipient_uei.as_deref()),
            ("set_aside", self.set_aside_type.as_deref()),
            ("search", self.keyword.as_deref()),
        ] {
            replace_opt(&mut q, key, alias);
        }
        if let Some(sort) = self.sort.as_deref().filter(|s| !s.is_empty()) {
            let prefix = if self.order.as_deref() == Some("desc") {
                "-"
            } else {
                ""
            };
            replace_opt(&mut q, "ordering", Some(&format!("{prefix}{sort}")));
        }
        apply_extra(&mut q, &self.extra)?;
        Ok(q)
    }
}

/// Options for the transaction lists, [`Client::list_contract_transactions`] and [`Client::list_idv_transactions`]: paging only, since the routes take no shaping, ordering, or search.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListTransactionsOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size; the API caps it at 500.
    /// Unset sends 100; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
}

impl ListTransactionsOptions {
    pub(crate) fn to_query(&self) -> Query {
        let mut q = Query::default();
        push_page(
            &mut q,
            self.page,
            self.limit,
            Some(TRANSACTIONS_DEFAULT_LIMIT),
        );
        q
    }
}

shape_options!(
    /// Options for [`Client::get_contract`]: shaping only, since a detail route takes no paging params.
    GetContractOptions
);

paged!(cursor: ListContractsOptions);
paged!(page: ListTransactionsOptions);

impl Client {
    /// `GET /api/contracts/` — one page of federal contract records.
    ///
    /// Name `obligations_by_fiscal_year(fiscal_year,obligated)` in `shape` for the award's obligations per federal fiscal year (Tango API 5.11.0), which decodes into [`ContractRecord::obligations_by_fiscal_year`](crate::models::ContractRecord::obligations_by_fiscal_year).
    /// The same expand works on the IDV, OTA and OT IDV lists and every award `get_*`, but it is always null on IDVs and OT IDVs.
    pub async fn list_contracts(&self, opts: ListContractsOptions) -> Result<Page<ContractRecord>> {
        let q = opts.to_query()?;
        self.get_page("/api/contracts/", &q).await
    }

    /// `GET /api/contracts/{key}/` — a single federal contract record.
    ///
    /// Sends [`SHAPE_CONTRACTS_MINIMAL`](crate::SHAPE_CONTRACTS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_contract(
        &self,
        key: &str,
        opts: Option<GetContractOptions>,
    ) -> Result<ContractRecord> {
        if key.is_empty() {
            return Err(Error::Validation {
                message: "get_contract: key is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_CONTRACTS_MINIMAL));
        let path = format!("/api/contracts/{}/", urlencoding(key));
        self.get_json::<ContractRecord>(&path, &q).await
    }

    /// `GET /api/contracts/{key}/subawards/` — subawards reported against a
    /// single prime contract. Takes the [`ListSubawardsOptions`] filters; the route has no `search`.
    pub async fn list_contract_subawards(
        &self,
        key: &str,
        opts: Option<ListSubawardsOptions>,
    ) -> Result<Page<SubawardRecord>> {
        if key.is_empty() {
            return Err(Error::Validation {
                message: "list_contract_subawards: key is required".into(),
                response: None,
            });
        }
        let q = opts.unwrap_or_default().to_query()?;
        let path = format!("/api/contracts/{}/subawards/", urlencoding(key));
        self.get_page(&path, &q).await
    }

    /// Stream every subaward reported against one prime contract, following the server's `page`.
    pub fn iterate_contract_subawards(
        &self,
        key: &str,
        opts: Option<ListSubawardsOptions>,
    ) -> PageStream<SubawardRecord> {
        let key = key.to_string();
        PageStream::over(self, opts.unwrap_or_default(), move |client, next| {
            let key = key.clone();
            async move { client.list_contract_subawards(&key, Some(next)).await }
        })
    }

    /// `GET /api/contracts/{key}/transactions/` — the actions on one contract, latest first, each with its `action_type` as `{code, description}`. The route takes only `page` and `limit`.
    pub async fn list_contract_transactions(
        &self,
        key: &str,
        opts: Option<ListTransactionsOptions>,
    ) -> Result<Page<AwardTransaction>> {
        if key.is_empty() {
            return Err(Error::Validation {
                message: "list_contract_transactions: key is required".into(),
                response: None,
            });
        }
        let q = opts.unwrap_or_default().to_query();
        let path = format!("/api/contracts/{}/transactions/", urlencoding(key));
        self.get_page(&path, &q).await
    }

    /// Stream every transaction backing one contract, following the server's `page`.
    pub fn iterate_contract_transactions(
        &self,
        key: &str,
        opts: Option<ListTransactionsOptions>,
    ) -> PageStream<AwardTransaction> {
        let key = key.to_string();
        PageStream::over(self, opts.unwrap_or_default(), move |client, next| {
            let key = key.clone();
            async move { client.list_contract_transactions(&key, Some(next)).await }
        })
    }

    /// Stream every federal contract record matching `opts`, starting at `opts.cursor` (the first page when unset) and following the `cursor` in the server's `next` URL.
    ///
    /// ```no_run
    /// # use tango::{Client, ListContractsOptions};
    /// # use futures::TryStreamExt;
    /// # async fn run(client: Client) -> tango::Result<()> {
    /// let mut s = client.iterate_contracts(
    ///     ListContractsOptions::builder().awarding_agency("9700").build(),
    /// );
    /// while let Some(record) = s.try_next().await? {
    ///     let _ = record;
    /// }
    /// # Ok(()) }
    /// ```
    pub fn iterate_contracts(&self, opts: ListContractsOptions) -> PageStream<ContractRecord> {
        PageStream::over(self, opts, move |client, next| async move {
            client.list_contracts(next).await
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
    fn alias_prefers_sdk_name_over_canonical() {
        let opts = ListContractsOptions::builder()
            .naics_code("541512")
            .naics("999999")
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "naics").as_deref(), Some("541512"));
    }

    #[test]
    fn alias_falls_through_to_canonical() {
        let opts = ListContractsOptions::builder().naics("541512").build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "naics").as_deref(), Some("541512"));
    }

    #[test]
    fn sort_plus_order_builds_ordering() {
        let opts = ListContractsOptions::builder()
            .sort("obligated")
            .order("desc")
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("-obligated"));
    }

    #[test]
    fn sort_without_order_defaults_ascending() {
        let opts = ListContractsOptions::builder().sort("award_date").build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("award_date"));
    }

    #[test]
    fn sends_cursor() {
        let opts = ListContractsOptions::builder()
            .cursor("abc".to_string())
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "cursor").as_deref(), Some("abc"));
    }

    #[test]
    fn shape_emits() {
        let opts = ListContractsOptions::builder()
            .shape(crate::SHAPE_CONTRACTS_MINIMAL)
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(
            get_q(&q, "shape").as_deref(),
            Some(crate::SHAPE_CONTRACTS_MINIMAL)
        );
    }

    #[tokio::test]
    async fn get_contract_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client.get_contract("", None).await.expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("key")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn list_contract_subawards_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_contract_subawards("", None)
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("key")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn list_contract_transactions_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_contract_transactions("", None)
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("key")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn list_contracts_key_filter_emits() {
        let q = ListContractsOptions::builder()
            .key("K1|K2")
            .build()
            .to_query()
            .expect("query");
        assert_eq!(get_q(&q, "key").as_deref(), Some("K1|K2"));
    }

    #[test]
    fn list_contracts_commercial_item_acquisition_procedures_emits() {
        let q = ListContractsOptions::builder()
            .commercial_item_acquisition_procedures("A|E")
            .build()
            .to_query()
            .expect("query");
        assert_eq!(
            get_q(&q, "commercial_item_acquisition_procedures").as_deref(),
            Some("A|E")
        );
    }
}
