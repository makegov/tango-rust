//! Pagination: [`Page<T>`] envelope + async [`PageStream<T>`].
//!
//! Every list endpoint returns a [`Page<T>`] for a single page of results.
//! For walking every page, resource methods expose an `iterate_*` constructor
//! that returns a [`PageStream<T>`], which implements [`futures::Stream`].
//!
//! ```no_run
//! use futures::TryStreamExt;
//! use tango::Client;
//! # async fn run() -> tango::Result<()> {
//! let client = Client::builder().api_key("…").build()?;
//! let opts = tango::ListContractsOptions::builder()
//!     .awarding_agency("9700")
//!     .build();
//! let mut stream = client.iterate_contracts(opts);
//! while let Some(contract) = stream.try_next().await? {
//!     println!("{:?}", contract.piid);
//! }
//! # Ok(()) }
//! ```

use crate::client::Client;
use crate::error::{Error, Result};
use futures::stream::Stream;
use serde::Deserialize;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A single page of results from a list endpoint.
///
/// `next`/`previous` are the server-supplied URLs to the adjacent pages;
/// `cursor` is the keyset cursor extracted from `next` for convenience (empty
/// on offset-paginated endpoints).
///
/// The struct is `#[non_exhaustive]`: the SDK builds pages, callers read them.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Page<T> {
    /// Total number of items across all pages, when the server reports it.
    /// For some endpoints this matches `results.len()`.
    pub count: u64,
    /// URL of the next page, or `None` when on the last page.
    pub next: Option<String>,
    /// URL of the previous page, or `None` when on the first page.
    pub previous: Option<String>,
    /// `"exact"` or `"approximate"`, from the response's `X-Results-CountType` header; `None` when the endpoint does not send it.
    ///
    /// Past 1,000 matches the contract, IDV, opportunity and notice lists may report a query-planner estimate as [`count`](Self::count), which can be well off; this says which one you got.
    /// It is read from this page's own response, so concurrent calls on one client never see each other's value the way [`Client::last_response_headers`](crate::Client::last_response_headers) can.
    pub count_type: Option<String>,
    /// The response's `meta` object, passed through as the API sends it: agency-filter diagnostics (`resolved_filters`, `agency_warnings`, `unresolved_agency_tokens`, `resolved_agencies`), `upgrade_hints` and the like.
    ///
    /// Each entry of `meta["resolved_filters"][<filter name>]` that resolved says how its token matched in `matched_by` (Tango API 5.9.0+): `key` (an organization UUID), `code` (a 3-digit CGAC or 4-digit FPDS code), `name` (the organization's name, including a department's everyday name, a spelling variant or a rename), `alias` (an abbreviation or the organization's own alias) or `fuzzy` (a looser text match, worth checking against the resolved name).
    /// An entry that did not resolve has no `matched_by`.
    pub meta: Option<serde_json::Value>,
    /// The parts of a combined listing the API couldn't include in this page, such as `"ebuy: unavailable"`, from the response's top-level `upstream_warnings`; `None` when the response has none.
    ///
    /// The opportunities list sends it on a listing that combines SAM and eBuy rows (a `domain` of `sam,ebuy`).
    pub upstream_warnings: Option<Vec<String>>,
    /// Opaque page metadata for keyset endpoints.
    pub page_metadata: Option<serde_json::Value>,
    /// Cursor extracted from `next` on cursor-paginated endpoints. Pass it
    /// back via the `cursor` option to fetch the next page. Empty when the
    /// endpoint is offset-paginated or no cursor is set.
    pub cursor: Option<String>,
    /// The federal account symbol of the account-year [`Client::get_budget_account_quarters`](crate::Client::get_budget_account_quarters) and [`Client::get_budget_account_recipients`](crate::Client::get_budget_account_recipients) list, which those routes send beside `results`; `None` on every other route.
    pub federal_account_symbol: Option<String>,
    /// The fiscal year a budget page covers: the account-year's on the budget account quarters and recipients, and the `fiscal_year` filter on [`Client::get_entity_budget_flows`](crate::Client::get_entity_budget_flows), `None` there when unfiltered; `None` on every other route.
    pub fiscal_year: Option<i64>,
    /// The UEI of the entity [`Client::get_entity_budget_flows`](crate::Client::get_entity_budget_flows) lists, which that route sends beside `results`; `None` on every other route.
    pub uei: Option<String>,
    /// The actual data for this page.
    pub results: Vec<T>,
}

