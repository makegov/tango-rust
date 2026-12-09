//! Subgrants: subawards reported under financial-assistance awards.
//!
//! `GET /api/assistance/subgrants/` and its detail, the per-award lists under `/api/assistance/{group}/{key}/subgrants/`, and the per-subgrantee list under `/api/entities/{uei}/subgrants/`.
//! Every route answers 404 until the API enables subgrants for the deployment, and the lists answer 400 to a query param outside [`ListSubgrantsOptions`] (there is no `search`).

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, push_opt, push_opt_bool, push_page, push_shaping, shape_options, Query,
    DEFAULT_LIMIT,
};
use crate::models::SubgrantRecord;
use crate::pagination::{paged, Page, PageStream};
use crate::params::{Comma, Pipe};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use std::collections::BTreeMap;

/// Options for every subgrant list: [`Client::list_subgrants`], the per-award lists such as [`Client::list_assistance_grant_subgrants`], and [`Client::list_entity_subgrants`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListSubgrantsOptions {
    /// 1-based page number.
    #[builder(into)]
    pub page: Option<u32>,
    /// Page size; the API caps it at 100.
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Comma-separated field selector.
    /// Unset sends [`SHAPE_SUBGRANTS_MINIMAL`](crate::SHAPE_SUBGRANTS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    /// Case-insensitive match on the prime award's assistance listings, e.g. `12.300`.
    #[builder(into)]
    pub assistance_listing: Option<String>,
    /// The prime award's key.
    #[builder(into)]
    pub award_key: Option<String>,
    /// The prime award's FAIN (case-insensitive exact match).
    #[builder(into)]
    pub fain: Option<String>,
    /// `fiscal_year` filter.
    #[builder(into)]
    pub fiscal_year: Option<String>,
    /// Lower bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_gte: Option<String>,
    /// Upper bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_lte: Option<String>,
    /// `Some(true)` includes retired reports, which the lists leave out by default.
    pub include_retired: Option<bool>,
    /// Subgrant report UUIDs; OR several with `|`.
    #[builder(into)]
    pub key: Option<Pipe>,
    /// The prime award's group: `grant`, `loan`, `direct_payment`, or `other`; OR several with `|`.
    #[builder(into)]
    pub prime_assistance_group: Option<Pipe>,
    /// Prime recipient UEI.
    #[builder(into)]
    pub prime_uei: Option<String>,
    /// Recipient name, at least 2 characters.
    #[builder(into)]
    pub recipient: Option<Pipe>,
    /// Subgrantee UEI.
    #[builder(into)]
    pub sub_uei: Option<String>,
    /// `last_modified_date` or `-last_modified_date`.
    #[builder(into)]
    pub ordering: Option<Comma>,

    /// Escape hatch for filter keys not yet first-classed on this struct. The API answers an unknown key with a 400.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

impl ListSubgrantsOptions {
    pub(crate) fn to_query(&self) -> Result<Query> {
        let mut q = Query::default();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_SUBGRANTS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(
            &mut q,
            "assistance_listing",
            self.assistance_listing.as_deref(),
        );
        push_opt(&mut q, "award_key", self.award_key.as_deref());
        push_opt(&mut q, "fain", self.fain.as_deref());
        push_opt(&mut q, "fiscal_year", self.fiscal_year.as_deref());
        push_opt(&mut q, "fiscal_year_gte", self.fiscal_year_gte.as_deref());
        push_opt(&mut q, "fiscal_year_lte", self.fiscal_year_lte.as_deref());
        push_opt_bool(&mut q, "include_retired", self.include_retired);
        push_opt(&mut q, "key", self.key.as_deref());
        push_opt(
            &mut q,
            "prime_assistance_group",
            self.prime_assistance_group.as_deref(),
        );
        push_opt(&mut q, "prime_uei", self.prime_uei.as_deref());
        push_opt(&mut q, "recipient", self.recipient.as_deref());
        push_opt(&mut q, "sub_uei", self.sub_uei.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra)?;
        Ok(q)
    }
}

shape_options!(
    /// Options for [`Client::get_subgrant`].
    GetSubgrantOptions
);

paged!(page: ListSubgrantsOptions);

