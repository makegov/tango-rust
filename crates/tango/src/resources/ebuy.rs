//! `GET /api/ebuy/requests/` — GSA eBuy requests (RFQs, RFPs and RFIs) posted under your own GSA schedule contracts.
//!
//! Requires the Pro plan or above, and is scoped to your account: you see a request only while your account is linked to a schedule contract it was posted under.
//! A caller with no linked contract gets an empty list, not an error — [`Client::get_ebuy_access`] tells "no access" apart from "no matches".
//! A request outside your scope 404s on lookup, the same answer as an id that never existed.
//!
//! `status` is frozen at the state it was last seen in. Only currently-active requests are published, so a request that closes stops appearing rather than getting a final row: `Open` means "open the last time it was seen", and `last_seen` is the staleness signal.
//! The contract number a request was posted under is never returned in any payload, and `buyer_agency_code` and some other buyer and contact fields are sparse on older requests.
//!
//! An attachment's document text is the `attachments(extracted_text)` shape leaf, from Tango API 5.9.1.
//! It must be named: neither the default shape nor `attachments(*)` carries it.
//! Its key is absent rather than null on an attachment with no text, which is a link, an empty scan, or a document not yet extracted.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::internal::{
    apply_extra, deprecated_ignored_setters, push_opt, push_page, push_shaping, shape_options,
    Paging, DEFAULT_LIMIT,
};
use crate::models::{EbuyAccess, EbuyRequestRecord};
use crate::pagination::{FetchFn, Page, PageStream};
use crate::resources::agencies::urlencoding;
use bon::Builder;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Options for [`Client::list_ebuy_requests`] and [`Client::iterate_ebuy_requests`].
///
/// Every string filter except the date bounds accepts `|` for OR.
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListEbuyRequestsOptions {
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
    /// Comma-separated field selector. Use [`SHAPE_EBUY_REQUESTS_MINIMAL`](crate::SHAPE_EBUY_REQUESTS_MINIMAL) or roll your own; `organization(*)` and `attachments(*)` are the expands. `attachments(*)` does not carry a document's text: name `attachments(extracted_text)` for that.
    /// Unset sends [`SHAPE_EBUY_REQUESTS_MINIMAL`](crate::SHAPE_EBUY_REQUESTS_MINIMAL); an empty string sends no `shape`, so the API applies its own default.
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

    /// Full-text search over title, description, reference number, request id and attachment text. Results rank by relevance unless [`ordering`](Self::ordering) is set, and a title, description or identifier hit always ranks above an attachment-text-only hit.
    #[builder(into)]
    pub search: Option<String>,
    /// eBuy request id, exact (e.g. `RFQ1835158`).
    #[builder(into)]
    pub rfq_id: Option<String>,
    /// The buyer's own solicitation or reference number. Dash-insensitive.
    #[builder(into)]
    pub reference_number: Option<String>,
    /// Request type: `RFQ`, `RFP` or `RFI`.
    #[builder(into)]
    pub request_type: Option<String>,
    /// Status as last seen: `Open` or `Cancelled`. Frozen, not a currency signal — an `Open` request may have closed since; read `last_seen` for staleness.
    #[builder(into)]
    pub status: Option<String>,
    /// Special Item Number the request was posted under.
    #[builder(into)]
    pub sin: Option<String>,
    /// GSA schedule the request was posted under.
    #[builder(into)]
    pub schedule: Option<String>,
    /// Buying department name, exactly as published (free text).
    #[builder(into)]
    pub buyer_agency: Option<String>,
    /// Agency name, abbreviation or code, matched against the buyer's resolved organization including every sub-agency and office beneath it.
    #[builder(into)]
    pub agency: Option<String>,
    /// Narrow to one of your own linked contracts. A contract you are not linked to returns nothing rather than an error.
    #[builder(into)]
    pub contract_number: Option<String>,

    /// Lower bound on `issue_date` (ISO `YYYY-MM-DD`, inclusive).
    #[builder(into)]
    pub issue_date_after: Option<String>,
    /// Upper bound on `issue_date` (inclusive of that whole day).
    #[builder(into)]
    pub issue_date_before: Option<String>,
    /// Lower bound on `close_date` (inclusive).
    #[builder(into)]
    pub close_date_after: Option<String>,
    /// Upper bound on `close_date` (inclusive of that whole day).
    #[builder(into)]
    pub close_date_before: Option<String>,

    /// Sort key: `issue_date`, `close_date`, `last_seen` or `modified`, prefixed with `-` for descending. The server default is `-issue_date`.
    #[builder(into)]
    pub ordering: Option<String>,

    /// Escape hatch for filter keys not yet first-classed on this struct.
    #[builder(default)]
    pub extra: BTreeMap<String, String>,
}

