//! Error types returned by the SDK.
//!
//! Every fallible call returns [`Result<T, Error>`](crate::Result). The
//! [`Error`] enum carries enough structure that callers can dispatch on the
//! variant (e.g. retry on `RateLimit`, surface `Validation.message` to a user)
//! without parsing strings. For programmatic dispatch by HTTP status,
//! [`Error::status`] returns `Some(code)` for variants that have one.
//!
//! The retry loop in [`crate::transport`] calls [`Error::is_retryable`] to
//! decide whether to wait and re-issue the request.

use std::time::Duration;

/// A parsed Tango API error body. Carried on the API-error variants so callers
/// can introspect the server's structured error response without re-parsing.
///
/// What the Tango API sends today:
///
/// - `{"error": "..."}` on a 400 or 404, e.g. an unknown query parameter or a missing record
/// - `{"error": "Invalid shape", "issues": [{"path": "...", "reason": "..."}], ...}` on a rejected `shape`
/// - `{"error": "...", "code": "tier_required", ...}` on a plan-gated 403
/// - `{"detail": "...", "wait_in_seconds": N}` on a 429, and `{"detail": "..."}` on a 401
///
/// A coming API release adds `detail` and `code` to every error and fills `issues` for rejected parameters too; [`detail`](ErrorBody::detail), [`code`](ErrorBody::code), and [`issues`](ErrorBody::issues) read both forms.
/// The raw decoded JSON is preserved in [`ErrorBody::raw`] for callers that need to inspect a custom shape.
/// [`ErrorBody::message`] is the server's own explanation: the first non-empty string among the envelope keys `error`, `message` and `detail`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorBody {
    /// The human-readable message the SDK extracted from the body, when one
    /// was available. Empty when the body had no obvious message slot.
    pub message: String,

    /// The raw decoded JSON value as a string (re-serialized to be stable).
    /// `None` when the response had no body or the body was not JSON.
    pub raw: Option<serde_json::Value>,
}

