//! `GET /api/idvs/` — list and stream Indefinite Delivery Vehicle records.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, deprecated_ignored_setters, push_cursor, push_opt, push_shaping, shape_options,
    Paging, DEFAULT_LIMIT,
};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use crate::Record;
use bon::Builder;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Options for [`Client::list_idvs`] and [`Client::iterate_idvs`].
///
/// Mirrors the Go SDK's `ListIDVsOptions`. All filters are sent as query
/// parameters; empty/None values are omitted.
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListIDVsOptions {
    // ----- Pagination + shape -----
    /// Not sent: the route is keyset-paginated, so a page number is ignored. Use [`cursor`](Self::cursor).
    #[deprecated(
        note = "ignored and never sent; the route is keyset-paginated. Removed in the next major version."
    )]
    #[builder(into, setters(vis = "", name = page_internal))]
    pub page: Option<u32>,
    /// Page size (server caps at 100 on most endpoints).
    /// Unset sends 25; `0` sends no `limit`, so the API applies its own default.
    #[builder(into)]
    pub limit: Option<u32>,
    /// Keyset cursor for cursor-paginated endpoints. Pass the `cursor` field
    /// from the previous [`Page`](crate::Page).
    #[builder(into)]
    pub cursor: Option<String>,
    /// Comma-separated field selector. Use a `SHAPE_*` constant or roll your own.
    /// Unset sends [`SHAPE_IDVS_MINIMAL`](crate::SHAPE_IDVS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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
    /// Ask for an exact `count`. Past 1,000 matches the API otherwise reports a query-planner estimate (see [`Page::count_type`](crate::Page::count_type)); an exact count costs a full count on the server.
    #[builder(default)]
    pub exact: bool,

    // ----- Resource filters -----
    /// Single-day `award_date` filter (ISO `YYYY-MM-DD`).
    #[builder(into)]
    pub award_date: Option<String>,
    /// Lower bound for `award_date` (inclusive).
    #[builder(into)]
    pub award_date_gte: Option<String>,
    /// Upper bound for `award_date` (inclusive).
    #[builder(into)]
    pub award_date_lte: Option<String>,
    /// Awarding agency CGAC code (e.g. `"9700"`).
    #[builder(into)]
    pub awarding_agency: Option<String>,
    /// Funding agency CGAC code.
    #[builder(into)]
    pub funding_agency: Option<String>,
    /// Lower bound for the IDV's expiration date.
    #[builder(into)]
    pub expiring_gte: Option<String>,
    /// Upper bound for the IDV's expiration date.
    #[builder(into)]
    pub expiring_lte: Option<String>,
    /// `fiscal_year` filter.
    #[builder(into)]
    pub fiscal_year: Option<String>,
    /// Lower bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_gte: Option<String>,
    /// Upper bound for `fiscal_year`.
    #[builder(into)]
    pub fiscal_year_lte: Option<String>,
    /// IDV type code (e.g. `"A"`).
    #[builder(into)]
    pub idv_type: Option<String>,
    /// Lower bound for the IDV's last date to order.
    #[builder(into)]
    pub last_date_to_order_gte: Option<String>,
    /// Upper bound for the IDV's last date to order.
    #[builder(into)]
    pub last_date_to_order_lte: Option<String>,
    /// NAICS code.
    #[builder(into)]
    pub naics: Option<String>,
    /// Server-side sort spec (prefix `-` for descending).
    #[builder(into)]
    pub ordering: Option<String>,
    /// Procurement Instrument Identifier filter.
    #[builder(into)]
    pub piid: Option<String>,
    /// Lower bound for period-of-performance start date.
    #[builder(into)]
    pub pop_start_date_gte: Option<String>,
    /// Upper bound for period-of-performance start date.
    #[builder(into)]
    pub pop_start_date_lte: Option<String>,
    /// PSC code.
    #[builder(into)]
    pub psc: Option<String>,
    /// Recipient name filter.
    #[builder(into)]
    pub recipient: Option<String>,
    /// Free-text search filter.
    #[builder(into)]
    pub search: Option<String>,
    /// Set-aside filter.
    #[builder(into)]
    pub set_aside: Option<String>,
    /// Solicitation identifier filter.
    #[builder(into)]
    pub solicitation_identifier: Option<String>,
    /// Recipient UEI filter. Several UEIs joined by `|` match awards to any of them, up to 500 (Tango API 5.11.0).
    #[builder(into)]
    pub uei: Option<String>,
    /// FPDS commercial item acquisition procedures code (Tango API 5.10.0), case-insensitive: `A` (commercial products/services), `B` (products or services pursuant to FAR 12.102(f)), `C` (services pursuant to FAR 12.102(g)), `D` (commercial procedures not used) or `E` (DoD Section 803 Commercial Solutions Opening). OR several with `|`, e.g. `A|E`; an unknown or multi-character code matches nothing. The API does not offer it on OTAs or OT IDVs.
    #[builder(into)]
    pub commercial_item_acquisition_procedures: Option<String>,

    /// Filter by Tango award key (the detail-endpoint identifier). Supports multi-value OR via `|`.
    #[builder(into)]
    pub key: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListIDVsOptionsBuilder, list_i_d_vs_options_builder::SetPage, Page, page / maybe_page => page_internal / maybe_page_internal, impl Into<u32>, "ignored and never sent: the route is keyset-paginated. Removed in the next major version.");

