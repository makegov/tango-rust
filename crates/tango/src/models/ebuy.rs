//! `EbuyRequestRecord` (`/api/ebuy/requests/`), `EbuyAccess` (`GET /api/ebuy/access/`), and `EbuyOpportunity` (an eBuy row of `GET /api/opportunities/`).

use crate::models::de::shaped_record;
use crate::models::{OpportunityRecord, OrganizationOfficePayload};
use crate::Record;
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

    /// When the request was posted, as an ISO 8601 datetime string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posted_at: Option<String>,

    /// When the request closes, as an ISO 8601 datetime string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closes_at: Option<String>,

    /// Forward-compatible bucket for any unrecognized fields the server adds.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl EbuyOpportunity {
    /// Decode a row of [`Client::list_opportunities`](crate::Client::list_opportunities) as an eBuy row.
    ///
    /// Returns `Ok(None)` for a SAM row, and an error when the row says `domain: "ebuy"` but a named field has an unexpected type.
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
        match serde_json::to_value(row)? {
            Value::Object(map) => Self::from_record(&map),
            _ => Ok(None),
        }
    }

    /// Decode a raw opportunities row as an eBuy row.
    ///
    /// Returns `Ok(None)` when the row is not an eBuy row: its `domain` is anything other than `"ebuy"`, such as `"sam"` on a SAM row of a combined listing, or absent, as on every row of the plain SAM listing.
    /// Returns an error when the row says `domain: "ebuy"` but a named field has an unexpected type.
    ///
    pub fn from_record(record: &Record) -> serde_json::Result<Option<Self>> {
        if record.get("domain").and_then(Value::as_str) != Some(EBUY_DOMAIN) {
            return Ok(None);
        }
        serde_json::from_value(Value::Object(record.clone())).map(Some)
    }
}

shaped_record! {
    /// A GSA eBuy request (RFQ, RFP, or RFI).
    ///
    /// Returned by [`Client::list_ebuy_requests`](crate::Client::list_ebuy_requests) and [`Client::get_ebuy_request`](crate::Client::get_ebuy_request).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EbuyRequestRecord {
        /// Addresses.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub addresses: Option<Value>,

        /// Number of amendments.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub amendment_count: Option<i64>,

        /// Amendments.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub amendments: Option<Value>,

        /// Documents ever observed on the request — see Attachments.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub attachment_count: Option<i64>,

        /// The `attachments` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub attachments: Option<Vec<EbuyAttachment>>,

        /// EBuy's award-method value, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_method: Option<String>,

        /// The buying department's name as eBuy gives it.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub buyer_agency: Option<String>,

        /// The buying agency's numeric code, where eBuy supplies one.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub buyer_agency_code: Option<String>,

        /// The buying officer's email.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub buyer_email: Option<String>,

        /// The buying officer's name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub buyer_name: Option<String>,

        /// The buying officer's eBuy account id — a stable buyer identity across requests.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub buyer_user_id: Option<String>,

        /// When the request was cancelled, if it was.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cancel_date: Option<String>,

        /// The buyer's response deadline.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub close_date: Option<String>,

        /// EBuy's commercial-item indicator.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub commercial_type: Option<String>,

        /// EBuy's contract-type value, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_type: Option<String>,

        /// The request's full description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Whether the request's detail page was captured — see Detail and list captures.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub detail_fetched: Option<bool>,

        /// When Tango first observed the request.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub first_seen: Option<String>,

        /// Whether the request is for follow-on work.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub follow_on: Option<bool>,

        /// When the request was issued.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub issue_date: Option<String>,

        /// When the request was last modified in eBuy.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_mod_date: Option<String>,

        /// When Tango last observed the request.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_seen: Option<String>,

        /// Line items.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub line_items: Option<Value>,

        /// Links ever observed on the request.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub link_count: Option<i64>,

        /// Amendment version as eBuy's request list reports it.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub mod_version: Option<i64>,

        /// Ordering contracting officer's activity address code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub oco_aac: Option<String>,

        /// Ordering contracting officer's agency.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub oco_agency: Option<String>,

        /// Ordering contracting officer's name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub oco_name: Option<String>,

        /// Ordering contracting officer's phone.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub oco_phone: Option<String>,

        /// Ordering contracting officer's title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub oco_title: Option<String>,

        /// Contract specialist's activity address code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ocs_aac: Option<String>,

        /// Contract specialist's agency.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ocs_agency: Option<String>,

        /// Contract specialist's name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ocs_name: Option<String>,

        /// Contract specialist's phone.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ocs_phone: Option<String>,

        /// Contract specialist's title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ocs_title: Option<String>,

        /// The buying office resolved to the canonical 7-key office payload; `null` when the buyer is not a federal agency Tango can resolve.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<OrganizationOfficePayload>,

        /// Period of performance end, where given.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub pop_end_date: Option<String>,

        /// Period of performance start, where given.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub pop_start_date: Option<String>,

        /// Number of question-and-answer documents.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub qa_document_count: Option<i64>,

        /// The buying office's own solicitation or reference number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub reference_number: Option<String>,

        /// `RFQ`, `RFP` or `RFI`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub request_type: Option<String>,

        /// The eBuy request id, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub rfq_id: Option<String>,

        /// The GSA schedule the request was posted under.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub schedule: Option<String>,

        /// The Special Item Number the request was posted under.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sin: Option<String>,

        /// Whether the request is a sources-sought notice.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_sought: Option<bool>,

        /// `Open` or `Cancelled` as supplied — frozen; see `status` is frozen.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub status: Option<String>,

        /// Request title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub title: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `attachments` expand on an [`EbuyRequestRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EbuyAttachment {
        /// Doc name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub doc_name: Option<String>,

        /// Doc path.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub doc_path: Option<String>,

        /// Doc seq num.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub doc_seq_num: Option<i64>,

        /// Doc session date (ISO 8601 timestamp).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub doc_session_date: Option<String>,

        /// Doc type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub doc_type: Option<i64>,

        /// Extracted text.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extracted_text: Option<String>,

        /// Is link.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_link: Option<bool>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record(v: Value) -> Record {
        v.as_object().cloned().expect("object")
    }

    #[test]
    fn decodes_every_named_field_and_keeps_unknown_keys_in_extra() {
        let r = record(json!({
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
        }));
        let op = EbuyOpportunity::from_record(&r)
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
                posted_at: Some("2026-11-02T14:30:00Z".into()),
                closes_at: Some("2026-11-20T21:00:00Z".into()),
                extra: HashMap::from([("new_field".into(), json!({"nested": true}))]),
            }
        );
    }

    #[test]
    fn null_fields_decode_as_none() {
        let r = record(json!({
            "domain": "ebuy",
            "request_id": "RFQ1",
            "set_aside_type": null,
            "buyer_department": null,
            "posted_at": null,
            "closes_at": null
        }));
        let op = EbuyOpportunity::from_record(&r)
            .expect("decode")
            .expect("ebuy row");
        assert_eq!(op.request_id.as_deref(), Some("RFQ1"));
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
            assert!(EbuyOpportunity::from_record(&record(v))
                .expect("not an error")
                .is_none());
        }
    }

    #[test]
    fn wrong_typed_field_on_an_ebuy_row_is_an_error() {
        let r = record(json!({"domain": "ebuy", "title": 42}));
        assert!(EbuyOpportunity::from_record(&r).is_err());
    }
}