impl ErrorBody {
    /// The API's explanation of the error, naming the offending parameter or field: the body's `detail` when it is a string, else its `error`.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        let raw = self.raw.as_ref()?;
        ["detail", "error"]
            .iter()
            .find_map(|key| raw.get(*key)?.as_str())
    }

    /// The API's machine-readable error code, e.g. `tier_required`; `None` when the body carries none, which today is every error but a plan gate.
    #[must_use]
    pub fn code(&self) -> Option<String> {
        self.raw
            .as_ref()?
            .get("code")?
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    }

    /// One entry per rejected shape path (and, once the API sends them, per rejected parameter); empty when the body carried none.
    #[must_use]
    pub fn issues(&self) -> Vec<ErrorIssue> {
        self.raw
            .as_ref()
            .and_then(|v| v.get("issues"))
            .and_then(serde_json::Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(serde_json::Value::as_object)
                    .map(ErrorIssue::from_map)
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// One structured issue from an error body's `issues` list.
///
/// Every field is optional. Today the API sends issues only for a rejected `shape`, each naming just `path` and `reason`, e.g. `{"path": "naem", "reason": "unknown_field"}`; `location`, `expected`, `received`, and `suggestion` come with the API's structured errors.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ErrorIssue {
    /// The rejected parameter name or shape path (`$` for the whole shape).
    pub path: Option<String>,
    /// Where the rejected input was: `query`, `shape`, or `body`.
    pub location: Option<String>,
    /// Why it was rejected, e.g. `unknown_field` or `unknown_query_param`.
    pub reason: Option<String>,
    /// What the API expected there.
    pub expected: Option<String>,
    /// What the request sent.
    pub received: Option<String>,
    /// The closest accepted name, when the API has one.
    pub suggestion: Option<String>,
}

impl ErrorIssue {
    fn from_map(map: &serde_json::Map<String, serde_json::Value>) -> Self {
        let field = |key: &str| match map.get(key) {
            None | Some(serde_json::Value::Null) => None,
            Some(serde_json::Value::String(s)) => Some(s.clone()),
            Some(other) => Some(other.to_string()),
        };
        Self {
            path: field("path"),
            location: field("location"),
            reason: field("reason"),
            expected: field("expected"),
            received: field("received"),
            suggestion: field("suggestion"),
        }
    }
}

/// The error type returned by all fallible SDK calls.
///
/// Use [`Error::is_retryable`] in custom retry policies and [`Error::status`]
/// for programmatic dispatch by HTTP status code.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// HTTP 401 — the API key was missing, malformed, or rejected.
    #[error("tango: authentication failed (status 401)")]
    Auth {
        /// The parsed error body, when one was returned.
        response: Option<ErrorBody>,
    },

    /// HTTP 404 — the requested resource does not exist.
    #[error("tango: resource not found (status 404)")]
    NotFound {
        /// The parsed error body, when one was returned.
        response: Option<ErrorBody>,
    },

    /// HTTP 400 — the request was syntactically valid but the server rejected
    /// its parameters. The `message` is the SDK's best guess at a human-readable
    /// reason; the SDK walks envelope keys (`detail` / `message` / `error`)
    /// first, then sorted-key iteration over the remaining keys, preferring
    /// array values over strings.
    #[error("tango: invalid request (status 400): {message}")]
    Validation {
        /// Human-readable validation message.
        message: String,
        /// The parsed error body, when one was returned.
        response: Option<ErrorBody>,
    },

    /// HTTP 400 from an attachment-download route whose entry is an outbound
    /// link rather than a stored document. There is nothing to download; `url`
    /// is where the link points.
    ///
    /// Returned by [`Client::get_ebuy_attachment_url`](crate::Client::get_ebuy_attachment_url).
    #[error("tango: attachment is an external link, not a stored document (status 400): {url}")]
    ExternalLink {
        /// The link's target URL.
        url: String,
        /// The parsed error body, when one was returned.
        response: Option<ErrorBody>,
    },

    /// HTTP 429 — the caller exceeded a rate limit.
    ///
    /// `retry_after` is the server's full wait in seconds, never capped: the body's `wait_in_seconds`, else `Retry-After`, else 0.
    /// The retry loop raises a wait over 10 seconds (a daily lockout) at once.
    /// `limit_type` is `"daily"`, `"burst"`, or `"premium_daily"`, read from the rate the body's `detail` names; an `X-RateLimit-Type` header wins.
    #[error("tango: rate limit exceeded (status 429); retry after {retry_after}s")]
    RateLimit {
        /// Seconds to wait before retrying, as the server reports it (never capped).
        retry_after: u32,
        /// Which limit was hit (`"daily"`, `"burst"`, or `"premium_daily"`), when the response says.
        limit_type: Option<String>,
        /// The parsed error body, when one was returned.
        response: Option<ErrorBody>,
    },

    /// A request exceeded its configured timeout. No HTTP status was received.
    #[error("tango: request timed out after {timeout:?}")]
    Timeout {
        /// The timeout duration that elapsed.
        timeout: Duration,
    },

    /// Any other non-2xx HTTP response.
    #[error("tango: API error (status {status}): {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Human-readable message.
        message: String,
        /// The parsed error body, when one was returned.
        response: Option<ErrorBody>,
    },

    /// An HTTP transport-level failure (DNS, connection refused, TLS, etc.).
    /// `Send`-safe `reqwest::Error` is preserved for `Error::source` traversal.
    #[error("tango: HTTP transport error")]
    Transport(#[from] reqwest::Error),

    /// A response body failed JSON decoding.
    #[error("tango: failed to decode response body")]
    Decode(#[from] serde_json::Error),

    /// A list's `next` URL lacks the param its route pages by (`cursor` or `page`), so an `iterate_*` stream can't fetch the page after the ones it yielded.
    #[error("tango: the next-page URL carries no `{param}` to follow: {next}")]
    Pagination {
        /// The param the route pages by.
        param: &'static str,
        /// The server's `next` URL.
        next: String,
    },

    /// The SDK failed to build a request (URL parse, bad input, etc.).
    /// Strictly internal — callers should not see this in practice.
    #[error("tango: failed to build request: {0}")]
    Build(String),
}

impl Error {
    /// Returns the HTTP status code for variants that carry one.
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Auth { .. } => Some(401),
            Self::NotFound { .. } => Some(404),
            Self::Validation { .. } | Self::ExternalLink { .. } => Some(400),
            Self::RateLimit { .. } => Some(429),
            Self::Api { status, .. } => Some(*status),
            Self::Timeout { .. }
            | Self::Transport(_)
            | Self::Decode(_)
            | Self::Pagination { .. }
            | Self::Build(_) => None,
        }
    }

    /// Returns `true` if this error is one the SDK's retry loop will recover from.
    ///
    /// The loop retries only GET requests; a POST, PATCH, or DELETE is never retried, whatever this returns.
    ///
    /// Retryable:
    /// - `RateLimit` (429) whose `retry_after` is at most 10 seconds; a longer wait (a daily lockout) is not
    /// - `Timeout` (transport-level deadline)
    /// - `Api { status: 5xx }` (server-side faults)
    /// - `Api { status: 408 }` (request timeout reported by server)
    /// - `Transport` (DNS/TCP/TLS-level failures)
    ///
    /// Not retryable:
    /// - `Auth` / `NotFound` / `Validation` (client-side; retry won't change the answer)
    /// - `Api { status: other 4xx }`
    /// - `Decode` / `Pagination` / `Build` (programmer/server error)
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::RateLimit { retry_after, .. } => {
                u64::from(*retry_after) <= crate::transport::MAX_BACKOFF.as_secs()
            }
            Self::Timeout { .. } | Self::Transport(_) => true,
            Self::Api { status, .. } => *status == 408 || (500..600).contains(status),
            Self::Auth { .. }
            | Self::NotFound { .. }
            | Self::Validation { .. }
            | Self::ExternalLink { .. }
            | Self::Decode(_)
            | Self::Pagination { .. }
            | Self::Build(_) => false,
        }
    }

    /// Returns the parsed error body when one was returned by the server.
    #[must_use]
    pub fn response(&self) -> Option<&ErrorBody> {
        match self {
            Self::Auth { response, .. }
            | Self::NotFound { response, .. }
            | Self::Validation { response, .. }
            | Self::ExternalLink { response, .. }
            | Self::RateLimit { response, .. }
            | Self::Api { response, .. } => response.as_ref(),
            Self::Timeout { .. }
            | Self::Transport(_)
            | Self::Decode(_)
            | Self::Pagination { .. }
            | Self::Build(_) => None,
        }
    }
}

