//! HMAC-SHA256 signing and verification for Tango webhook deliveries.
//!
//! Tango signs each delivery with a timestamped header:
//!
//! ```text
//! X-Tango-Webhook-Signature: t=<unix seconds>,v1=<hex>[,v1=<hex>]
//! ```
//!
//! Each `v1` is the lowercase hex HMAC-SHA256 of `"<t>."` followed by the **raw request body bytes**, keyed by the endpoint's signing secret. During a secret rotation Tango sends one `v1` per active secret, so a receiver holding either the old or the new secret verifies. A receiver rejects a `t` more than five minutes from its own clock, which stops a captured delivery from being replayed later.
//!
//! Verify against the bytes you received off the wire: re-serializing a parsed JSON document produces a different signature.
//!
//! This crate has no transport dependency. It pulls in only `hmac`, `sha2`, `subtle`, and `hex`, so a webhook receiver can verify deliveries without linking the full SDK.
//!
//! # Quick start
//!
//! ```
//! use tango_webhooks::{generate_signature_header, Verifier, VerifyError, TIMESTAMPED_SIGNATURE_HEADER};
//!
//! let body = br#"{"event_type":"alerts.contract.match"}"#;
//! let now = 1_700_000_000;
//!
//! // Tango's side (or a test): sign `body` at `now`.
//! let header = generate_signature_header(body, &["topsecret"], now);
//!
//! // Receiver side: verify the header read off the request.
//! let verifier = Verifier::new("topsecret");
//! assert!(verifier.verify_at(body, Some(&header), None, now).is_ok());
//! assert_eq!(
//!     verifier.verify_at(body, Some(&header), None, now + 301),
//!     Err(VerifyError::TimestampOutOfTolerance),
//! );
//! assert_eq!(TIMESTAMPED_SIGNATURE_HEADER, "X-Tango-Webhook-Signature");
//! ```
//!
//! # Migrating from `X-Tango-Signature`
//!
//! Tango still sends the deprecated body-only header, `X-Tango-Signature: sha256=<hex>`, alongside the new one. It has no timestamp (a captured delivery verifies forever) and is signed with the current secret only (no overlap window after a rotation). The deprecated [`verify`], [`generate`], and [`parse`] handle that header, and the deprecated `SIGNATURE_HEADER` constant still names it; everything else in this crate checks [`TIMESTAMPED_SIGNATURE_HEADER`].
//!
//! 1. Replace `verify(body, legacy_value, secret)` with `Verifier::new(secret).verify(body, Some(signature_value), None)`, reading the value of [`TIMESTAMPED_SIGNATURE_HEADER`] instead of `SIGNATURE_HEADER`.
//! 2. If some deliveries may still arrive without the new header, pass the legacy value too and opt in with [`Verifier::allow_legacy_signature`]. It falls back to the legacy header only when [`TIMESTAMPED_SIGNATURE_HEADER`] is absent.
//! 3. Once every delivery carries [`TIMESTAMPED_SIGNATURE_HEADER`], drop the fallback.
//!
//! # Constant-time comparison
//!
//! Every digest comparison decodes both sides to bytes and compares them with [`subtle::ConstantTimeEq`], which does not short-circuit on the first differing byte.
//!
//! # Verifying an `http::Request`
//!
//! The `http` feature adds `verify_request` and `Verifier::verify_request`, which check a received `http::Request<B>` (any `B: AsRef<[u8]>`, such as `Vec<u8>` or `Bytes`) in one call, for any framework built on the `http` crate.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod legacy;

use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;

pub use legacy::ParsedSignature;
#[allow(deprecated)]
pub use legacy::{generate, parse, verify};

type HmacSha256 = Hmac<Sha256>;

/// The header Tango signs every delivery with: `t=<unix seconds>,v1=<hex>[,v1=<hex>]`.
pub const TIMESTAMPED_SIGNATURE_HEADER: &str = "X-Tango-Webhook-Signature";

/// The deprecated body-only signature header, `sha256=<hex>`, still sent alongside [`TIMESTAMPED_SIGNATURE_HEADER`].
pub const LEGACY_SIGNATURE_HEADER: &str = "X-Tango-Signature";

/// The legacy header's name, `"X-Tango-Signature"`, the same as [`LEGACY_SIGNATURE_HEADER`].
#[deprecated(
    since = "0.6.0",
    note = "verify TIMESTAMPED_SIGNATURE_HEADER with `Verifier`; LEGACY_SIGNATURE_HEADER names this header"
)]
pub const SIGNATURE_HEADER: &str = LEGACY_SIGNATURE_HEADER;

