//! `GET /api/sbir/` — SBIR/STTR topics and DoD DSIP solicitation cycles.
//!
//! `activity` (open/closed) is derived at query time from the close or end date; there is no stored flag.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, deprecated_ignored_setters, push_opt, push_opt_bool, push_page, push_shaping,
    shape_options, Paging, DEFAULT_LIMIT,
};
use crate::models::{SbirSolicitationRecord, SbirTopicRecord};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Options for [`Client::list_sbir_topics`] and [`Client::iterate_sbir_topics`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListSbirTopicsOptions {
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
    /// Comma-separated field selector. Use [`SHAPE_SBIR_TOPICS_MINIMAL`](crate::SHAPE_SBIR_TOPICS_MINIMAL) or roll your own.
    /// Unset sends [`SHAPE_SBIR_TOPICS_MINIMAL`](crate::SHAPE_SBIR_TOPICS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    /// Whether the topic is accepting proposals today: `open`, `closed`, or `unknown` (no close date and no parent solicitation to inherit one from).
    #[builder(into)]
    pub activity: Option<String>,
    /// Agency name, abbreviation or code (e.g. `HHS`), matched against the topic's resolved organization and rolled up the hierarchy, so `HHS` includes NIH topics. OR several with `|`. A token that does not resolve falls back to a partial, case-insensitive match on the raw agency text.
    #[builder(into)]
    pub agency: Option<String>,
    /// Topic number.
    #[builder(into)]
    pub topic_number: Option<String>,
    /// Exact DoD DSIP cycle name, e.g. `DOD_SBIR_2026_P1_CBZ` (Tango API 5.3.1). Only topics fed from DSIP carry one.
    #[builder(into)]
    pub cycle_name: Option<String>,
    /// Parent solicitation number.
    #[builder(into)]
    pub solicitation_number: Option<String>,
    /// Solicitation year.
    #[builder(into)]
    pub year: Option<String>,
    /// Document source.
    #[builder(into)]
    pub doc_source: Option<String>,
    /// Close date on or after (`YYYY-MM-DD`).
    #[builder(into)]
    pub close_date_after: Option<String>,
    /// Close date on or before (`YYYY-MM-DD`).
    #[builder(into)]
    pub close_date_before: Option<String>,
    /// Open date on or after (`YYYY-MM-DD`).
    #[builder(into)]
    pub open_date_after: Option<String>,
    /// Open date on or before (`YYYY-MM-DD`).
    #[builder(into)]
    pub open_date_before: Option<String>,
    /// Release date on or after (`YYYY-MM-DD`).
    #[builder(into)]
    pub release_date_after: Option<String>,
    /// Release date on or before (`YYYY-MM-DD`).
    #[builder(into)]
    pub release_date_before: Option<String>,
    /// Case-insensitive substring match across title, description, and topic number.
    #[builder(into)]
    pub search: Option<String>,
    /// One of `activity`, `close_date`, `open_date`, `release_date`, `year`, `modified`, each optionally `-` prefixed.
    #[builder(into)]
    pub ordering: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListSbirTopicsOptionsBuilder, list_sbir_topics_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListSbirTopicsOptions {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_SBIR_TOPICS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "activity", self.activity.as_deref());
        push_opt(&mut q, "agency", self.agency.as_deref());
        push_opt(&mut q, "topic_number", self.topic_number.as_deref());
        push_opt(&mut q, "cycle_name", self.cycle_name.as_deref());
        push_opt(
            &mut q,
            "solicitation_number",
            self.solicitation_number.as_deref(),
        );
        push_opt(&mut q, "year", self.year.as_deref());
        push_opt(&mut q, "doc_source", self.doc_source.as_deref());
        push_opt(&mut q, "close_date_after", self.close_date_after.as_deref());
        push_opt(
            &mut q,
            "close_date_before",
            self.close_date_before.as_deref(),
        );
        push_opt(&mut q, "open_date_after", self.open_date_after.as_deref());
        push_opt(&mut q, "open_date_before", self.open_date_before.as_deref());
        push_opt(
            &mut q,
            "release_date_after",
            self.release_date_after.as_deref(),
        );
        push_opt(
            &mut q,
            "release_date_before",
            self.release_date_before.as_deref(),
        );
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

/// Options for [`Client::list_sbir_solicitations`] and [`Client::iterate_sbir_solicitations`].
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListSbirSolicitationsOptions {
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
    /// Comma-separated field selector. Use [`SHAPE_SBIR_SOLICITATIONS_MINIMAL`](crate::SHAPE_SBIR_SOLICITATIONS_MINIMAL) or roll your own.
    /// Unset sends [`SHAPE_SBIR_SOLICITATIONS_MINIMAL`](crate::SHAPE_SBIR_SOLICITATIONS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    /// Whether the cycle is open today: `open` or `closed`.
    #[builder(into)]
    pub activity: Option<String>,
    /// Program (`SBIR` or `STTR`).
    #[builder(into)]
    pub program: Option<String>,
    /// Solicitation number.
    #[builder(into)]
    pub solicitation_number: Option<String>,
    /// Cycle name.
    #[builder(into)]
    pub cycle_name: Option<String>,
    /// Raw feed status.
    #[builder(into)]
    pub solicitation_status: Option<String>,
    /// Out-of-cycle solicitation flag. `Some(false)` reaches the server as a filter value.
    pub out_of_cycle: Option<bool>,
    /// Solicitation year.
    #[builder(into)]
    pub year: Option<String>,
    /// Cycle start date on or after (`YYYY-MM-DD`).
    #[builder(into)]
    pub start_date_after: Option<String>,
    /// Cycle start date on or before (`YYYY-MM-DD`).
    #[builder(into)]
    pub start_date_before: Option<String>,
    /// Cycle end date on or after (`YYYY-MM-DD`).
    #[builder(into)]
    pub end_date_after: Option<String>,
    /// Cycle end date on or before (`YYYY-MM-DD`).
    #[builder(into)]
    pub end_date_before: Option<String>,
    /// Case-insensitive substring match across title and solicitation number.
    #[builder(into)]
    pub search: Option<String>,
    /// One of `activity`, `start_date`, `end_date`, `year`, `modified`, each optionally `-` prefixed.
    #[builder(into)]
    pub ordering: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListSbirSolicitationsOptionsBuilder, list_sbir_solicitations_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListSbirSolicitationsOptions {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_SBIR_SOLICITATIONS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "activity", self.activity.as_deref());
        push_opt(&mut q, "program", self.program.as_deref());
        push_opt(
            &mut q,
            "solicitation_number",
            self.solicitation_number.as_deref(),
        );
        push_opt(&mut q, "cycle_name", self.cycle_name.as_deref());
        push_opt(
            &mut q,
            "solicitation_status",
            self.solicitation_status.as_deref(),
        );
        push_opt_bool(&mut q, "out_of_cycle", self.out_of_cycle);
        push_opt(&mut q, "year", self.year.as_deref());
        push_opt(&mut q, "start_date_after", self.start_date_after.as_deref());
        push_opt(
            &mut q,
            "start_date_before",
            self.start_date_before.as_deref(),
        );
        push_opt(&mut q, "end_date_after", self.end_date_after.as_deref());
        push_opt(&mut q, "end_date_before", self.end_date_before.as_deref());
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

shape_options!(
    /// Options for [`Client::get_sbir_topic`], [`Client::get_sbir_solicitation`].
    GetSbirOptions
);

impl Client {
    /// `GET /api/sbir/topics/` — one page of SBIR/STTR topic records.
    pub async fn list_sbir_topics(
        &self,
        opts: ListSbirTopicsOptions,
    ) -> Result<Page<SbirTopicRecord>> {
        let q = opts.to_query();
        self.get_page("/api/sbir/topics/", &q).await
    }

    /// `GET /api/sbir/topics/{topic_id}/` — a single SBIR/STTR topic.
    ///
    /// Sends [`SHAPE_SBIR_TOPICS_MINIMAL`](crate::SHAPE_SBIR_TOPICS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_sbir_topic(
        &self,
        topic_id: &str,
        opts: Option<GetSbirOptions>,
    ) -> Result<SbirTopicRecord> {
        if topic_id.is_empty() {
            return Err(Error::Validation {
                message: "get_sbir_topic: topic_id is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_SBIR_TOPICS_MINIMAL));
        let path = format!("/api/sbir/topics/{}/", urlencoding(topic_id));
        self.get_json::<SbirTopicRecord>(&path, &q).await
    }

    /// Stream every SBIR/STTR topic matching `opts`.
    pub fn iterate_sbir_topics(&self, opts: ListSbirTopicsOptions) -> PageStream<SbirTopicRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<SbirTopicRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_sbir_topics(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }

    /// `GET /api/sbir/solicitations/` — one page of DoD DSIP solicitation cycle records.
    pub async fn list_sbir_solicitations(
        &self,
        opts: ListSbirSolicitationsOptions,
    ) -> Result<Page<SbirSolicitationRecord>> {
        let q = opts.to_query();
        self.get_page("/api/sbir/solicitations/", &q).await
    }

    /// `GET /api/sbir/solicitations/{solicitation_id}/` — a single DoD DSIP solicitation cycle.
    ///
    /// Sends [`SHAPE_SBIR_SOLICITATIONS_MINIMAL`](crate::SHAPE_SBIR_SOLICITATIONS_MINIMAL) unless `opts` names a `shape`.
    pub async fn get_sbir_solicitation(
        &self,
        solicitation_id: &str,
        opts: Option<GetSbirOptions>,
    ) -> Result<SbirSolicitationRecord> {
        if solicitation_id.is_empty() {
            return Err(Error::Validation {
                message: "get_sbir_solicitation: solicitation_id is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_SBIR_SOLICITATIONS_MINIMAL));
        let path = format!("/api/sbir/solicitations/{}/", urlencoding(solicitation_id));
        self.get_json::<SbirSolicitationRecord>(&path, &q).await
    }

    /// Stream every DoD DSIP solicitation cycle matching `opts`.
    pub fn iterate_sbir_solicitations(
        &self,
        opts: ListSbirSolicitationsOptions,
    ) -> PageStream<SbirSolicitationRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<SbirSolicitationRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_sbir_solicitations(next).await })
        });
        PageStream::new(self.clone(), fetch, Paging::Page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_q(q: &[(String, String)], k: &str) -> Option<String> {
        q.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone())
    }

    #[test]
    fn list_sbir_topics_all_filters_emit() {
        let opts = ListSbirTopicsOptions::builder()
            .activity("v-activity")
            .agency("v-agency")
            .topic_number("v-topic_number")
            .solicitation_number("v-solicitation_number")
            .year("v-year")
            .doc_source("v-doc_source")
            .close_date_after("v-close_date_after")
            .close_date_before("v-close_date_before")
            .open_date_after("v-open_date_after")
            .open_date_before("v-open_date_before")
            .release_date_after("v-release_date_after")
            .release_date_before("v-release_date_before")
            .search("v-search")
            .ordering("v-ordering")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "activity").as_deref(), Some("v-activity"));
        assert_eq!(get_q(&q, "agency").as_deref(), Some("v-agency"));
        assert_eq!(get_q(&q, "topic_number").as_deref(), Some("v-topic_number"));
        assert_eq!(
            get_q(&q, "solicitation_number").as_deref(),
            Some("v-solicitation_number")
        );
        assert_eq!(get_q(&q, "year").as_deref(), Some("v-year"));
        assert_eq!(get_q(&q, "doc_source").as_deref(), Some("v-doc_source"));
        assert_eq!(
            get_q(&q, "close_date_after").as_deref(),
            Some("v-close_date_after")
        );
        assert_eq!(
            get_q(&q, "close_date_before").as_deref(),
            Some("v-close_date_before")
        );
        assert_eq!(
            get_q(&q, "open_date_after").as_deref(),
            Some("v-open_date_after")
        );
        assert_eq!(
            get_q(&q, "open_date_before").as_deref(),
            Some("v-open_date_before")
        );
        assert_eq!(
            get_q(&q, "release_date_after").as_deref(),
            Some("v-release_date_after")
        );
        assert_eq!(
            get_q(&q, "release_date_before").as_deref(),
            Some("v-release_date_before")
        );
        assert_eq!(get_q(&q, "search").as_deref(), Some("v-search"));
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("v-ordering"));
        assert_eq!(q.len(), 16);
    }

    #[test]
    fn list_sbir_topics_unset_options_send_only_the_defaults() {
        assert_eq!(
            ListSbirTopicsOptions::builder().build().to_query(),
            vec![
                ("limit".to_string(), "25".to_string()),
                (
                    crate::internal::SDK_DEFAULT_SHAPE_KEY.to_string(),
                    crate::SHAPE_SBIR_TOPICS_MINIMAL.to_string()
                )
            ]
        );
    }

    #[test]
    #[allow(deprecated)]
    fn list_sbir_topics_page_is_sent_and_cursor_is_not_and_shape_emits() {
        let opts = ListSbirTopicsOptions::builder()
            .page(3u32)
            .cursor("c0".to_string())
            .shape(crate::SHAPE_SBIR_TOPICS_MINIMAL)
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "page").as_deref(), Some("3"));
        assert_eq!(get_q(&q, "cursor"), None);
        assert_eq!(
            get_q(&q, "shape").as_deref(),
            Some(crate::SHAPE_SBIR_TOPICS_MINIMAL)
        );
    }

    #[test]
    fn list_sbir_topics_extra_emits() {
        let mut extra = BTreeMap::new();
        extra.insert("custom_x".to_string(), "xv".to_string());
        let q = ListSbirTopicsOptions::builder()
            .extra(extra)
            .build()
            .to_query();
        assert!(q.contains(&("custom_x".into(), "xv".into())));
    }

    #[tokio::test]
    async fn get_sbir_topic_validates_empty_topic_id() {
        let client = Client::builder().api_key("x").build().expect("client");
        let err = client.get_sbir_topic("", None).await.unwrap_err();
        match err {
            Error::Validation { message, .. } => {
                assert!(message.contains("topic_id is required"));
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn list_sbir_solicitations_all_filters_emit() {
        let opts = ListSbirSolicitationsOptions::builder()
            .activity("v-activity")
            .program("v-program")
            .solicitation_number("v-solicitation_number")
            .cycle_name("v-cycle_name")
            .solicitation_status("v-solicitation_status")
            .out_of_cycle(true)
            .year("v-year")
            .start_date_after("v-start_date_after")
            .start_date_before("v-start_date_before")
            .end_date_after("v-end_date_after")
            .end_date_before("v-end_date_before")
            .search("v-search")
            .ordering("v-ordering")
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "activity").as_deref(), Some("v-activity"));
        assert_eq!(get_q(&q, "program").as_deref(), Some("v-program"));
        assert_eq!(
            get_q(&q, "solicitation_number").as_deref(),
            Some("v-solicitation_number")
        );
        assert_eq!(get_q(&q, "cycle_name").as_deref(), Some("v-cycle_name"));
        assert_eq!(
            get_q(&q, "solicitation_status").as_deref(),
            Some("v-solicitation_status")
        );
        assert_eq!(get_q(&q, "out_of_cycle").as_deref(), Some("true"));
        assert_eq!(get_q(&q, "year").as_deref(), Some("v-year"));
        assert_eq!(
            get_q(&q, "start_date_after").as_deref(),
            Some("v-start_date_after")
        );
        assert_eq!(
            get_q(&q, "start_date_before").as_deref(),
            Some("v-start_date_before")
        );
        assert_eq!(
            get_q(&q, "end_date_after").as_deref(),
            Some("v-end_date_after")
        );
        assert_eq!(
            get_q(&q, "end_date_before").as_deref(),
            Some("v-end_date_before")
        );
        assert_eq!(get_q(&q, "search").as_deref(), Some("v-search"));
        assert_eq!(get_q(&q, "ordering").as_deref(), Some("v-ordering"));
        assert_eq!(q.len(), 15);
    }

    #[test]
    fn list_sbir_solicitations_out_of_cycle_false_is_a_filter_not_an_absence() {
        let opts = ListSbirSolicitationsOptions::builder()
            .out_of_cycle(false)
            .build();
        assert_eq!(
            get_q(&opts.to_query(), "out_of_cycle").as_deref(),
            Some("false")
        );
    }

    #[test]
    fn list_sbir_solicitations_unset_options_send_only_the_defaults() {
        assert_eq!(
            ListSbirSolicitationsOptions::builder().build().to_query(),
            vec![
                ("limit".to_string(), "25".to_string()),
                (
                    crate::internal::SDK_DEFAULT_SHAPE_KEY.to_string(),
                    crate::SHAPE_SBIR_SOLICITATIONS_MINIMAL.to_string()
                )
            ]
        );
    }

    #[test]
    #[allow(deprecated)]
    fn list_sbir_solicitations_page_is_sent_and_cursor_is_not_and_shape_emits() {
        let opts = ListSbirSolicitationsOptions::builder()
            .page(3u32)
            .cursor("c0".to_string())
            .shape(crate::SHAPE_SBIR_SOLICITATIONS_MINIMAL)
            .build();
        let q = opts.to_query();
        assert_eq!(get_q(&q, "page").as_deref(), Some("3"));
        assert_eq!(get_q(&q, "cursor"), None);
        assert_eq!(
            get_q(&q, "shape").as_deref(),
            Some(crate::SHAPE_SBIR_SOLICITATIONS_MINIMAL)
        );
    }

    #[test]
    fn list_sbir_solicitations_extra_emits() {
        let mut extra = BTreeMap::new();
        extra.insert("custom_x".to_string(), "xv".to_string());
        let q = ListSbirSolicitationsOptions::builder()
            .extra(extra)
            .build()
            .to_query();
        assert!(q.contains(&("custom_x".into(), "xv".into())));
    }

    #[tokio::test]
    async fn get_sbir_solicitation_validates_empty_solicitation_id() {
        let client = Client::builder().api_key("x").build().expect("client");
        let err = client.get_sbir_solicitation("", None).await.unwrap_err();
        match err {
            Error::Validation { message, .. } => {
                assert!(message.contains("solicitation_id is required"));
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn get_options_emits() {
        let q = GetSbirOptions::builder()
            .shape("a,b")
            .flat(true)
            .flat_lists(true)
            .build()
            .to_query(None);
        assert_eq!(get_q(&q, "shape").as_deref(), Some("a,b"));
        assert_eq!(get_q(&q, "flat").as_deref(), Some("true"));
        assert_eq!(get_q(&q, "flat_lists").as_deref(), Some("true"));
    }

    #[test]
    fn list_sbir_topics_cycle_name_filter_emits() {
        let q = ListSbirTopicsOptions::builder()
            .cycle_name("DOD_SBIR_2026_P1_CBZ")
            .build()
            .to_query();
        assert_eq!(
            get_q(&q, "cycle_name").as_deref(),
            Some("DOD_SBIR_2026_P1_CBZ")
        );
    }
}