impl Client {
    async fn list_subgrants_at(
        &self,
        path: Result<String>,
        opts: ListSubgrantsOptions,
    ) -> Result<Page<SubgrantRecord>> {
        self.get_page(&path?, &opts.to_query()?).await
    }

    fn iterate_subgrants_at(
        &self,
        path: Result<String>,
        opts: ListSubgrantsOptions,
    ) -> PageStream<SubgrantRecord> {
        match path {
            Ok(path) => PageStream::over(self, opts, move |client, next| {
                let path = path.clone();
                async move { client.get_page(&path, &next.to_query()?).await }
            }),
            Err(err) => PageStream::failed(self, err),
        }
    }

    /// `GET /api/assistance/subgrants/` — one page of subgrants across every assistance award.
    pub async fn list_subgrants(&self, opts: ListSubgrantsOptions) -> Result<Page<SubgrantRecord>> {
        self.list_subgrants_at(Ok("/api/assistance/subgrants/".into()), opts)
            .await
    }

    /// Stream every subgrant matching `opts`, following the server's `page`.
    pub fn iterate_subgrants(&self, opts: ListSubgrantsOptions) -> PageStream<SubgrantRecord> {
        self.iterate_subgrants_at(Ok("/api/assistance/subgrants/".into()), opts)
    }