/// The algorithm prefix on a [`LEGACY_SIGNATURE_HEADER`] value (`"sha256="`).
#[deprecated(
    since = "0.6.0",
    note = "belongs to the legacy X-Tango-Signature header; verify TIMESTAMPED_SIGNATURE_HEADER with `Verifier`"
)]
pub const SIGNATURE_PREFIX: &str = "sha256=";

/// How far, in seconds, a delivery's `t` may sit from the receiver's clock before verification rejects it.
pub const DEFAULT_TOLERANCE_SECS: u64 = 300;

fn hmac_sha256(secret: &str, parts: &[&[u8]]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC-SHA256 accepts keys of any length");
    for part in parts {
        mac.update(part);
    }
    mac.finalize().into_bytes().into()
}

fn unix_now_millis() -> i128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i128::try_from(d.as_millis()).unwrap_or(i128::MAX))
}

/// Compute one `v1` value: the lowercase hex HMAC-SHA256 of `"<timestamp>." + body`, keyed by `secret` used as UTF-8 (not hex-decoded).
///
/// # Examples
///
/// ```
/// use tango_webhooks::compute_signature;
///
/// assert_eq!(
///     compute_signature(b"{}", "s", 1_700_000_000),
///     "e9232c9945da8456c2dea6b39da7786c07b00bca7a64d5dd1283674713a7b72a",
/// );
/// ```
#[must_use]
pub fn compute_signature(body: &[u8], secret: &str, timestamp: i64) -> String {
    let prefix = format!("{timestamp}.");
    hex::encode(hmac_sha256(secret, &[prefix.as_bytes(), body]))
}

/// Build a [`TIMESTAMPED_SIGNATURE_HEADER`] value for `body` at `timestamp`, with one `v1` per secret in order.
///
/// Tango sends the current secret first and the previous one while a rotation overlap lasts. An empty `secrets` yields `t=<timestamp>` alone, which never verifies.
///
/// # Examples
///
/// ```
/// use tango_webhooks::{compute_signature, generate_signature_header};
///
/// let header = generate_signature_header(b"{}", &["new", "old"], 1_700_000_000);
/// assert_eq!(
///     header,
///     format!(
///         "t=1700000000,v1={},v1={}",
///         compute_signature(b"{}", "new", 1_700_000_000),
///         compute_signature(b"{}", "old", 1_700_000_000),
///     ),
/// );
/// ```
#[must_use]
pub fn generate_signature_header<S: AsRef<str>>(
    body: &[u8],
    secrets: &[S],
    timestamp: i64,
) -> String {
    let mut out = format!("t={timestamp}");
    for secret in secrets {
        out.push_str(",v1=");
        out.push_str(&compute_signature(body, secret.as_ref(), timestamp));
    }
    out
}

/// Why a delivery failed verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum VerifyError {
    /// The signature header is absent or blank.
    MissingHeader,
    /// The header has no `t`, more than one, or a `t` that isn't a non-negative integer.
    InvalidTimestamp,
    /// The header has no `v1` signature.
    MissingSignature,
    /// `t` is further from the receiver's clock than the tolerance allows, in either direction.
    TimestampOutOfTolerance,
    /// No configured secret produces any of the header's signatures.
    SignatureMismatch,
    /// A tolerance of zero was configured, which is an error rather than "no limit".
    InvalidTolerance,
    /// No secret was configured to verify with.
    NoSecrets,
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingHeader => "webhook signature header is missing",
            Self::InvalidTimestamp => "webhook signature header has no valid timestamp",
            Self::MissingSignature => "webhook signature header has no v1 signature",
            Self::TimestampOutOfTolerance => "webhook signature timestamp is outside the tolerance",
            Self::SignatureMismatch => "webhook signature does not match",
            Self::InvalidTolerance => "webhook signature tolerance must be greater than zero",
            Self::NoSecrets => "no webhook signing secret configured",
        })
    }
}

impl std::error::Error for VerifyError {}

/// The decomposed form of a [`TIMESTAMPED_SIGNATURE_HEADER`] value, returned by [`parse_signature_header`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimestampedSignature {
    /// The `t` element: Unix seconds when Tango built the request.
    pub timestamp: i64,
    /// Every `v1` element, in header order.
    pub signatures: Vec<String>,
}

