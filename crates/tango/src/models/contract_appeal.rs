//! `ContractAppealRecord`: board of contract appeals decisions at `/api/contract_appeals/`.

use crate::models::de::shaped_record;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A Contract Disputes Act appeal decision from a board of contract appeals.
    /// These are disputes under a contract already awarded, not bid protests; those are [`ProtestRecord`](crate::models::ProtestRecord).
    ///
    /// Returned by [`Client::list_contract_appeals`](crate::Client::list_contract_appeals) and [`Client::get_contract_appeal`](crate::Client::get_contract_appeal).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct ContractAppealRecord {
        /// The contractor bringing the appeal.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub appellant: Option<String>,

        /// Deciding board: `"cbca"` (civilian) or `"asbca"` (defense).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub board: Option<String>,

        /// ISO date the decision issued.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub decision_date: Option<String>,

        /// The decision date exactly as the board published it, before parsing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub decision_date_raw: Option<String>,

        /// Whether [`decision_date`](Self::decision_date) was reconstructed rather than parsed straight from [`decision_date_raw`](Self::decision_date_raw).
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub decision_date_repaired: Option<bool>,

        /// The full text of the decision, on an Enterprise plan.
        /// Below Enterprise the key is ABSENT rather than null, so `None` here means "not served" and never "the decision has no text" — [`text_status`](Self::text_status) and [`text_char_count`](Self::text_char_count) answer that question at every plan.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub decision_text: Option<String>,

        /// Normalized decision kind.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub decision_type: Option<String>,

        /// The decision kind exactly as the board published it, before normalization.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub decision_type_raw: Option<String>,

        /// Every docket number the decision resolves.
        /// A consolidated decision carries several, which is why this is a list and the `docket` filter matches any member.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub docket_numbers: Option<Vec<String>>,

        /// The docket string exactly as the board published it, before parsing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub docket_raw: Option<String>,

        /// Where the docket numbers were read from.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub docket_source: Option<String>,

        /// The board's identifier for the decision document.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub document_id: Option<String>,

        /// Timestamp Tango first saw the decision on a listing page.
        /// The polling primitive: everything new since your last call.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub first_listed_at: Option<String>,

        /// The judge who wrote the decision.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub judge: Option<String>,

        /// Whether the decision is still on a current board listing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub listed: Option<bool>,

        /// Link to the board listing page the decision was found on.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub listing_url: Option<String>,

        /// Year of the board listing page.
        /// A board files a decision under the year it publishes the listing, which is not always the year it decided.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub listing_year: Option<i64>,

        /// Character count of the extracted decision text.
        /// Readable at every plan, so a caller can size a decision without being entitled to read it.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub text_char_count: Option<i64>,

        /// State of the decision's text extraction.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub text_status: Option<String>,

        /// Link to the decision document on the board's own site.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub url: Option<String>,

        /// Tango identifier for the decision, and the path segment [`Client::get_contract_appeal`](crate::Client::get_contract_appeal) takes.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