/// Alias for the SDK's standard `Result` type.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    fn body(raw: serde_json::Value) -> ErrorBody {
        ErrorBody {
            message: String::new(),
            raw: Some(raw),
        }
    }

    #[test]
    fn unknown_param_400_reads_its_error_as_detail() {
        let body = body(serde_json::json!({
            "error": "Unknown query parameter: 'awarding_agnecy'. Did you mean: 'awarding_agnecy' -> 'awarding_agency'?"
        }));
        assert_eq!(
            body.detail(),
            Some("Unknown query parameter: 'awarding_agnecy'. Did you mean: 'awarding_agnecy' -> 'awarding_agency'?")
        );
        assert_eq!(body.code(), None);
        assert!(body.issues().is_empty());
    }

    #[test]
    fn shape_400_reads_path_and_reason_issues() {
        let body = body(serde_json::json!({
            "error": "Invalid shape",
            "issues": [{"path": "naem", "reason": "unknown_field"}],
            "available_fields": {"fields": ["name", "uei"], "expands": {}, "wildcard_fields": false}
        }));
        assert_eq!(body.detail(), Some("Invalid shape"));
        assert_eq!(body.code(), None);
        assert_eq!(
            body.issues(),
            vec![ErrorIssue {
                path: Some("naem".into()),
                reason: Some("unknown_field".into()),
                ..ErrorIssue::default()
            }]
        );
    }

    #[test]
    fn tier_required_403_reads_error_and_code() {
        let body = body(serde_json::json!({
            "error": "The 'psc' filter requires a Small plan or higher.",
            "code": "tier_required",
            "required_tier": "Small",
            "current_tier": "Free",
            "filter": "psc",
            "upgrade_url": "https://docs.makegov.com/getting-started/pricing/"
        }));
        assert_eq!(
            body.detail(),
            Some("The 'psc' filter requires a Small plan or higher.")
        );
        assert_eq!(body.code().as_deref(), Some("tier_required"));
        assert!(body.issues().is_empty());
    }

    #[test]
    fn rate_limit_429_reads_its_detail() {
        let body = body(serde_json::json!({
            "detail": "Rate limit exceeded for daily. Please try again in 16 hours, 58 minutes.",
            "wait_in_seconds": 61080
        }));
        assert_eq!(
            body.detail(),
            Some("Rate limit exceeded for daily. Please try again in 16 hours, 58 minutes.")
        );
        assert_eq!(body.code(), None);
        assert!(body.issues().is_empty());
    }

    #[test]
    fn not_found_404_reads_its_error_as_detail() {
        let body = body(serde_json::json!({
            "error": "No result found matching your query for contract."
        }));
        assert_eq!(
            body.detail(),
            Some("No result found matching your query for contract.")
        );
        assert_eq!(body.code(), None);
    }

    #[test]
    fn structured_400_prefers_detail_and_reads_every_issue_field() {
        let body = body(serde_json::json!({
            "detail": "Unknown query parameter: 'awarding_agnecy'. Did you mean: 'awarding_agnecy' -> 'awarding_agency'?",
            "error": "Unknown query parameter: 'awarding_agnecy'. Did you mean: 'awarding_agnecy' -> 'awarding_agency'?",
            "code": "unknown_query_param",
            "issues": [
                {"path": "awarding_agnecy", "location": "query", "reason": "unknown_query_param", "suggestion": "awarding_agency"},
                {"path": "limit", "location": "query", "reason": "repeated_param", "expected": "one value"}
            ]
        }));
        assert_eq!(body.code().as_deref(), Some("unknown_query_param"));
        let issues = body.issues();
        assert_eq!(issues.len(), 2);
        assert_eq!(issues[0].location.as_deref(), Some("query"));
        assert_eq!(issues[0].suggestion.as_deref(), Some("awarding_agency"));
        assert_eq!(issues[1].expected.as_deref(), Some("one value"));
        assert!(body
            .detail()
            .is_some_and(|d| d.starts_with("Unknown query parameter")));
    }

    #[test]
    fn error_body_without_raw_reads_nothing() {
        let empty = ErrorBody {
            message: String::new(),
            raw: None,
        };
        assert_eq!(empty.detail(), None);
        assert_eq!(empty.code(), None);
        assert!(empty.issues().is_empty());
    }

    #[test]
    fn status_codes() {
        assert_eq!(Error::Auth { response: None }.status(), Some(401));
        assert_eq!(Error::NotFound { response: None }.status(), Some(404));
        assert_eq!(
            Error::Validation {
                message: "x".into(),
                response: None
            }
            .status(),
            Some(400)
        );
        assert_eq!(
            Error::RateLimit {
                retry_after: 1,
                limit_type: None,
                response: None
            }
            .status(),
            Some(429)
        );
        assert_eq!(
            Error::Api {
                status: 502,
                message: "x".into(),
                response: None
            }
            .status(),
            Some(502)
        );
        assert_eq!(
            Error::Timeout {
                timeout: Duration::from_secs(1)
            }
            .status(),
            None
        );
    }

    #[test]
    fn retry_decisions() {
        assert!(Error::RateLimit {
            retry_after: 0,
            limit_type: None,
            response: None
        }
        .is_retryable());
        assert!(Error::Timeout {
            timeout: Duration::from_secs(1)
        }
        .is_retryable());
        assert!(Error::Api {
            status: 502,
            message: "x".into(),
            response: None
        }
        .is_retryable());
        assert!(Error::Api {
            status: 408,
            message: "x".into(),
            response: None
        }
        .is_retryable());

        assert!(Error::RateLimit {
            retry_after: 10,
            limit_type: None,
            response: None
        }
        .is_retryable());
        assert!(!Error::RateLimit {
            retry_after: 61_080,
            limit_type: Some("daily".into()),
            response: None
        }
        .is_retryable());

        assert!(!Error::Auth { response: None }.is_retryable());
        assert!(!Error::NotFound { response: None }.is_retryable());
        assert!(!Error::Validation {
            message: "x".into(),
            response: None
        }
        .is_retryable());
        assert!(!Error::Api {
            status: 418,
            message: "x".into(),
            response: None
        }
        .is_retryable());
        assert!(!Error::ExternalLink {
            url: "https://example.test/doc".into(),
            response: None
        }
        .is_retryable());
        assert!(!Error::Build("x".into()).is_retryable());
    }
}