/// Parse a [`TIMESTAMPED_SIGNATURE_HEADER`] value by key, ignoring element order, surrounding whitespace, and keys other than `t` and `v1`; each `v1` comes back lowercased.
///
/// # Errors
///
/// [`VerifyError::MissingHeader`] for a blank value, [`VerifyError::InvalidTimestamp`] when `t` is absent, repeated, or not a non-negative integer, and [`VerifyError::MissingSignature`] when there is no `v1`.
///
/// # Examples
///
/// ```
/// use tango_webhooks::{parse_signature_header, VerifyError};
///
/// let parsed = parse_signature_header("v2=future, v1=ab, t=1700000000, v1=cd").unwrap();
/// assert_eq!(parsed.timestamp, 1_700_000_000);
/// assert_eq!(parsed.signatures, ["ab", "cd"]);
///
/// assert_eq!(parse_signature_header("v1=ab"), Err(VerifyError::InvalidTimestamp));
/// assert_eq!(parse_signature_header("t=1700000000"), Err(VerifyError::MissingSignature));
/// ```
pub fn parse_signature_header(header: &str) -> Result<TimestampedSignature, VerifyError> {
    if header.trim().is_empty() {
        return Err(VerifyError::MissingHeader);
    }
    let mut timestamp = None;
    let mut signatures = Vec::new();
    for element in header.split(',') {
        let (key, value) = element
            .trim()
            .split_once('=')
            .unwrap_or((element.trim(), ""));
        match key {
            "t" => {
                if timestamp.is_some()
                    || value.is_empty()
                    || !value.bytes().all(|b| b.is_ascii_digit())
                {
                    return Err(VerifyError::InvalidTimestamp);
                }
                timestamp = Some(
                    value
                        .parse::<i64>()
                        .map_err(|_| VerifyError::InvalidTimestamp)?,
                );
            }
            "v1" => signatures.push(value.to_ascii_lowercase()),
            _ => {}
        }
    }
    let timestamp = timestamp.ok_or(VerifyError::InvalidTimestamp)?;
    if signatures.is_empty() {
        return Err(VerifyError::MissingSignature);
    }
    Ok(TimestampedSignature {
        timestamp,
        signatures,
    })
}

/// Tolerance and clock for [`verify_signature`]: [`DEFAULT_TOLERANCE_SECS`] and the system clock by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyOptions {
    tolerance_secs: u64,
    now: Option<i64>,
}

impl Default for VerifyOptions {
    fn default() -> Self {
        Self {
            tolerance_secs: DEFAULT_TOLERANCE_SECS,
            now: None,
        }
    }
}

impl VerifyOptions {
    /// Set the maximum seconds between `t` and the clock, either way.
    ///
    /// # Errors
    ///
    /// [`VerifyError::InvalidTolerance`] for zero, which is a configuration error rather than "no limit".
    pub fn tolerance_secs(mut self, secs: u64) -> Result<Self, VerifyError> {
        self.tolerance_secs = checked_tolerance(secs)?;
        Ok(self)
    }

    /// Verify as though the clock reads `now` (Unix seconds).
    #[must_use]
    pub fn now(mut self, now: i64) -> Self {
        self.now = Some(now);
        self
    }
}

fn checked_tolerance(secs: u64) -> Result<u64, VerifyError> {
    if secs == 0 {
        Err(VerifyError::InvalidTolerance)
    } else {
        Ok(secs)
    }
}

/// Verify a [`TIMESTAMPED_SIGNATURE_HEADER`] value against the raw `body`.
///
/// Succeeds when `t` is within the tolerance of the clock and any secret in `secrets` produces any of the header's `v1` signatures, compared in constant time. Pass the old and new secrets together to keep verifying across a rotation.
///
/// # Errors
///
/// Each failure is a distinct [`VerifyError`]: a blank header, a missing or malformed `t`, no `v1`, a `t` outside the tolerance, no matching signature, or an empty `secrets`.
///
/// # Examples
///
/// ```
/// use tango_webhooks::{generate_signature_header, verify_signature, VerifyError, VerifyOptions};
///
/// let header = generate_signature_header(b"{}", &["s"], 1_700_000_000);
/// let at = |now| VerifyOptions::default().now(now);
/// assert_eq!(verify_signature(b"{}", &header, &["s"], at(1_700_000_300)), Ok(()));
/// assert_eq!(
///     verify_signature(b"{}", &header, &["s"], at(1_700_000_301)),
///     Err(VerifyError::TimestampOutOfTolerance),
/// );
/// assert_eq!(
///     verify_signature(b"{}", &header, &["other"], at(1_700_000_000)),
///     Err(VerifyError::SignatureMismatch),
/// );
/// ```
pub fn verify_signature<S: AsRef<str>>(
    body: &[u8],
    header: &str,
    secrets: &[S],
    options: VerifyOptions,
) -> Result<(), VerifyError> {
    if secrets.is_empty() {
        return Err(VerifyError::NoSecrets);
    }
    let parsed = parse_signature_header(header)?;
    // Compared in milliseconds so a system clock at `t + 300.5` is out of a 300-second tolerance, matching how the Tango API's signing scheme treats the window.
    let now_ms = options
        .now
        .map_or_else(unix_now_millis, |secs| i128::from(secs) * 1000);
    let skew_ms = (now_ms - i128::from(parsed.timestamp) * 1000).unsigned_abs();
    if skew_ms > u128::from(options.tolerance_secs) * 1000 {
        return Err(VerifyError::TimestampOutOfTolerance);
    }
    let candidates: Vec<Vec<u8>> = parsed
        .signatures
        .iter()
        .filter_map(|s| hex::decode(s).ok())
        .collect();
    let prefix = format!("{}.", parsed.timestamp);
    let mut matched = subtle::Choice::from(0);
    for secret in secrets {
        let expected = hmac_sha256(secret.as_ref(), &[prefix.as_bytes(), body]);
        for candidate in &candidates {
            if candidate.len() == expected.len() {
                matched |= expected.ct_eq(candidate.as_slice());
            }
        }
    }
    if bool::from(matched) {
        Ok(())
    } else {
        Err(VerifyError::SignatureMismatch)
    }
}