#[derive(Deserialize)]
struct RawPage<T> {
    #[serde(default)]
    count: Option<serde_json::Value>,
    #[serde(default)]
    next: Option<String>,
    #[serde(default)]
    previous: Option<String>,
    #[serde(default)]
    meta: Option<serde_json::Value>,
    // Kept as a raw value so a malformed list drops the warnings instead of failing the whole page.
    #[serde(default)]
    upstream_warnings: Option<serde_json::Value>,
    #[serde(default)]
    page_metadata: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "crate::models::de::string")]
    federal_account_symbol: Option<String>,
    #[serde(default, deserialize_with = "crate::models::de::int")]
    fiscal_year: Option<i64>,
    #[serde(default, deserialize_with = "crate::models::de::string")]
    uei: Option<String>,
    #[serde(default = "Vec::new")]
    results: Vec<T>,
}

impl<T> Page<T> {
    /// Decode a JSON byte slice into a [`Page<T>`].
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self>
    where
        T: for<'de> Deserialize<'de>,
    {
        let raw: RawPage<T> = serde_json::from_slice(bytes).map_err(Error::Decode)?;
        let count = match raw.count {
            Some(serde_json::Value::Number(n)) => n.as_u64().unwrap_or(0),
            Some(serde_json::Value::String(s)) => s.parse::<u64>().unwrap_or(0),
            _ => 0,
        };
        let cursor = raw.next.as_deref().and_then(extract_cursor);
        let mut out = Self {
            count,
            next: raw.next.filter(|s| !s.is_empty()),
            previous: raw.previous.filter(|s| !s.is_empty()),
            count_type: None,
            meta: raw.meta.filter(|m| !m.is_null()),
            upstream_warnings: raw
                .upstream_warnings
                .as_ref()
                .and_then(serde_json::Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(|w| w.as_str().map(str::to_owned))
                        .collect::<Vec<_>>()
                })
                .filter(|w| !w.is_empty()),
            page_metadata: raw.page_metadata,
            cursor,
            federal_account_symbol: raw.federal_account_symbol,
            fiscal_year: raw.fiscal_year,
            uei: raw.uei,
            results: raw.results,
        };
        if out.count == 0 {
            out.count = out.results.len() as u64;
        }
        Ok(out)
    }

    /// Decode a list response body and read [`count_type`](Self::count_type) from its headers.
    pub(crate) fn decode_response(
        bytes: &[u8],
        headers: &reqwest::header::HeaderMap,
    ) -> Result<Self>
    where
        T: for<'de> Deserialize<'de>,
    {
        let mut page = Self::decode(bytes)?;
        page.count_type = headers
            .get(COUNT_TYPE_HEADER)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_ascii_lowercase);
        Ok(page)
    }
}

/// Response header that says whether a list's `count` is exact or a query-planner estimate.
const COUNT_TYPE_HEADER: &str = "x-results-counttype";

fn extract_cursor(url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(url).ok()?;
    parsed
        .query_pairs()
        .find(|(k, _)| k == "cursor")
        .map(|(_, v)| v.into_owned())
        .filter(|v| !v.is_empty())
}

fn extract_page(url: &str) -> Option<u32> {
    let parsed = reqwest::Url::parse(url).ok()?;
    parsed
        .query_pairs()
        .find(|(k, _)| k == "page")
        .and_then(|(_, v)| v.parse::<u32>().ok())
}

/// Future produced by a [`FetchFn`].
type FetchFut<T> = Pin<Box<dyn Future<Output = Result<Page<T>>> + Send>>;

/// Fetcher behind a [`PageStream`]: given the page to fetch, return a future for it.
type FetchFn<T> = Box<dyn FnMut(Client, Position) -> FetchFut<T> + Send>;

