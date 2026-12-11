//! IDV sub-resources: awards, child IDVs, transactions, LCATs.
//!
//! Awards take [`ListIdvAwardsOptions`], child IDVs [`ListIdvChildIdvsOptions`], transactions [`ListTransactionsOptions`], and LCATs [`LcatSubresourceOptions`](crate::LcatSubresourceOptions).

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{apply_extra, Query};
use crate::models::{AwardTransaction, ContractRecord, IDVRecord, LcatRecord};
use crate::pagination::{paged, Page, PageStream};
use crate::params::{Comma, Pipe};
use crate::resources::agencies::urlencoding;
use crate::resources::award_filters::award_list_options;
use crate::resources::contracts::ListTransactionsOptions;
use crate::resources::lcats::LcatSubresourceOptions;
use serde::de::DeserializeOwned;

award_list_options!(
    contract,
    /// Options for [`Client::list_idv_awards`] and [`Client::iterate_idv_awards`]: the awards (task and delivery orders) under one IDV, filtered like [`Client::list_contracts`].
    ///
    /// The route is keyset-paginated, so it pages with `cursor`, never `page`.
    ListIdvAwardsOptions,
    SHAPE_CONTRACTS_MINIMAL {
        /// Ask for an exact `count` instead of the estimate the API reports past 1,000 matches; it costs the server a full count.
        #[builder(default)]
        exact: bool,
    }
);

impl ListIdvAwardsOptions {
    pub(crate) fn to_query(&self) -> Result<Query> {
        let mut q = Query::default();
        self.push_award_params(&mut q);
        if self.exact {
            q.push(("exact".into(), "true".into()));
        }
        apply_extra(&mut q, &self.extra)?;
        Ok(q)
    }
}

award_list_options!(
    idv,
    /// Options for [`Client::list_idv_child_idvs`] and [`Client::iterate_idv_child_idvs`]: the IDVs nested under one IDV, filtered like [`Client::list_idvs`].
    ///
    /// The route is keyset-paginated, so it pages with `cursor`, never `page`.
    ListIdvChildIdvsOptions,
    SHAPE_IDVS_MINIMAL {
        /// Ask for an exact `count` instead of the estimate the API reports past 1,000 matches; it costs the server a full count.
        #[builder(default)]
        exact: bool,
    }
);

impl ListIdvChildIdvsOptions {
    pub(crate) fn to_query(&self) -> Result<Query> {
        let mut q = Query::default();
        self.push_award_params(&mut q);
        if self.exact {
            q.push(("exact".into(), "true".into()));
        }
        apply_extra(&mut q, &self.extra)?;
        Ok(q)
    }
}

paged!(cursor: ListIdvAwardsOptions, ListIdvChildIdvsOptions);

impl Client {
    /// `GET /api/idvs/{key}/awards/` — task-order awards under a parent IDV.
    pub async fn list_idv_awards(
        &self,
        key: &str,
        opts: ListIdvAwardsOptions,
    ) -> Result<Page<ContractRecord>> {
        list_idv_child(self, key, "awards", opts.to_query()?).await
    }

    /// Stream every task-order award under `key`.
    pub fn iterate_idv_awards(
        &self,
        key: &str,
        opts: ListIdvAwardsOptions,
    ) -> PageStream<ContractRecord> {
        let key = key.to_string();
        PageStream::over(self, opts, move |client, next| {
            let key = key.clone();
            async move { client.list_idv_awards(&key, next).await }
        })
    }

    /// `GET /api/idvs/{key}/idvs/` — child IDVs nested under a parent IDV.
    pub async fn list_idv_child_idvs(
        &self,
        key: &str,
        opts: ListIdvChildIdvsOptions,
    ) -> Result<Page<IDVRecord>> {
        list_idv_child(self, key, "idvs", opts.to_query()?).await
    }

    /// Stream every child IDV under `key`.
    pub fn iterate_idv_child_idvs(
        &self,
        key: &str,
        opts: ListIdvChildIdvsOptions,
    ) -> PageStream<IDVRecord> {
        let key = key.to_string();
        PageStream::over(self, opts, move |client, next| {
            let key = key.clone();
            async move { client.list_idv_child_idvs(&key, next).await }
        })
    }

    /// `GET /api/idvs/{key}/transactions/` — the actions on one IDV, latest first, each with its `action_type` as `{code, description}`. The route takes only `page` and `limit`.
    pub async fn list_idv_transactions(
        &self,
        key: &str,
        opts: ListTransactionsOptions,
    ) -> Result<Page<AwardTransaction>> {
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
    ) -> PageStream<AwardTransaction> {
        let key = key.to_string();
        PageStream::over(self, opts, move |client, next| {
            let key = key.clone();
            async move { client.list_idv_transactions(&key, next).await }
        })
    }

    /// `GET /api/idvs/{key}/lcats/` — Labor Categories (LCATs) under an IDV.
    pub async fn list_idv_lcats(
        &self,
        key: &str,
        opts: LcatSubresourceOptions,
    ) -> Result<Page<LcatRecord>> {
        list_idv_subresource(self, key, "lcats", opts).await
    }

    /// Stream every LCAT under `key`.
    pub fn iterate_idv_lcats(
        &self,
        key: &str,
        opts: LcatSubresourceOptions,
    ) -> PageStream<LcatRecord> {
        iterate_idv_subresource(self, key.to_string(), "lcats", opts)
    }
}

async fn list_idv_subresource<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    key: &str,
    segment: &str,
    opts: LcatSubresourceOptions,
) -> Result<Page<T>> {
    list_idv_child(client, key, segment, opts.to_query()?).await
}

async fn list_idv_child<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    key: &str,
    segment: &str,
    q: Query,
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
    opts: LcatSubresourceOptions,
) -> PageStream<T> {
    PageStream::over(client, opts, move |client, next| {
        let key = key.clone();
        async move { list_idv_subresource(&client, &key, segment, next).await }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
            .list_idv_lcats("", LcatSubresourceOptions::default())
            .await
            .expect_err("must error");
        match err {
            Error::Validation { message, .. } => assert!(message.contains("key")),
            other => panic!("expected Validation, got {other:?}"),
        }
    }
}