/// Which header a successful [`Verifier`] check verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SignatureScheme {
    /// [`TIMESTAMPED_SIGNATURE_HEADER`], timestamped.
    Timestamped,
    /// [`LEGACY_SIGNATURE_HEADER`], accepted only through [`Verifier::allow_legacy_signature`].
    Legacy,
}

/// A configured receiver-side check: one or more secrets, a tolerance, and whether to fall back to the legacy header.
///
/// # Examples
///
/// ```
/// # #![allow(deprecated)]
/// use tango_webhooks::{generate, generate_signature_header, SignatureScheme, Verifier, VerifyError};
///
/// let body = b"{}";
/// let now = 1_700_000_000;
/// let verifier = Verifier::with_secrets(["new-secret", "old-secret"]);
///
/// let header = generate_signature_header(body, &["old-secret"], now);
/// assert_eq!(verifier.verify_at(body, Some(&header), None, now), Ok(SignatureScheme::Timestamped));
///
/// let legacy = generate(body, "new-secret");
/// assert_eq!(verifier.verify_at(body, None, Some(&legacy), now), Err(VerifyError::MissingHeader));
/// assert_eq!(
///     verifier.allow_legacy_signature(true).verify_at(body, None, Some(&legacy), now),
///     Ok(SignatureScheme::Legacy),
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verifier {
    secrets: Vec<String>,
    tolerance_secs: u64,
    allow_legacy: bool,
}

impl Verifier {
    /// A verifier for one secret, with the default tolerance and no legacy fallback.
    #[must_use]
    pub fn new(secret: impl Into<String>) -> Self {
        Self::with_secrets([secret])
    }