deprecated_ignored_setters!(ListEbuyRequestsOptionsBuilder, list_ebuy_requests_options_builder::SetCursor, Cursor, cursor / maybe_cursor => cursor_internal / maybe_cursor_internal, "ignored and never sent: the route is page-numbered. Removed in the next major version.");

impl ListEbuyRequestsOptions {
    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut q = Vec::new();
        push_page(&mut q, self.page, self.limit, Some(DEFAULT_LIMIT));
        push_shaping(
            &mut q,
            self.shape.as_deref(),
            Some(crate::SHAPE_EBUY_REQUESTS_MINIMAL),
            self.flat,
            self.flat_lists,
            self.joiner.as_deref(),
        );
        push_opt(&mut q, "search", self.search.as_deref());
        push_opt(&mut q, "rfq_id", self.rfq_id.as_deref());
        push_opt(&mut q, "reference_number", self.reference_number.as_deref());
        push_opt(&mut q, "request_type", self.request_type.as_deref());
        push_opt(&mut q, "status", self.status.as_deref());
        push_opt(&mut q, "sin", self.sin.as_deref());
        push_opt(&mut q, "schedule", self.schedule.as_deref());
        push_opt(&mut q, "buyer_agency", self.buyer_agency.as_deref());
        push_opt(&mut q, "agency", self.agency.as_deref());
        push_opt(&mut q, "contract_number", self.contract_number.as_deref());
        push_opt(&mut q, "issue_date_after", self.issue_date_after.as_deref());
        push_opt(
            &mut q,
            "issue_date_before",
            self.issue_date_before.as_deref(),
        );
        push_opt(&mut q, "close_date_after", self.close_date_after.as_deref());
        push_opt(
            &mut q,
            "close_date_before",
            self.close_date_before.as_deref(),
        );
        push_opt(&mut q, "ordering", self.ordering.as_deref());
        apply_extra(&mut q, &self.extra);
        q
    }
}

shape_options!(
    /// Options for [`Client::get_ebuy_request`].
    GetEbuyRequestOptions
);

impl Client {
    /// `GET /api/ebuy/requests/` — one page of the eBuy requests visible to your account.
    ///
    /// Requires the Pro plan (below it the API returns 403). With no linked schedule contract the page is empty rather than an error; call [`get_ebuy_access`](Self::get_ebuy_access) to tell the two apart.
    pub async fn list_ebuy_requests(
        &self,
        opts: ListEbuyRequestsOptions,
    ) -> Result<Page<EbuyRequestRecord>> {
        let q = opts.to_query();
        self.get_page("/api/ebuy/requests/", &q).await
    }

    /// `GET /api/ebuy/requests/{rfq_id}/` — one eBuy request.
    ///
    /// The default shape carries every field plus `organization(*)` and `attachments(*)`. An attachment with `is_link = true` is an outbound URL in `doc_path` with no stored document behind it.
    /// A request outside your scope returns [`Error::NotFound`], the same as an unknown id.
    ///
    /// Neither the default shape nor `attachments(*)` carries a document's text; name the `attachments(extracted_text)` leaf to read it (Tango API 5.9.1 and later):
    ///
    /// ```text
    /// rfq_id,attachments(doc_seq_num,doc_name,extracted_text)
    /// ```
    ///
    /// The `extracted_text` key is absent rather than null on an attachment with no text (a link, an empty scan, or a document not yet extracted), so read it with `get` instead of indexing.
    ///
    /// Sends [`SHAPE_EBUY_REQUESTS_COMPREHENSIVE`](crate::SHAPE_EBUY_REQUESTS_COMPREHENSIVE) unless `opts` names a `shape`.
    pub async fn get_ebuy_request(
        &self,
        rfq_id: &str,
        opts: Option<GetEbuyRequestOptions>,
    ) -> Result<EbuyRequestRecord> {
        if rfq_id.is_empty() {
            return Err(Error::Validation {
                message: "get_ebuy_request: rfq_id is required".into(),
                response: None,
            });
        }
        let q = opts
            .unwrap_or_default()
            .to_query(Some(crate::SHAPE_EBUY_REQUESTS_COMPREHENSIVE));
        let path = format!("/api/ebuy/requests/{}/", urlencoding(rfq_id));
        self.get_json::<EbuyRequestRecord>(&path, &q).await
    }