/// Which page a paged list fetches: a page number on a page-numbered route, a keyset cursor on a keyset route. `None` asks for the first page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Position {
    /// `page` on a page-numbered route.
    Page(Option<u32>),
    /// `cursor` on a keyset route.
    Cursor(Option<String>),
}

/// An options type a [`PageStream`] drives: where the caller asked to start, and how to point it at the stream's next page.
pub(crate) trait Paged: Clone + Send + 'static {
    /// The page or cursor these options ask for.
    fn position(&self) -> Position;
    /// Point the options at `to`, a position of the same kind [`position`](Self::position) returns.
    fn seek(&mut self, to: Position);
}

/// Implements [`Paged`] for options types whose route pages by `page` or by `cursor`.
macro_rules! paged {
    (page: $($ty:ty),+ $(,)?) => {
        $(impl $crate::pagination::Paged for $ty {
            fn position(&self) -> $crate::pagination::Position {
                $crate::pagination::Position::Page(self.page)
            }
            fn seek(&mut self, to: $crate::pagination::Position) {
                if let $crate::pagination::Position::Page(page) = to {
                    self.page = page;
                }
            }
        })+
    };
    (cursor: $($ty:ty),+ $(,)?) => {
        $(impl $crate::pagination::Paged for $ty {
            fn position(&self) -> $crate::pagination::Position {
                $crate::pagination::Position::Cursor(self.cursor.clone())
            }
            fn seek(&mut self, to: $crate::pagination::Position) {
                if let $crate::pagination::Position::Cursor(cursor) = to {
                    self.cursor = cursor;
                }
            }
        })+
    };
}
pub(crate) use paged;

/// An async stream over every result of a paginated list endpoint.
///
/// Yields `T` items one at a time, fetching successive pages on demand.
///
/// The first request asks for the options' own page or cursor, so a stream can resume where another stopped.
///
/// Later requests follow the server's `next`: its `cursor` on a keyset route, its `page` on a page-numbered one. The stream stops when `next` is null, and ends with [`Error::Pagination`] when `next` lacks that param.
///
/// Construct with the `iterate_*` methods on [`Client`]; you typically use
/// `try_next().await` (via [`futures::TryStreamExt`]) or `collect_all().await`.
///
/// # Cancellation
///
/// Dropping the stream stops fetching mid-page. In-flight requests are
/// cancelled when their future is dropped (`reqwest`'s standard behavior).
pub struct PageStream<T> {
    client: Client,
    fetch: FetchFn<T>,
    next: Position,
    buf: std::vec::IntoIter<T>,
    /// Raised once the buffered page is drained: the server's `next` named nothing the stream can follow.
    stuck: Option<Error>,
    done: bool,
    in_flight: Option<FetchFut<T>>,
}

// All fields are themselves Unpin (Pin<Box<dyn Future>> is Unpin, IntoIter is
// Unpin, the rest are inert). The Stream impl uses `Pin<&mut Self>` purely as
// a type-system requirement, not because the struct holds self-referential
// state. Marking Unpin lets us call `get_mut` in `poll_next` and freely mutate
// the buffered iterator/page-tracking fields.
impl<T> Unpin for PageStream<T> {}

impl<T> std::fmt::Debug for PageStream<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageStream")
            .field("next", &self.next)
            .field("done", &self.done)
            .finish_non_exhaustive()
    }
}