impl ListIDVsOptions {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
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
            Some(crate::SHAPE_IDVS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        if self.exact {
            q.push(("exact".into(), "true".into()));
        }

        push_opt(&mut q, "award_date", self.award_date.as_deref());
        push_opt(&mut q, "award_date_gte", self.award_date_gte.as_deref());
        push_opt(&mut q, "award_date_lte", self.award_date_lte.as_deref());
        push_opt(&mut q, "awarding_agency", self.awarding_agency.as_deref());
        push_opt(&mut q, "funding_agency", self.funding_agency.as_deref());
        push_opt(&mut q, "expiring_gte", self.expiring_gte.as_deref());
        push_opt(&mut q, "expiring_lte", self.expiring_lte.as_deref());
        push_opt(&mut q, "fiscal_year", self.fiscal_year.as_deref());
        push_opt(&mut q, "fiscal_year_gte", self.fiscal_year_gte.as_deref());
        push_opt(&mut q, "fiscal_year_lte", self.fiscal_year_lte.as_deref());
        push_opt(&mut q, "idv_type", self.idv_type.as_deref());
        push_opt(
            &mut q,
            "last_date_to_order_gte",
            self.last_date_to_order_gte.as_deref(),
        );
        push_opt(
            &mut q,
            "last_date_to_order_lte",
            self.last_date_to_order_lte.as_deref(),
        );
        push_opt(&mut q, "naics", self.naics.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        push_opt(&mut q, "piid", self.piid.as_deref());
        push_opt(&mut q, "key", self.key.as_deref());
        push_opt(
            &mut q,
            "pop_start_date_gte",
            self.pop_start_date_gte.as_deref(),
        );
        push_opt(
            &mut q,
            "pop_start_date_lte",
            self.pop_start_date_lte.as_deref(),
        );
        push_opt(&mut q, "psc", self.psc.as_deref());
        push_opt(&mut q, "recipient", self.recipient.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "set_aside", self.set_aside.as_deref());
        push_opt(
            &mut q,
            "solicitation_identifier",
            self.solicitation_identifier.as_deref(),
        );
        push_opt(&mut q, "uei", self.uei.as_deref());
        push_opt(
            &mut q,
            "commercial_item_acquisition_procedures",
            self.commercial_item_acquisition_procedures.as_deref(),
        );

        apply_extra(&mut q, &self.extra);
        q
    }
}

shape_options!(
    /// Options for [`Client::get_idv`].
    #[allow(clippy::upper_case_acronyms)]
    GetIDVOptions
);

impl Client {
    /// `GET /api/idvs/` — one page of Indefinite Delivery Vehicle records.
    pub async fn list_idvs(&self, opts: ListIDVsOptions) -> Result<Page<Record>> {
        let q = opts.to_query();
        self.get_page("/api/idvs/", &q).await
    }

    /// `GET /api/idvs/{key}/` — fetch a single IDV by key.
    ///
    /// Returns a free-form [`Record`]; deserialize into your own struct via
    /// `serde_json::from_value(Value::Object(record))` if you need typed fields.
    ///
    /// Sends [`SHAPE_IDVS_COMPREHENSIVE`](crate::SHAPE_IDVS_COMPREHENSIVE) unless `opts` names a `shape`.
    pub async fn get_idv(&self, key: &str, opts: Option<GetIDVOptions>) -> Result<Record> {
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
        self.get_json::<Record>(&path, &q).await
    }

    /// Stream every IDV record matching `opts`. The stream follows `?cursor=`
    /// (or `?page=` fallback) on the server's `next` URL.
    pub fn iterate_idvs(&self, opts: ListIDVsOptions) -> PageStream<Record> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<Record> = Box::new(move |client, _page, cursor| {
            let mut next = (*opts).clone();
            next.cursor = cursor;
            Box::pin(async move { client.list_idvs(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let q = opts.to_query();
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
        let q = opts.to_query();
        assert_eq!(
            q,
            vec![
                ("limit".to_string(), "25".to_string()),
                ("shape".to_string(), crate::SHAPE_IDVS_MINIMAL.to_string())
            ]
        );
    }

    #[test]
    fn list_idvs_extra_emits() {
        let mut extra = BTreeMap::new();
        extra.insert("custom_x".to_string(), "xval".to_string());
        let opts = ListIDVsOptions::builder().extra(extra).build();
        let q = opts.to_query();
        assert!(q.contains(&("custom_x".into(), "xval".into())));
    }

    #[test]
    #[allow(deprecated)]
    fn list_idvs_cursor_is_sent_and_page_is_not() {
        let opts = ListIDVsOptions::builder()
            .page(3u32)
            .cursor("abc".to_string())
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "cursor").as_deref(), Some("abc"));
        assert_eq!(get_q(&q, "page"), None);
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
        let q = ListIDVsOptions::builder().key("K1").build().to_query();
        assert_eq!(get_q(&q, "key").as_deref(), Some("K1"));
    }

    #[test]
    fn list_idvs_commercial_item_acquisition_procedures_emits() {
        let q = ListIDVsOptions::builder()
            .commercial_item_acquisition_procedures("A|E")
            .build()
            .to_query();
        assert_eq!(
            get_q(&q, "commercial_item_acquisition_procedures").as_deref(),
            Some("A|E")
        );
    }
}