    /// A verifier that accepts a signature from any of `secrets`, such as the old and new secret across a rotation.
    #[must_use]
    pub fn with_secrets<I, S>(secrets: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            secrets: secrets.into_iter().map(Into::into).collect(),
            tolerance_secs: DEFAULT_TOLERANCE_SECS,
            allow_legacy: false,
        }
    }

    /// Set the timestamp tolerance in seconds.
    ///
    /// # Errors
    ///
    /// [`VerifyError::InvalidTolerance`] for zero, which is a configuration error rather than "no limit".
    pub fn tolerance_secs(mut self, secs: u64) -> Result<Self, VerifyError> {
        self.tolerance_secs = checked_tolerance(secs)?;
        Ok(self)
    }

    /// When `true`, a delivery without [`TIMESTAMPED_SIGNATURE_HEADER`] is checked against [`LEGACY_SIGNATURE_HEADER`] instead.
    ///
    /// The fallback never applies when [`TIMESTAMPED_SIGNATURE_HEADER`] is present, so stripping it from a captured delivery fails rather than downgrading. A legacy-verified delivery has no replay protection; turn this off once every delivery carries the new header.
    #[must_use]
    pub fn allow_legacy_signature(mut self, allow: bool) -> Self {
        self.allow_legacy = allow;
        self
    }

    /// Verify a delivery against the system clock, given the values of its [`TIMESTAMPED_SIGNATURE_HEADER`] and [`LEGACY_SIGNATURE_HEADER`] (`None` when absent).
    ///
    /// # Errors
    ///
    /// The [`VerifyError`] from [`verify_signature`], or from the legacy fallback: [`VerifyError::MissingHeader`] when neither header is usable and [`VerifyError::SignatureMismatch`] when the legacy one doesn't match.
    pub fn verify(
        &self,
        body: &[u8],
        signature_header: Option<&str>,
        legacy_header: Option<&str>,
    ) -> Result<SignatureScheme, VerifyError> {
        self.check(body, signature_header, legacy_header, None)
    }

    /// [`Verifier::verify`] with the clock reading `now` (Unix seconds).
    ///
    /// # Errors
    ///
    /// As [`Verifier::verify`].
    pub fn verify_at(
        &self,
        body: &[u8],
        signature_header: Option<&str>,
        legacy_header: Option<&str>,
        now: i64,
    ) -> Result<SignatureScheme, VerifyError> {
        self.check(body, signature_header, legacy_header, Some(now))
    }

    fn check<'a>(
        &self,
        body: &[u8],
        signature_header: Option<&'a str>,
        legacy_header: Option<&'a str>,
        now: Option<i64>,
    ) -> Result<SignatureScheme, VerifyError> {
        let present = |h: Option<&'a str>| h.filter(|v| !v.trim().is_empty());
        if let Some(header) = present(signature_header) {
            let options = VerifyOptions {
                tolerance_secs: self.tolerance_secs,
                now,
            };
            return verify_signature(body, header, &self.secrets, options)
                .map(|()| SignatureScheme::Timestamped);
        }
        let legacy = present(legacy_header)
            .filter(|_| self.allow_legacy)
            .ok_or(VerifyError::MissingHeader)?;
        if self.secrets.is_empty() {
            return Err(VerifyError::NoSecrets);
        }
        let mut matched = false;
        for secret in &self.secrets {
            matched |= legacy::verify_legacy(body, legacy, secret);
        }
        if matched {
            Ok(SignatureScheme::Legacy)
        } else {
            Err(VerifyError::SignatureMismatch)
        }
    }

    /// Verify a received [`http::Request`] against the system clock, reading both signature headers off it.
    ///
    /// Buffer the body to bytes before calling (an axum `Bytes`, a hyper body collected into a `Vec<u8>`) and verify before parsing it. A header that isn't visible ASCII counts as absent.
    ///
    /// # Errors
    ///
    /// As [`Verifier::verify`].
    #[cfg(feature = "http")]
    #[cfg_attr(docsrs, doc(cfg(feature = "http")))]
    pub fn verify_request<B: AsRef<[u8]>>(
        &self,
        request: &http::Request<B>,
    ) -> Result<SignatureScheme, VerifyError> {
        let header = |name: &str| request.headers().get(name).and_then(|v| v.to_str().ok());
        self.verify(
            request.body().as_ref(),
            header(TIMESTAMPED_SIGNATURE_HEADER),
            header(LEGACY_SIGNATURE_HEADER),
        )
    }
}

