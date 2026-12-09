//! `EbuyAccess` (`GET /api/ebuy/access/`) and `EbuyOpportunity` (an eBuy row of `GET /api/opportunities/`).

use crate::models::OpportunityRecord;
use chrono::{DateTime, Utc};
use serde::de::Error as _;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Whether the caller can read GSA eBuy requests.
///
/// Returned by [`Client::get_ebuy_access`](crate::Client::get_ebuy_access).
/// Without access, [`Client::list_ebuy_requests`](crate::Client::list_ebuy_requests) returns an empty page rather than an error, so this is how to tell "no access" from "no matches".
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct EbuyAccess {
    /// `true` when the caller can read eBuy requests.
    #[serde(default)]
    pub enabled: bool,

    /// Why access is off: `"tier_required"` (below the Pro plan) or `"no_contract_grant"` (no GSA schedule contract linked to the account). `None` when [`enabled`](Self::enabled) is true. `"tier_required"` wins when both apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,

    /// The caller's own linked GSA schedule contract numbers, sorted.
    #[serde(default)]
    pub contracts: Vec<String>,

    /// Forward-compatible bucket for any unrecognized fields the server adds.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// The `domain` value that marks an eBuy row on the opportunities list.
const EBUY_DOMAIN: &str = "ebuy";

/// A GSA eBuy request as a row of the opportunities list.
///
/// [`Client::list_opportunities`](crate::Client::list_opportunities) returns every row as an [`OpportunityRecord`], whose shape fits SAM rows; decode an eBuy row with [`EbuyOpportunity::from_opportunity`].
/// The rows from the eBuy listing (a `domain` of `ebuy` or `sam,ebuy` on the request) carry `domain: "ebuy"` and this fixed set of fields whatever `shape` asks for.
///
/// Every field except [`domain`](Self::domain) can be null. Unknown server-side fields fall through to [`extra`](Self::extra).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct EbuyOpportunity {
    /// Always `"ebuy"`, which is what tells an eBuy row apart from a SAM row in a combined listing.
    pub domain: String,

    /// eBuy request id (e.g. `RFQ1835158`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,

    /// Request type: `RFQ`, `RFP`, or `RFI`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_type: Option<String>,

    /// The request's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// The request's description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Set-aside type. Often null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_aside_type: Option<String>,

    /// Contract type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_type: Option<String>,

    /// Award method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub award_method: Option<String>,

    /// The buyer's own solicitation or reference number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_number: Option<String>,

    /// The buyer's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buyer_name: Option<String>,

    /// The buying department. Often null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buyer_department: Option<String>,

    /// The buying agency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buyer_agency: Option<String>,

    /// When the request was posted, read as UTC when the API sends no offset.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub posted_at: Option<DateTime<Utc>>,

    /// When the request closes, read as UTC when the API sends no offset.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub closes_at: Option<DateTime<Utc>>,

    /// Forward-compatible bucket for any unrecognized fields the server adds.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl EbuyOpportunity {
    /// Read a row of [`Client::list_opportunities`](crate::Client::list_opportunities) as an eBuy row.
    ///
    /// Returns `Ok(None)` when the row is not an eBuy row: its `domain` is anything other than `"ebuy"`, such as `"sam"` on a SAM row of a combined listing, or absent, as on every row of the plain SAM listing.
    /// `title` and `description` are the row's own typed fields; the other named fields come from its [`extra`](OpportunityRecord::extra), and every other `extra` key lands in this record's `extra`.
    /// Returns an error when a named field holds something other than a string or null, or `posted_at` or `closes_at` holds a string that isn't an ISO 8601 timestamp.
    ///
    /// ```no_run
    /// use tango::models::EbuyOpportunity;
    ///
    /// # fn run(page: tango::Page<tango::models::OpportunityRecord>) -> serde_json::Result<()> {
    /// for row in &page.results {
    ///     match EbuyOpportunity::from_opportunity(row)? {
    ///         Some(ebuy) => println!("eBuy {:?}: {:?}", ebuy.request_id, ebuy.title),
    ///         None => println!("SAM {:?}", row.title),
    ///     }
    /// }
    /// # Ok(()) }
    /// ```
    pub fn from_opportunity(row: &OpportunityRecord) -> serde_json::Result<Option<Self>> {
        if row.extra.get("domain").and_then(Value::as_str) != Some(EBUY_DOMAIN) {
            return Ok(None);
        }
        let mut extra = row.extra.clone();
        extra.remove("domain");
        // OpportunityRecord types `title` and `description`, so either key is in `extra` only when its value didn't fit, and `take_text` rejects it.
        let title = take_text(&mut extra, "title")?.or_else(|| row.title.clone());
        let description = take_text(&mut extra, "description")?.or_else(|| row.description.clone());
        Ok(Some(Self {
            domain: EBUY_DOMAIN.to_string(),
            request_id: take_text(&mut extra, "request_id")?,
            request_type: take_text(&mut extra, "request_type")?,
            title,
            description,
            set_aside_type: take_text(&mut extra, "set_aside_type")?,
            contract_type: take_text(&mut extra, "contract_type")?,
            award_method: take_text(&mut extra, "award_method")?,
            reference_number: take_text(&mut extra, "reference_number")?,
            buyer_name: take_text(&mut extra, "buyer_name")?,
            buyer_department: take_text(&mut extra, "buyer_department")?,
            buyer_agency: take_text(&mut extra, "buyer_agency")?,
            posted_at: take_timestamp(&mut extra, "posted_at")?,
            closes_at: take_timestamp(&mut extra, "closes_at")?,
            extra,
        }))
    }
}

