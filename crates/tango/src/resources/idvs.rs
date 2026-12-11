//! `GET /api/idvs/` — list and stream Indefinite Delivery Vehicle records.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{apply_extra, push_opt, shape_options, Query};
use crate::models::IDVRecord;
use crate::pagination::{paged, Page, PageStream};
use crate::params::{Comma, Pipe};
use crate::resources::agencies::urlencoding;
use crate::resources::award_filters::award_list_options;

award_list_options!(
    idv,
    /// Options for [`Client::list_idvs`] and [`Client::iterate_idvs`].
    ///
    /// Mirrors the Go SDK's `ListIDVsOptions`. All filters are sent as query
    /// parameters; empty/None values are omitted.
    #[allow(clippy::upper_case_acronyms)]
    ListIDVsOptions,
    SHAPE_IDVS_MINIMAL {
    /// Ask for an exact `count` instead of the estimate the API reports past 1,000 matches; it costs the server a full count.
    #[builder(default)]
    exact: bool,
    /// Solicitation identifier filter.
    #[builder(into)]
    solicitation_identifier: Option<Pipe>,
    }
);

impl ListIDVsOptions {
    pub(crate) fn to_query(&self) -> Result<Query> {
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
        apply_extra(&mut q, &self.extra)?;
        Ok(q)
    }
}

shape_options!(
    /// Options for [`Client::get_idv`].
    #[allow(clippy::upper_case_acronyms)]
    GetIDVOptions
);

paged!(cursor: ListIDVsOptions);

impl Client {
    /// `GET /api/idvs/` — one page of Indefinite Delivery Vehicle records.
    pub async fn list_idvs(&self, opts: ListIDVsOptions) -> Result<Page<IDVRecord>> {
        let q = opts.to_query()?;
        self.get_page("/api/idvs/", &q).await
    }

    /// `GET /api/idvs/{key}/` — fetch a single IDV by key.
    ///
    /// Sends [`SHAPE_IDVS_COMPREHENSIVE`](crate::SHAPE_IDVS_COMPREHENSIVE) unless `opts` names a `shape`.
    pub async fn get_idv(&self, key: &str, opts: Option<GetIDVOptions>) -> Result<IDVRecord> {
        if key.is_empty() {
            return Err(Error::Validation {
                message: "get_idv: key is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_IDVS_COMPREHENSIVE));
        let path = format!("/api/idvs/{}/", urlencoding(key));
        self.get_json::<IDVRecord>(&path, &q).await
    }

    /// Stream every IDV record matching `opts`, starting at `opts.cursor` (the first page when unset) and following the `cursor` in the server's `next` URL.
    pub fn iterate_idvs(&self, opts: ListIDVsOptions) -> PageStream<IDVRecord> {
        PageStream::over(self, opts, move |client, next| async move {
            client.list_idvs(next).await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn get_q(q: &[(String, String)], k: &str) -> Option<String> {
        q.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone())
    }

    #[test]
    fn list_idvs_all_filters_emit() {
        let opts = ListIDVsOptions::builder()
            .award_date("2024-01-01")
            .awarding_agency("9700")
            .funding_agency("9800")
            .idv_type("A")
            .naics("541512")
            .piid("W15P7T19D0001")
            .psc("D302")
            .recipient("Acme")
            .search("keyword")
            .set_aside("8A")
            .solicitation_identifier("SOL001")
            .uei("UEI12345")
            .ordering("-award_date")
            .build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "award_date").as_deref(), Some("2024-01-01"));
        assert_eq!(get_q(&q, "awarding_agency").as_deref(), Some("9700"));
        assert_eq!(get_q(&q, "funding_agency").as_deref(), Some("9800"));
        assert_eq!(get_q(&q, "idv_type").as_deref(), Some("A"));
        assert_eq!(get_q(&q, "naics").as_deref(), Some("541512"));
        assert_eq!(get_q(&q, "piid").as_deref(), Some("W15P7T19D0001"));
        assert_eq!(get_q(&q, "psc").as_deref(), Some("D302"));
        assert_eq!(get_q(&q, "recipient").as_deref(), Some("Acme"));
        assert_eq!(get_q(&q, "search").as_deref(), Some("keyword"));
        assert_eq!(get_q(&q, "set_aside").as_deref(), Some("8A"));
        assert_eq!(
            get_q(&q, "solicitation_identifier").as_deref(),
            Some("SOL001")
        );
        assert_eq!(get_q(&q, "uei").as_deref(), Some("UEI12345"));
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("-award_date"));
    }

    #[test]
    fn list_idvs_unset_options_send_only_the_defaults() {
        let opts = ListIDVsOptions::builder().build();
        let q = opts.to_query().expect("query");
        assert_eq!(q.default_shape(), Some(crate::SHAPE_IDVS_MINIMAL));
        assert_eq!(q, vec![("limit".to_string(), "25".to_string())]);
    }

    #[test]
    fn list_idvs_extra_emits() {
        let mut extra = BTreeMap::new();
        extra.insert("custom_x".to_string(), "xval".to_string());
        let opts = ListIDVsOptions::builder().extra(extra).build();
        let q = opts.to_query().expect("query");
        assert!(q.contains(&("custom_x".into(), "xval".into())));
    }

    #[test]
    fn list_idvs_sends_cursor() {
        let opts = ListIDVsOptions::builder().cursor("abc".to_string()).build();
        let q = opts.to_query().expect("query");
        assert_eq!(get_q(&q, "cursor").as_deref(), Some("abc"));
    }

    #[test]
    fn get_idv_opts_emits_shape_and_flat() {
        let opts = GetIDVOptions::builder()
            .shape("idvs(minimal)")
            .flat(true)
            .flat_lists(true)
            .build();
        let q = opts.to_query(None);
        assert!(q.contains(&("shape".into(), "idvs(minimal)".into())));
        assert!(q.contains(&("flat".into(), "true".into())));
        assert!(q.contains(&("flat_lists".into(), "true".into())));
    }

    #[tokio::test]
    async fn get_idv_empty_key_returns_validation() {
        let client = Client::builder().api_key("x").build().expect("build");
        let err = client.get_idv("", None).await.expect_err("must error");
        match err {
            Error::Validation { message, .. } => {
                assert!(message.contains("key"));
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn list_idvs_key_filter_emits() {
        let q = ListIDVsOptions::builder()
            .key("K1")
            .build()
            .to_query()
            .expect("query");
        assert_eq!(get_q(&q, "key").as_deref(), Some("K1"));
    }

    #[test]
    fn list_idvs_commercial_item_acquisition_procedures_emits() {
        let q = ListIDVsOptions::builder()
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