/// Verify a received [`http::Request`]'s [`TIMESTAMPED_SIGNATURE_HEADER`] against its raw body, keyed by `secret`, with the default tolerance and no legacy fallback.
///
/// Returns `false` for any [`VerifyError`]. For several secrets, a custom tolerance, the legacy fallback, or the failure reason, use [`Verifier::verify_request`].
///
/// # Examples
///
/// ```
/// use std::time::{SystemTime, UNIX_EPOCH};
/// use tango_webhooks::{generate_signature_header, verify_request, TIMESTAMPED_SIGNATURE_HEADER};
///
/// let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
/// let body = br#"{"event_type":"alerts.contract.match"}"#.to_vec();
/// let request = http::Request::builder()
///     .method("POST")
///     .header(TIMESTAMPED_SIGNATURE_HEADER, generate_signature_header(&body, &["secret"], now))
///     .body(body)
///     .unwrap();
/// assert!(verify_request(&request, "secret"));
/// assert!(!verify_request(&request, "wrong-secret"));
/// ```
#[cfg(feature = "http")]
#[cfg_attr(docsrs, doc(cfg(feature = "http")))]
#[must_use]
pub fn verify_request<B: AsRef<[u8]>>(request: &http::Request<B>, secret: &str) -> bool {
    Verifier::new(secret).verify_request(request).is_ok()
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const T: i64 = 1_700_000_000;
    const BODY: &[u8] = b"{}";

    fn good() -> String {
        use hmac::Mac;
        let mut mac = HmacSha256::new_from_slice(b"s").unwrap();
        mac.update(b"1700000000.{}");
        hex::encode(mac.finalize().into_bytes())
    }

    fn unix_now_seconds() -> i64 {
        i64::try_from(unix_now_millis() / 1000).unwrap()
    }

    fn at(now: i64) -> VerifyOptions {
        VerifyOptions::default().now(now)
    }

    #[test]
    fn compute_signature_matches_the_spec_vector() {
        assert_eq!(compute_signature(BODY, "s", T), good());
        assert_eq!(
            good(),
            "e9232c9945da8456c2dea6b39da7786c07b00bca7a64d5dd1283674713a7b72a"
        );
    }

    #[test]
    fn the_signature_covers_the_timestamp() {
        assert_ne!(
            compute_signature(BODY, "s", T),
            compute_signature(BODY, "s", T + 1)
        );
    }

    #[test]
    fn the_secret_is_used_as_text_not_hex_decoded() {
        let secret = "ab".repeat(32);
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(b"1700000000.{}");
        assert_eq!(
            compute_signature(BODY, &secret, T),
            hex::encode(mac.finalize().into_bytes())
        );
    }

    #[test]
    fn spec_vectors() {
        let sig = good();
        let cases = [
            (format!("t={T},v1={sig}"), T, Ok(())),
            (format!("v1={sig},t={T}"), T, Ok(())),
            (format!("t={T},v1=deadbeef,v1={sig}"), T, Ok(())),
            (format!("t={T},v0=x,v1={sig}"), T, Ok(())),
            (format!(" t={T} , v1={sig} "), T, Ok(())),
            (format!("t={T},v1={sig}"), T + 300, Ok(())),
            (format!("t={T},v1={sig}"), T - 300, Ok(())),
            (
                format!("t={T},v1={sig}"),
                T + 301,
                Err(VerifyError::TimestampOutOfTolerance),
            ),
            (
                format!("t={T},v1={sig}"),
                T - 301,
                Err(VerifyError::TimestampOutOfTolerance),
            ),
            (
                format!("t={T},v1=deadbeef"),
                T,
                Err(VerifyError::SignatureMismatch),
            ),
            (format!("t={T}"), T, Err(VerifyError::MissingSignature)),
            (format!("v1={sig}"), T, Err(VerifyError::InvalidTimestamp)),
        ];
        for (header, now, expected) in cases {
            assert_eq!(
                verify_signature(BODY, &header, &["s"], at(now)),
                expected,
                "{header} at {now}"
            );
        }
    }

    #[test]
    fn a_tampered_body_fails() {
        let header = generate_signature_header(BODY, &["s"], T);
        assert_eq!(
            verify_signature(b"{ }", &header, &["s"], at(T)),
            Err(VerifyError::SignatureMismatch)
        );
    }

    #[test]
    fn a_wrong_secret_fails() {
        let header = generate_signature_header(BODY, &["s"], T);
        assert_eq!(
            verify_signature(BODY, &header, &["other"], at(T)),
            Err(VerifyError::SignatureMismatch)
        );
    }

    #[test]
    fn a_rotation_header_verifies_with_either_secret() {
        let header = generate_signature_header(BODY, &["new", "old"], T);
        assert_eq!(verify_signature(BODY, &header, &["new"], at(T)), Ok(()));
        assert_eq!(verify_signature(BODY, &header, &["old"], at(T)), Ok(()));
        assert_eq!(
            verify_signature(BODY, &header, &["neither"], at(T)),
            Err(VerifyError::SignatureMismatch)
        );
    }

    #[test]
    fn a_receiver_holding_both_secrets_verifies_a_single_signature() {
        let header = generate_signature_header(BODY, &["new"], T);
        assert_eq!(
            verify_signature(BODY, &header, &["old", "new"], at(T)),
            Ok(())
        );
    }

    #[test]
    fn malformed_headers_fail_with_a_distinct_error() {
        let sig = good();
        let cases = [
            (String::new(), VerifyError::MissingHeader),
            ("   ".to_owned(), VerifyError::MissingHeader),
            (format!("t=,v1={sig}"), VerifyError::InvalidTimestamp),
            (format!("t=abc,v1={sig}"), VerifyError::InvalidTimestamp),
            (format!("t=-1,v1={sig}"), VerifyError::InvalidTimestamp),
            (format!("t=1.5,v1={sig}"), VerifyError::InvalidTimestamp),
            (format!("t=+{T},v1={sig}"), VerifyError::InvalidTimestamp),
            (
                format!("t={T},t={T},v1={sig}"),
                VerifyError::InvalidTimestamp,
            ),
            (
                format!("t=99999999999999999999,v1={sig}"),
                VerifyError::InvalidTimestamp,
            ),
            (format!("t={T},v2={sig}"), VerifyError::MissingSignature),
            (format!("sha256={sig}"), VerifyError::InvalidTimestamp),
            (format!("t={T},v1=zz"), VerifyError::SignatureMismatch),
            (format!("t={T},v1="), VerifyError::SignatureMismatch),
        ];
        for (header, expected) in cases {
            assert_eq!(
                verify_signature(BODY, &header, &["s"], at(T)),
                Err(expected),
                "{header:?}"
            );
        }
    }

    #[test]
    fn exactly_one_t_is_required() {
        let sig = good();
        assert_eq!(
            parse_signature_header(&format!("t={T},v1={sig},t={}", T + 1)),
            Err(VerifyError::InvalidTimestamp)
        );
        assert_eq!(
            verify_signature(BODY, &format!("t={},t={T},v1={sig}", T - 1), &["s"], at(T)),
            Err(VerifyError::InvalidTimestamp)
        );
    }

    #[test]
    fn parse_lowercases_each_signature() {
        let parsed = parse_signature_header("t=1700000000,v1=ABCDEF,v1=aBc").unwrap();
        assert_eq!(parsed.signatures, ["abcdef", "abc"]);
    }

    #[test]
    fn a_sub_second_skew_past_the_tolerance_fails_on_the_system_clock() {
        let now_ms = unix_now_millis();
        let t = i64::try_from(now_ms / 1000).unwrap() - 301;
        let header = generate_signature_header(BODY, &["s"], t);
        assert_eq!(
            verify_signature(BODY, &header, &["s"], VerifyOptions::default()),
            Err(VerifyError::TimestampOutOfTolerance)
        );
    }

    #[test]
    fn the_deprecated_signature_header_still_names_the_legacy_header() {
        assert_eq!(SIGNATURE_HEADER, LEGACY_SIGNATURE_HEADER);
        assert_eq!(SIGNATURE_HEADER, "X-Tango-Signature");
    }

    #[test]
    fn an_uppercase_signature_verifies() {
        let header = format!("t={T},v1={}", good().to_uppercase());
        assert_eq!(verify_signature(BODY, &header, &["s"], at(T)), Ok(()));
    }

    #[test]
    fn the_tolerance_is_configurable_and_zero_is_rejected() {
        let header = generate_signature_header(BODY, &["s"], T);
        assert_eq!(
            verify_signature(
                BODY,
                &header,
                &["s"],
                at(T + 600).tolerance_secs(600).unwrap()
            ),
            Ok(())
        );
        assert_eq!(
            verify_signature(
                BODY,
                &header,
                &["s"],
                at(T + 11).tolerance_secs(10).unwrap()
            ),
            Err(VerifyError::TimestampOutOfTolerance)
        );
        assert_eq!(
            VerifyOptions::default().tolerance_secs(0),
            Err(VerifyError::InvalidTolerance)
        );
        assert_eq!(
            Verifier::new("s").tolerance_secs(0),
            Err(VerifyError::InvalidTolerance)
        );
    }

    #[test]
    fn no_secrets_is_an_error() {
        let header = generate_signature_header(BODY, &["s"], T);
        let none: [&str; 0] = [];
        assert_eq!(
            verify_signature(BODY, &header, &none, at(T)),
            Err(VerifyError::NoSecrets)
        );
        assert_eq!(generate_signature_header(BODY, &none, T), format!("t={T}"));
    }

    #[test]
    fn the_system_clock_is_the_default() {
        let header = generate_signature_header(BODY, &["s"], unix_now_seconds());
        assert_eq!(
            verify_signature(BODY, &header, &["s"], VerifyOptions::default()),
            Ok(())
        );
        let stale = generate_signature_header(BODY, &["s"], T);
        assert_eq!(
            verify_signature(BODY, &stale, &["s"], VerifyOptions::default()),
            Err(VerifyError::TimestampOutOfTolerance)
        );
    }

    #[test]
    fn verifier_prefers_the_timestamped_header_and_never_downgrades_from_it() {
        let legacy = generate(BODY, "s");
        let verifier = Verifier::new("s").allow_legacy_signature(true);
        let bad = format!("t={T},v1=deadbeef");
        assert_eq!(
            verifier.verify_at(BODY, Some(&bad), Some(&legacy), T),
            Err(VerifyError::SignatureMismatch)
        );
        let stale = generate_signature_header(BODY, &["s"], T);
        assert_eq!(
            verifier.verify_at(BODY, Some(&stale), Some(&legacy), T + 301),
            Err(VerifyError::TimestampOutOfTolerance)
        );
    }

    #[test]
    fn verifier_ignores_the_legacy_header_unless_allowed() {
        let legacy = generate(BODY, "s");
        assert_eq!(
            Verifier::new("s").verify_at(BODY, None, Some(&legacy), T),
            Err(VerifyError::MissingHeader)
        );
    }

    #[test]
    fn verifier_legacy_fallback_tries_every_secret() {
        let verifier = Verifier::with_secrets(["new", "old"]).allow_legacy_signature(true);
        let from_old = generate(BODY, "old");
        assert_eq!(
            verifier.verify_at(BODY, None, Some(&from_old), T),
            Ok(SignatureScheme::Legacy)
        );
        let blank_new_header = Some("  ");
        assert_eq!(
            verifier.verify_at(BODY, blank_new_header, Some(&from_old), T),
            Ok(SignatureScheme::Legacy)
        );
        assert_eq!(
            verifier.verify_at(BODY, None, Some(&generate(BODY, "other")), T),
            Err(VerifyError::SignatureMismatch)
        );
        assert_eq!(
            verifier.verify_at(BODY, None, None, T),
            Err(VerifyError::MissingHeader)
        );
    }

    #[test]
    fn verifier_legacy_fallback_still_rejects_a_bad_configuration() {
        let legacy = generate(BODY, "s");
        let none: [&str; 0] = [];
        assert_eq!(
            Verifier::with_secrets(none)
                .allow_legacy_signature(true)
                .verify_at(BODY, None, Some(&legacy), T),
            Err(VerifyError::NoSecrets)
        );
    }

    #[test]
    fn verifier_applies_its_tolerance() {
        let header = generate_signature_header(BODY, &["s"], T);
        let verifier = Verifier::new("s").tolerance_secs(10).unwrap();
        assert_eq!(
            verifier.verify_at(BODY, Some(&header), None, T + 10),
            Ok(SignatureScheme::Timestamped)
        );
        assert_eq!(
            verifier.verify_at(BODY, Some(&header), None, T + 11),
            Err(VerifyError::TimestampOutOfTolerance)
        );
    }

    #[test]
    fn errors_display_distinct_messages() {
        let all = [
            VerifyError::MissingHeader,
            VerifyError::InvalidTimestamp,
            VerifyError::MissingSignature,
            VerifyError::TimestampOutOfTolerance,
            VerifyError::SignatureMismatch,
            VerifyError::InvalidTolerance,
            VerifyError::NoSecrets,
        ];
        let messages: std::collections::HashSet<String> =
            all.iter().map(ToString::to_string).collect();
        assert_eq!(messages.len(), all.len());
    }
}