/// Remove `key` from `extra` and read it as an optional string.
fn take_text(extra: &mut HashMap<String, Value>, key: &str) -> serde_json::Result<Option<String>> {
    match extra.remove(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(other) => Err(serde_json::Error::custom(format!(
            "eBuy row field `{key}`: expected a string or null, got {other}"
        ))),
    }
}

/// Remove `key` from `extra` and read it as an optional UTC timestamp.
fn take_timestamp(
    extra: &mut HashMap<String, Value>,
    key: &str,
) -> serde_json::Result<Option<DateTime<Utc>>> {
    take_text(extra, key)?
        .filter(|text| !text.trim().is_empty())
        .map(|text| crate::models::de::parse_datetime(&text))
        .transpose()
        .map_err(|e| serde_json::Error::custom(format!("eBuy row field `{key}`: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn utc(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .expect("rfc3339")
            .with_timezone(&Utc)
    }

    fn ebuy(v: Value) -> serde_json::Result<Option<EbuyOpportunity>> {
        let row: OpportunityRecord = serde_json::from_value(v).expect("decode the row");
        EbuyOpportunity::from_opportunity(&row)
    }

    #[test]
    fn decodes_every_named_field_and_keeps_unknown_keys_in_extra() {
        let op = ebuy(json!({
            "domain": "ebuy",
            "request_id": "RFQ1835158",
            "request_type": "RFQ",
            "title": "Cloud migration support",
            "description": "Migrate three workloads.",
            "set_aside_type": "Small Business",
            "contract_type": "Firm Fixed Price",
            "award_method": "Best Value",
            "reference_number": "47QTCA-26-Q-0001",
            "buyer_name": "Jane Buyer",
            "buyer_department": "General Services Administration",
            "buyer_agency": "Federal Acquisition Service",
            "posted_at": "2026-11-02T14:30:00Z",
            "closes_at": "2026-11-20T21:00:00Z",
            "new_field": {"nested": true}
        }))
        .expect("decode")
        .expect("ebuy row");
        assert_eq!(
            op,
            EbuyOpportunity {
                domain: "ebuy".into(),
                request_id: Some("RFQ1835158".into()),
                request_type: Some("RFQ".into()),
                title: Some("Cloud migration support".into()),
                description: Some("Migrate three workloads.".into()),
                set_aside_type: Some("Small Business".into()),
                contract_type: Some("Firm Fixed Price".into()),
                award_method: Some("Best Value".into()),
                reference_number: Some("47QTCA-26-Q-0001".into()),
                buyer_name: Some("Jane Buyer".into()),
                buyer_department: Some("General Services Administration".into()),
                buyer_agency: Some("Federal Acquisition Service".into()),
                posted_at: Some(utc("2026-11-02T14:30:00Z")),
                closes_at: Some(utc("2026-11-20T21:00:00Z")),
                extra: HashMap::from([("new_field".into(), json!({"nested": true}))]),
            }
        );
    }

    #[test]
    fn null_fields_decode_as_none() {
        let op = ebuy(json!({
            "domain": "ebuy",
            "request_id": "RFQ1",
            "title": null,
            "set_aside_type": null,
            "buyer_department": null,
            "posted_at": null,
            "closes_at": null
        }))
        .expect("decode")
        .expect("ebuy row");
        assert_eq!(op.request_id.as_deref(), Some("RFQ1"));
        assert!(op.title.is_none());
        assert!(op.set_aside_type.is_none());
        assert!(op.buyer_department.is_none());
        assert!(op.posted_at.is_none());
        assert!(op.closes_at.is_none());
        assert!(op.extra.is_empty());
    }

    #[test]
    fn sam_and_undomained_rows_are_not_ebuy_rows() {
        for v in [
            json!({"domain": "sam", "notice_id": "n-1", "title": "Janitorial services"}),
            json!({"opportunity_id": "o-1", "title": "Janitorial services"}),
            json!({"domain": null, "title": "Janitorial services"}),
        ] {
            assert!(ebuy(v).expect("not an error").is_none());
        }
    }

    #[test]
    fn a_title_reads_as_the_opportunity_row_reads_it() {
        let op = ebuy(json!({"domain": "ebuy", "title": 42}))
            .expect("decode")
            .expect("ebuy row");
        assert_eq!(op.title.as_deref(), Some("42"));
    }

    #[test]
    fn a_named_field_that_is_not_text_is_an_error() {
        for v in [
            json!({"domain": "ebuy", "request_id": 42}),
            json!({"domain": "ebuy", "closes_at": ["2026-11-20"]}),
            json!({"domain": "ebuy", "closes_at": "next Friday"}),
            json!({"domain": "ebuy", "title": {"text": "Cloud migration"}}),
        ] {
            assert!(ebuy(v).is_err());
        }
    }
}