impl<T> PageStream<T>
where
    T: Send + 'static,
{
    /// A stream that calls `list` with `opts` pointed at each page in turn, starting from the page or cursor `opts` names.
    pub(crate) fn over<O, F, Fut>(client: &Client, opts: O, list: F) -> Self
    where
        O: Paged,
        F: Fn(Client, O) -> Fut + Send + 'static,
        Fut: Future<Output = Result<Page<T>>> + Send + 'static,
    {
        let next = opts.position();
        let fetch: FetchFn<T> = Box::new(move |client, to| {
            let mut page_opts = opts.clone();
            page_opts.seek(to);
            Box::pin(list(client, page_opts))
        });
        Self {
            client: client.clone(),
            fetch,
            next,
            buf: Vec::new().into_iter(),
            stuck: None,
            done: false,
            in_flight: None,
        }
    }

    /// A stream that yields `err` and ends, for an `iterate_*` whose arguments failed validation before any request.
    pub(crate) fn failed(client: &Client, err: Error) -> Self {
        Self {
            client: client.clone(),
            fetch: Box::new(|_, _| unreachable!("a failed stream never fetches")),
            next: Position::Page(None),
            buf: Vec::new().into_iter(),
            stuck: Some(err),
            done: true,
            in_flight: None,
        }
    }

    /// Drain the stream into a single `Vec<T>`.
    ///
    /// Convenience for callers who want every result. For huge result sets,
    /// prefer iterating with `try_next` to bound memory.
    pub async fn collect_all(self) -> Result<Vec<T>> {
        use futures::TryStreamExt;
        self.try_collect().await
    }
}