    /// `GET /api/ebuy/requests/{rfq_id}/attachments/{doc_seq_num}/download/` — a short-lived download URL for one stored attachment.
    ///
    /// The API answers with a redirect to a presigned URL valid for about five minutes. This method does not follow it: it returns the redirect target, so fetch it promptly and without your API key.
    ///
    /// Errors: [`Error::ExternalLink`] (carrying the link's `url`) when the attachment is an outbound link rather than a stored document, and [`Error::NotFound`] when the request is outside your scope or the document has not been captured yet.
    pub async fn get_ebuy_attachment_url(&self, rfq_id: &str, doc_seq_num: u32) -> Result<String> {
        if rfq_id.is_empty() {
            return Err(Error::Validation {
                message: "get_ebuy_attachment_url: rfq_id is required".into(),
                response: None,
            });
        }
        let path = format!(
            "/api/ebuy/requests/{}/attachments/{doc_seq_num}/download/",
            urlencoding(rfq_id)
        );
        match self.get_redirect_location(&path, &[]).await {
            Err(Error::Validation {
                message,
                response: Some(body),
            }) => {
                let link = body
                    .raw
                    .as_ref()
                    .and_then(|v| v.get("url"))
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_string);
                match link {
                    Some(url) => Err(Error::ExternalLink {
                        url,
                        response: Some(body),
                    }),
                    None => Err(Error::Validation {
                        message,
                        response: Some(body),
                    }),
                }
            }
            other => other,
        }
    }

    /// `GET /api/ebuy/access/` — whether your account can read eBuy requests, and why not when it can't.
    pub async fn get_ebuy_access(&self) -> Result<EbuyAccess> {
        self.get_json::<EbuyAccess>("/api/ebuy/access/", &[]).await
    }

    /// Stream every eBuy request matching `opts`.
    pub fn iterate_ebuy_requests(
        &self,
        opts: ListEbuyRequestsOptions,
    ) -> PageStream<EbuyRequestRecord> {
        let opts = Arc::new(opts);
        let fetch: FetchFn<EbuyRequestRecord> = Box::new(move |client, page, _cursor| {
            let mut next = (*opts).clone();
            next.page = page;
            Box::pin(async move { client.list_ebuy_requests(next).await })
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
    fn list_ebuy_requests_all_filters_emit() {
        let opts = ListEbuyRequestsOptions::builder()
            .search("cybersecurity")
            .rfq_id("RFQ1835158")
            .reference_number("W912DY-26-Q-0012")
            .request_type("RFQ|RFI")
            .status("Open")
            .sin("54151S")
            .schedule("MAS")
            .buyer_agency("Department of the Army")
            .agency("DOD")
            .contract_number("C-1")
            .issue_date_after("2026-01-01")
            .issue_date_before("2026-06-30")
            .close_date_after("2026-02-01")
            .close_date_before("2026-07-31")
            .ordering("-close_date")
            .build();
        let q = opts.to_query();
        for (k, v) in [
            ("search", "cybersecurity"),
            ("rfq_id", "RFQ1835158"),
            ("reference_number", "W912DY-26-Q-0012"),
            ("request_type", "RFQ|RFI"),
            ("status", "Open"),
            ("sin", "54151S"),
            ("schedule", "MAS"),
            ("buyer_agency", "Department of the Army"),
            ("agency", "DOD"),
            ("contract_number", "C-1"),
            ("issue_date_after", "2026-01-01"),
            ("issue_date_before", "2026-06-30"),
            ("close_date_after", "2026-02-01"),
            ("close_date_before", "2026-07-31"),
            ("ordering", "-close_date"),
        ] {
            assert_eq!(get_q(&q, k).as_deref(), Some(v), "{k}");
        }
        assert_eq!(q.len(), 17);
    }

    #[test]
    fn list_ebuy_requests_unset_options_send_only_the_defaults() {
        assert_eq!(
            ListEbuyRequestsOptions::builder().build().to_query(),
            vec![
                ("limit".to_string(), "25".to_string()),
                (
                    crate::internal::SDK_DEFAULT_SHAPE_KEY.to_string(),
                    crate::SHAPE_EBUY_REQUESTS_MINIMAL.to_string()
                )
            ]
        );
    }

    #[test]
    fn get_ebuy_request_options_emit() {
        let q = GetEbuyRequestOptions::builder()
            .shape("rfq_id,attachments(*)")
            .flat(true)
            .build()
            .to_query(None);
        assert_eq!(get_q(&q, "shape").as_deref(), Some("rfq_id,attachments(*)"));
        assert_eq!(get_q(&q, "flat").as_deref(), Some("true"));
        assert_eq!(get_q(&q, "flat_lists"), None);
    }

    #[test]
    fn ebuy_access_decodes() {
        let access: EbuyAccess = serde_json::from_value(serde_json::json!({
            "enabled": false,
            "reason": "no_contract_grant",
            "contracts": []
        }))
        .expect("decode");
        assert!(!access.enabled);
        assert_eq!(access.reason.as_deref(), Some("no_contract_grant"));
        assert!(access.contracts.is_empty());
    }

    #[tokio::test]
    async fn empty_rfq_id_is_rejected_before_any_request() {
        let client = Client::builder().api_key("x").build().expect("client");
        let err = client.get_ebuy_request("", None).await.unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
        let err = client.get_ebuy_attachment_url("", 1).await.unwrap_err();
        assert!(matches!(err, Error::Validation { .. }));
    }
}
