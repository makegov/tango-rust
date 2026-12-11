//! The deprecated body-only `X-Tango-Signature: sha256=<hex>` header.

#![allow(deprecated)]

use crate::{hmac_sha256, SIGNATURE_PREFIX};
use subtle::ConstantTimeEq;

/// Compute the legacy wire-format signature for `body` keyed by `secret`.
///
/// Returns a string of the form `"sha256=<lowercase hex>"`, the value of the deprecated [`LEGACY_SIGNATURE_HEADER`](crate::LEGACY_SIGNATURE_HEADER). The hex digest is 64 characters long (32 bytes of HMAC-SHA256 output).
///
/// # Examples
///
/// ```
/// # #![allow(deprecated)]
/// use tango_webhooks::generate;
///
/// let sig = generate(b"hello", "shh");
/// assert_eq!(
///     sig,
///     "sha256=0e396369ee043c5b6b922743631745b2249cf7cb2c4722e61e802447d5d14c70",
/// );
/// ```
#[deprecated(
    since = "0.6.0",
    note = "X-Tango-Signature has no timestamp; sign with `generate_signature_header`"
)]
#[must_use]
pub fn generate(body: &[u8], secret: &str) -> String {
    let digest = hmac_sha256(secret, &[body]);
    let mut out = String::with_capacity(SIGNATURE_PREFIX.len() + digest.len() * 2);
    out.push_str(SIGNATURE_PREFIX);
    out.push_str(&hex::encode(digest));
    out
}

/// Verify that `header` is a valid legacy `X-Tango-Signature` value for `body` keyed by `secret`.
///
/// Returns `false` for absent, malformed, or mismatched headers and never panics. The comparison is constant-time on the decoded digest bytes. Accepts both the canonical `"sha256=<hex>"` form and a bare hex string.
///
/// The legacy header carries no timestamp, so a captured delivery verifies forever, and it is always signed with the endpoint's current secret only, so it gets no overlap window during a rotation. Verify [`TIMESTAMPED_SIGNATURE_HEADER`](crate::TIMESTAMPED_SIGNATURE_HEADER) with [`verify_signature`](crate::verify_signature) or a [`Verifier`](crate::Verifier) instead.
///
/// # Examples
///
/// ```
/// # #![allow(deprecated)]
/// use tango_webhooks::{generate, verify};
///
/// let body = b"payload";
/// let header = generate(body, "secret");
/// assert!(verify(body, &header, "secret"));
/// assert!(!verify(body, &header, "wrong-secret"));
/// assert!(!verify(b"tampered", &header, "secret"));
/// assert!(!verify(body, "", "secret"));
/// ```
#[deprecated(
    since = "0.6.0",
    note = "X-Tango-Signature has no timestamp and no rotation overlap; verify X-Tango-Webhook-Signature with `verify_signature` or `Verifier`"
)]
#[must_use]
pub fn verify(body: &[u8], header: &str, secret: &str) -> bool {
    verify_legacy(body, header, secret)
}

pub(crate) fn verify_legacy(body: &[u8], header: &str, secret: &str) -> bool {
    let Some(parsed) = parse(header) else {
        return false;
    };
    if parsed.algorithm != "sha256" {
        return false;
    }
    let Ok(actual) = hex::decode(&parsed.signature) else {
        return false;
    };
    let expected = hmac_sha256(secret, &[body]);
    // Lengths are not secret, so this check may short-circuit.
    if actual.len() != expected.len() {
        return false;
    }
    expected.ct_eq(&actual).into()
}

/// The decomposed form of a legacy [`LEGACY_SIGNATURE_HEADER`](crate::LEGACY_SIGNATURE_HEADER) value.
///
/// Returned by [`parse`]. `algorithm` is always lowercase; `signature` is the raw lowercase hex digest with no prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSignature {
    /// The signing algorithm (always `"sha256"` today).
    pub algorithm: String,
    /// The lowercase hex digest, without any `sha256=` prefix.
    pub signature: String,
}