impl<T> Stream for PageStream<T>
where
    T: Send + 'static,
{
    type Item = Result<T>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        // PageStream is Unpin (see impl above) — safe to project to &mut Self.
        let this = self.get_mut();
        loop {
            // 1. Drain the buffer FIRST, even after `done` was set. The last
            //    page legitimately holds results after the server says next=null;
            //    yielding them before honoring done is what makes single-page
            //    iteration correct. (Mirrors the F1 Go-iterator bug fix.)
            if let Some(item) = this.buf.next() {
                return Poll::Ready(Some(Ok(item)));
            }
            if let Some(err) = this.stuck.take() {
                this.done = true;
                return Poll::Ready(Some(Err(err)));
            }
            if this.done {
                return Poll::Ready(None);
            }

            // 2. Drive any in-flight fetch, or start a new one.
            if this.in_flight.is_none() {
                let fut = (this.fetch)(this.client.clone(), this.next.clone());
                this.in_flight = Some(fut);
            }

            let fut = this
                .in_flight
                .as_mut()
                .expect("we just set in_flight to Some");
            match fut.as_mut().poll(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Err(e)) => {
                    this.in_flight = None;
                    this.done = true;
                    return Poll::Ready(Some(Err(e)));
                }
                Poll::Ready(Ok(page)) => {
                    this.in_flight = None;
                    let Page {
                        next,
                        cursor,
                        results,
                        ..
                    } = page;

                    if results.is_empty() {
                        this.done = true;
                        return Poll::Ready(None);
                    }
                    this.buf = results.into_iter();

                    // Decide how to advance to the next page.
                    match next.as_deref() {
                        None => this.done = true,
                        Some(next_url) => {
                            this.next = match this.next {
                                Position::Cursor(_) => Position::Cursor(cursor),
                                Position::Page(_) => Position::Page(extract_page(next_url)),
                            };
                            let param = match this.next {
                                Position::Cursor(None) => Some("cursor"),
                                Position::Page(None) => Some("page"),
                                _ => None,
                            };
                            if let Some(param) = param {
                                this.stuck = Some(Error::Pagination {
                                    param,
                                    next: next_url.to_string(),
                                });
                            }
                        }
                    }
                    // Loop back: yield the first buffered item.
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_pages_keep_their_page_level_fields() {
        let quarters = br#"{"count": 1, "next": null, "previous": null, "results": [], "federal_account_symbol": "020-4159", "fiscal_year": 2025}"#;
        let page: Page<serde_json::Value> = Page::decode(quarters).expect("decode");
        assert_eq!(page.federal_account_symbol.as_deref(), Some("020-4159"));
        assert_eq!(page.fiscal_year, Some(2025));
        assert_eq!(page.uei, None);

        let flows = br#"{"count": 0, "next": null, "previous": null, "results": [], "uei": "ZQGGHJH74DW7", "fiscal_year": null}"#;
        let page: Page<serde_json::Value> = Page::decode(flows).expect("decode");
        assert_eq!(page.uei.as_deref(), Some("ZQGGHJH74DW7"));
        assert_eq!(page.fiscal_year, None);
        assert_eq!(page.federal_account_symbol, None);
    }

    #[test]
    fn decode_basic_page() {
        let body = br#"{
            "count": 2,
            "next": null,
            "previous": null,
            "results": [{"a": 1}, {"a": 2}]
        }"#;
        let page: Page<serde_json::Value> = Page::decode(body).expect("decode");
        assert_eq!(page.count, 2);
        assert!(page.next.is_none());
        assert_eq!(page.results.len(), 2);
        assert!(page.cursor.is_none());
    }

    #[test]
    fn decode_string_count() {
        let body = br#"{"count": "42", "results": []}"#;
        let page: Page<serde_json::Value> = Page::decode(body).expect("decode");
        assert_eq!(page.count, 42);
    }

    #[test]
    fn decode_extracts_cursor_from_next() {
        let body = br#"{
            "count": 1,
            "next": "https://tango.example/api/contracts/?cursor=abc123&limit=25",
            "results": [{"piid": "X"}]
        }"#;
        let page: Page<serde_json::Value> = Page::decode(body).expect("decode");
        assert_eq!(page.cursor.as_deref(), Some("abc123"));
        assert!(page.next.is_some());
    }

    #[test]
    fn count_defaults_to_results_len_when_zero() {
        let body = br#"{"results": [{"a": 1}, {"a": 2}, {"a": 3}]}"#;
        let page: Page<serde_json::Value> = Page::decode(body).expect("decode");
        assert_eq!(page.count, 3);
    }

    #[test]
    fn decode_passes_meta_through() {
        let body = br#"{
            "count": 1,
            "results": [{"a": 1}],
            "meta": {"resolved_filters": {"agency": [{"token": "dod", "matched_by": "alias"}]}}
        }"#;
        let page: Page<serde_json::Value> = Page::decode(body).expect("decode");
        let meta = page.meta.expect("meta");
        assert_eq!(
            meta["resolved_filters"]["agency"][0]["matched_by"],
            serde_json::json!("alias")
        );
        assert!(page.count_type.is_none());
    }

    #[test]
    fn decode_reads_upstream_warnings() {
        let body = br#"{
            "count": null,
            "results": [{"domain": "sam", "notice_id": "n-1"}],
            "upstream_warnings": ["ebuy: unavailable"]
        }"#;
        let page: Page<serde_json::Value> = Page::decode(body).expect("decode");
        assert_eq!(
            page.upstream_warnings,
            Some(vec!["ebuy: unavailable".to_string()])
        );
    }

    #[test]
    fn absent_empty_or_malformed_upstream_warnings_are_none() {
        for body in [
            br#"{"results": []}"#.as_slice(),
            br#"{"results": [], "upstream_warnings": null}"#.as_slice(),
            br#"{"results": [], "upstream_warnings": []}"#.as_slice(),
            br#"{"results": [], "upstream_warnings": "ebuy: unavailable"}"#.as_slice(),
            br#"{"results": [], "upstream_warnings": [42]}"#.as_slice(),
        ] {
            let page: Page<serde_json::Value> = Page::decode(body).expect("decode");
            assert!(page.upstream_warnings.is_none());
        }
    }

    #[test]
    fn decode_response_reads_count_type_header() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("X-Results-CountType", "Approximate".parse().unwrap());
        let page: Page<serde_json::Value> =
            Page::decode_response(br#"{"count": 10000, "results": []}"#, &headers).expect("decode");
        assert_eq!(page.count_type.as_deref(), Some("approximate"));
        let page: Page<serde_json::Value> = Page::decode_response(
            br#"{"count": 1, "results": []}"#,
            &reqwest::header::HeaderMap::new(),
        )
        .expect("decode");
        assert!(page.count_type.is_none());
        assert!(page.meta.is_none());
    }

    #[test]
    fn extract_page_parses_query_param() {
        assert_eq!(
            extract_page("https://tango.example/api/contracts/?page=4&limit=25"),
            Some(4)
        );
        assert_eq!(extract_page("https://tango.example/api/contracts/"), None);
    }
}
