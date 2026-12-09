//! `FederalRegisterDocumentRecord`: Federal Register documents at `/api/federal_register/`.

use crate::models::de::shaped_record;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A Federal Register document: a rule, proposed rule, notice, or presidential document.
    ///
    /// Returned by [`Client::list_federal_register_documents`](crate::Client::list_federal_register_documents) and [`Client::get_federal_register_document`](crate::Client::get_federal_register_document).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct FederalRegisterDocumentRecord {
        /// The document's summary.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#abstract: Option<String>,

        /// The ACTION line, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub action: Option<String>,

        /// Issuing agencies — see `agencies`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub agencies: Option<Value>,

        /// The full text as HTML on federalregister.gov.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub body_html_url: Option<String>,

        /// CFR parts affected — see `cfr_references`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cfr_references: Option<Value>,

        /// Federal Register citation, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub citation: Option<String>,

        /// Where to submit a comment, usually on Regulations.gov.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub comment_url: Option<String>,

        /// When the comment period closes.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub comments_close_on: Option<String>,

        /// On a correction, identifies the document it corrects.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub correction_of: Option<String>,

        /// Corrections.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub corrections: Option<Value>,

        /// The document's DATES paragraph, as free text — not a date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub dates: Option<String>,

        /// Disposition notes on a presidential document.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub disposition_notes: Option<String>,

        /// Docket ids.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub docket_ids: Option<Value>,

        /// Regulations.gov dockets — see `dockets`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub dockets: Option<Value>,

        /// Federal Register document number, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub document_number: Option<String>,

        /// When the document takes effect.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub effective_on: Option<String>,

        /// Last page in the printed Federal Register.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub end_page: Option<i64>,

        /// Notes on an executive order.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub executive_order_notes: Option<String>,

        /// Executive order number, e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub executive_order_number: Option<String>,

        /// The document's page on federalregister.gov.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub html_url: Option<String>,

        /// Carried through from the Federal Register; rarely if ever populated.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub not_received_for_publication: Option<String>,

        /// Number of printed pages.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub page_length: Option<i64>,

        /// The printed PDF on govinfo.gov.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub pdf_url: Option<String>,

        /// Presidential document number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub presidential_document_number: Option<String>,

        /// Proclamation number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub proclamation_number: Option<String>,

        /// The public inspection PDF, filed before publication.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub public_inspection_pdf_url: Option<String>,

        /// Date the document was published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub publication_date: Option<String>,

        /// The full text as plain text on federalregister.gov.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub raw_text_url: Option<String>,

        /// Unified Agenda details keyed by RIN — see `regulation_id_number_info`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub regulation_id_number_info: Option<Value>,

        /// Regulation ID numbers.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub regulation_id_numbers: Option<Value>,

        /// The Regulations.gov record — see `regulations_dot_gov_info`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub regulations_dot_gov_info: Option<Value>,

        /// The document's Regulations.gov page.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub regulations_dot_gov_url: Option<String>,

        /// Designated significant under Executive Order 12866.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub significant: Option<bool>,

        /// Date a presidential document was signed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub signing_date: Option<String>,

        /// First page in the printed Federal Register.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub start_page: Option<i64>,

        /// Populated almost only on presidential documents: `Proclamation`, `Executive Order`, `Memorandum`, `Determination`, `Notice`, `Presidential Order`…
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub subtype: Option<String>,

        /// Document title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub title: Option<String>,

        /// The document's line in the daily table of contents.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub toc_doc: Option<String>,

        /// The table-of-contents subject heading it appears under.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub toc_subject: Option<String>,

        /// Topics.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub topics: Option<Value>,

        /// `Notice`, `Rule`, `Proposed Rule`, `Presidential Document`, `Correction`, `Sunshine Act Document` or `Uncategorized Document`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#type: Option<String>,

        /// Stable primary key and detail-lookup value, derived from `document_number` and `publication_date`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Federal Register volume.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub volume: Option<i64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