/// Decompose a legacy [`LEGACY_SIGNATURE_HEADER`](crate::LEGACY_SIGNATURE_HEADER) value.
///
/// Accepts both the canonical `"sha256=<hex>"` form and a bare hex string; in the bare-hex case `algorithm` defaults to `"sha256"`. Returns `None` for empty, malformed, or non-hex inputs. For the current header, use [`parse_signature_header`](crate::parse_signature_header).
///
/// # Examples
///
/// ```
/// # #![allow(deprecated)]
/// use tango_webhooks::parse;
///
/// let canonical = parse("sha256=0e396369ee043c5b6b922743631745b2249cf7cb2c4722e61e802447d5d14c70")
///     .expect("canonical form parses");
/// assert_eq!(canonical.algorithm, "sha256");
/// assert_eq!(canonical.signature.len(), 64);
///
/// let bare = parse("0e396369ee043c5b6b922743631745b2249cf7cb2c4722e61e802447d5d14c70")
///     .expect("bare hex parses");
/// assert_eq!(bare.algorithm, "sha256");
///
/// assert!(parse("").is_none());
/// assert!(parse("   ").is_none());
/// assert!(parse("sha256=").is_none());
/// assert!(parse("sha256=zzzz").is_none());
/// assert!(parse("not-hex").is_none());
/// ```
#[deprecated(
    since = "0.6.0",
    note = "parses the legacy X-Tango-Signature header; use `parse_signature_header`"
)]
#[must_use]
pub fn parse(header: &str) -> Option<ParsedSignature> {
    let stripped = header.trim();
    if stripped.is_empty() {
        return None;
    }

    let (alg, sig) = match stripped.find('=') {
        Some(0) => return None,
        Some(i) => (&stripped[..i], &stripped[i + 1..]),
        None => ("sha256", stripped),
    };

    if sig.is_empty() || !sig.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }

    Some(ParsedSignature {
        algorithm: alg.to_ascii_lowercase(),
        signature: sig.to_ascii_lowercase(),
    })
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    /// HMAC-SHA256 of `"hello"` with secret `"shh"`, the vector the Go, Node, and Python SDKs share.
    const KNOWN_VECTOR: &str =
        "sha256=0e396369ee043c5b6b922743631745b2249cf7cb2c4722e61e802447d5d14c70";

    #[test]
    fn generate_matches_known_vector() {
        assert_eq!(generate(b"hello", "shh"), KNOWN_VECTOR);
    }

    #[test]
    fn verify_roundtrip() {
        let body = br#"{"event":"contract.updated","id":"123"}"#;
        let header = generate(body, "topsecret");
        assert!(verify(body, &header, "topsecret"));
    }

    #[test]
    fn verify_rejects_wrong_secret() {
        let body = b"payload";
        let header = generate(body, "right");
        assert!(!verify(body, &header, "wrong"));
    }

    #[test]
    fn verify_rejects_tampered_body() {
        let body = b"original";
        let header = generate(body, "secret");
        assert!(!verify(b"tampered", &header, "secret"));
    }

    #[test]
    fn verify_rejects_malformed_headers() {
        let body = b"body";
        for h in [
            "",
            "    ",
            "sha256=",
            "sha256=zzz",
            "md5=abc",
            "not-hex",
            "=abc",
            "sha256=0e39",
            "sha256=0e3",
        ] {
            assert!(
                !verify(body, h, "secret"),
                "verify unexpectedly accepted malformed header {h:?}",
            );
        }
    }

    #[test]
    fn verify_rejects_the_timestamped_header_value() {
        let body = b"{}";
        let header = crate::generate_signature_header(body, &["s"], 1_700_000_000);
        assert!(!verify(body, &header, "s"));
    }

    #[test]
    fn verify_accepts_bare_hex() {
        let body = b"payload";
        let with_prefix = generate(body, "s");
        let bare = with_prefix.strip_prefix(SIGNATURE_PREFIX).unwrap();
        assert!(verify(body, bare, "s"));
    }

    #[test]
    fn verify_is_case_insensitive_on_hex() {
        let body = b"payload";
        let upper = generate(body, "secret").to_uppercase();
        assert!(verify(body, &upper, "secret"));
    }

    #[test]
    fn parse_accepts_canonical_and_bare_forms() {
        let digest = "0e396369ee043c5b6b922743631745b2249cf7cb2c4722e61e802447d5d14c70";
        let canonical = parse(KNOWN_VECTOR).unwrap();
        assert_eq!(canonical.algorithm, "sha256");
        assert_eq!(canonical.signature, digest);
        assert_eq!(parse(digest).unwrap(), canonical);
    }

    #[test]
    fn parse_normalizes_case_and_whitespace() {
        let p = parse("   SHA256=DEADBEEF   ").unwrap();
        assert_eq!(p.algorithm, "sha256");
        assert_eq!(p.signature, "deadbeef");
    }

    #[test]
    fn parse_rejects_empty_and_malformed() {
        for h in [
            "",
            "   ",
            "sha256=",
            "=deadbeef",
            "sha256=zzzz",
            "sha256=dead beef",
            "not-hex",
        ] {
            assert!(parse(h).is_none(), "parse accepted {h:?}");
        }
    }

    #[test]
    fn parse_preserves_non_sha256_algorithm_that_verify_rejects() {
        let p = parse("md5=deadbeef").unwrap();
        assert_eq!(p.algorithm, "md5");
        assert!(!verify(b"body", "md5=deadbeef", "secret"));
    }

    #[test]
    fn the_header_name_is_x_tango_signature() {
        assert_eq!(crate::LEGACY_SIGNATURE_HEADER, "X-Tango-Signature");
    }
}