    /// `GET /api/assistance/subgrants/{key}/` — one subgrant report by its UUID; a retired report resolves too.
    ///
    /// Sends [`SHAPE_SUBGRANTS_MINIMAL`](crate::SHAPE_SUBGRANTS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_subgrant(
        &self,
        key: &str,
        opts: Option<GetSubgrantOptions>,
    ) -> Result<SubgrantRecord> {
        if key.is_empty() {
            return Err(Error::Validation {
                message: "get_subgrant: key is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_SUBGRANTS_MINIMAL));
        let path = format!("/api/assistance/subgrants/{}/", urlencoding(key));
        self.get_json::<SubgrantRecord>(&path, &q).await
    }

    /// `GET /api/assistance/grants/{key}/subgrants/` — subgrants reported under one grant award; a retired award key still resolves.
    pub async fn list_assistance_grant_subgrants(
        &self,
        key: &str,
        opts: ListSubgrantsOptions,
    ) -> Result<Page<SubgrantRecord>> {
        self.list_subgrants_at(
            award_subgrants_path("list_assistance_grant_subgrants", "grants", key),
            opts,
        )
        .await
    }

    /// Stream every subgrant under one grant award, following the server's `page`.
    pub fn iterate_assistance_grant_subgrants(
        &self,
        key: &str,
        opts: ListSubgrantsOptions,
    ) -> PageStream<SubgrantRecord> {
        self.iterate_subgrants_at(
            award_subgrants_path("iterate_assistance_grant_subgrants", "grants", key),
            opts,
        )
    }

    /// `GET /api/assistance/loans/{key}/subgrants/` — subgrants reported under one loan award; a retired award key still resolves.
    pub async fn list_assistance_loan_subgrants(
        &self,
        key: &str,
        opts: ListSubgrantsOptions,
    ) -> Result<Page<SubgrantRecord>> {
        self.list_subgrants_at(
            award_subgrants_path("list_assistance_loan_subgrants", "loans", key),
            opts,
        )
        .await
    }

    /// Stream every subgrant under one loan award, following the server's `page`.
    pub fn iterate_assistance_loan_subgrants(
        &self,
        key: &str,
        opts: ListSubgrantsOptions,
    ) -> PageStream<SubgrantRecord> {
        self.iterate_subgrants_at(
            award_subgrants_path("iterate_assistance_loan_subgrants", "loans", key),
            opts,
        )
    }

    /// `GET /api/assistance/direct_payments/{key}/subgrants/` — subgrants reported under one direct-payment award; a retired award key still resolves.
    pub async fn list_assistance_direct_payment_subgrants(
        &self,
        key: &str,
        opts: ListSubgrantsOptions,
    ) -> Result<Page<SubgrantRecord>> {
        self.list_subgrants_at(
            award_subgrants_path(
                "list_assistance_direct_payment_subgrants",
                "direct_payments",
                key,
            ),
            opts,
        )
        .await
    }

    /// Stream every subgrant under one direct-payment award, following the server's `page`.
    pub fn iterate_assistance_direct_payment_subgrants(
        &self,
        key: &str,
        opts: ListSubgrantsOptions,
    ) -> PageStream<SubgrantRecord> {
        self.iterate_subgrants_at(
            award_subgrants_path(
                "iterate_assistance_direct_payment_subgrants",
                "direct_payments",
                key,
            ),
            opts,
        )
    }

    /// `GET /api/assistance/other/{key}/subgrants/` — subgrants reported under one other-assistance award; a retired award key still resolves.
    pub async fn list_assistance_other_subgrants(
        &self,
        key: &str,
        opts: ListSubgrantsOptions,
    ) -> Result<Page<SubgrantRecord>> {
        self.list_subgrants_at(
            award_subgrants_path("list_assistance_other_subgrants", "other", key),
            opts,
        )
        .await
    }

    /// Stream every subgrant under one other-assistance award, following the server's `page`.
    pub fn iterate_assistance_other_subgrants(
        &self,
        key: &str,
        opts: ListSubgrantsOptions,
    ) -> PageStream<SubgrantRecord> {
        self.iterate_subgrants_at(
            award_subgrants_path("iterate_assistance_other_subgrants", "other", key),
            opts,
        )
    }

    /// `GET /api/entities/{uei}/subgrants/` — subgrants where `uei` is the subgrantee.
    pub async fn list_entity_subgrants(
        &self,
        uei: &str,
        opts: ListSubgrantsOptions,
    ) -> Result<Page<SubgrantRecord>> {
        self.list_subgrants_at(entity_subgrants_path("list_entity_subgrants", uei), opts)
            .await
    }

    /// Stream every subgrant where `uei` is the subgrantee, following the server's `page`.
    pub fn iterate_entity_subgrants(
        &self,
        uei: &str,
        opts: ListSubgrantsOptions,
    ) -> PageStream<SubgrantRecord> {
        self.iterate_subgrants_at(entity_subgrants_path("iterate_entity_subgrants", uei), opts)
    }
}

/// The award's subgrants path, or the error naming `method` when `key` is empty.
fn award_subgrants_path(method: &str, group: &str, key: &str) -> Result<String> {
    required(method, "key", key)?;
    Ok(format!(
        "/api/assistance/{group}/{}/subgrants/",
        urlencoding(key)
    ))
}

/// The subgrantee's subgrants path, or the error naming `method` when `uei` is empty.
fn entity_subgrants_path(method: &str, uei: &str) -> Result<String> {
    required(method, "uei", uei)?;
    Ok(format!("/api/entities/{}/subgrants/", urlencoding(uei)))
}

fn required(method: &str, arg: &str, value: &str) -> Result<()> {
    if value.is_empty() {
        return Err(Error::Validation {
            message: format!("{method}: {arg} is required"),
            response: None,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::TryStreamExt;

    #[test]
    fn unset_options_send_only_the_defaults() {
        let q = ListSubgrantsOptions::default().to_query().expect("query");
        assert_eq!(q.default_shape(), Some(crate::SHAPE_SUBGRANTS_MINIMAL));
        assert_eq!(q, vec![("limit".to_string(), "25".to_string())]);
    }

    #[tokio::test]
    async fn empty_keys_are_validation_errors_naming_the_method() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client
            .list_assistance_loan_subgrants("", ListSubgrantsOptions::default())
            .await
            .expect_err("must error");
        assert!(
            matches!(&err, Error::Validation { message, .. } if message.contains("list_assistance_loan_subgrants")),
            "{err:?}"
        );
        let err = client
            .list_entity_subgrants("", ListSubgrantsOptions::default())
            .await
            .expect_err("must error");
        assert!(
            matches!(&err, Error::Validation { message, .. } if message == "list_entity_subgrants: uei is required"),
            "{err:?}"
        );
        let mut stream = client.iterate_entity_subgrants("", ListSubgrantsOptions::default());
        let err = stream.try_next().await.expect_err("must error");
        assert!(
            matches!(&err, Error::Validation { message, .. } if message == "iterate_entity_subgrants: uei is required"),
            "{err:?}"
        );
        assert!(stream.try_next().await.expect("ended").is_none());
        assert!(matches!(
            client.get_subgrant("", None).await,
            Err(Error::Validation { .. })
        ));
    }
}