#[cfg(all(test, feature = "http"))]
#[allow(deprecated)]
mod http_tests {
    use super::*;

    fn unix_now_seconds() -> i64 {
        i64::try_from(unix_now_millis() / 1000).unwrap()
    }

    fn request(headers: &[(&str, &str)], body: &[u8]) -> http::Request<Vec<u8>> {
        let mut builder = http::Request::builder().method("POST").uri("/hook");
        for (name, value) in headers {
            builder = builder.header(*name, *value);
        }
        builder.body(body.to_vec()).unwrap()
    }

    #[test]
    fn verify_request_checks_the_timestamped_header_against_the_body() {
        let body = br#"{"event_type":"alerts.contract.match"}"#;
        let header = generate_signature_header(body, &["secret"], unix_now_seconds());
        let signed = request(&[("x-tango-webhook-signature", &header)], body);
        assert!(verify_request(&signed, "secret"));
        assert!(!verify_request(&signed, "other"));
        let tampered = request(&[("x-tango-webhook-signature", &header)], b"tampered");
        assert!(!verify_request(&tampered, "secret"));
    }

    #[test]
    fn verify_request_does_not_fall_back_to_the_legacy_header() {
        let body = b"payload";
        let legacy_only = request(&[("x-tango-signature", &generate(body, "secret"))], body);
        assert!(!verify_request(&legacy_only, "secret"));
        assert_eq!(
            Verifier::new("secret").verify_request(&legacy_only),
            Err(VerifyError::MissingHeader)
        );
        assert_eq!(
            Verifier::new("secret")
                .allow_legacy_signature(true)
                .verify_request(&legacy_only),
            Ok(SignatureScheme::Legacy)
        );
    }

    #[test]
    fn verify_request_reads_both_headers_off_a_live_delivery() {
        let body = b"payload";
        let both = request(
            &[
                (
                    "x-tango-webhook-signature",
                    &generate_signature_header(body, &["secret"], unix_now_seconds()),
                ),
                ("x-tango-signature", &generate(body, "secret")),
            ],
            body,
        );
        assert_eq!(
            Verifier::new("secret")
                .allow_legacy_signature(true)
                .verify_request(&both),
            Ok(SignatureScheme::Timestamped)
        );
    }
}
