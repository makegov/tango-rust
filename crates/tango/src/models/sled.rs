//! State and local (SLED) records: solicitations and forecasts under `/api/sled/`.

use crate::models::de::shaped_record;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A state or local (SLED) solicitation.
    ///
    /// Returned by [`Client::list_sled_opportunities`](crate::Client::list_sled_opportunities) and [`Client::get_sled_opportunity`](crate::Client::get_sled_opportunity).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct SledOpportunityRecord {
        /// The buying body as raw published text.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency: Option<String>,

        /// Advertised documents.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub attachments: Option<Vec<SledAttachment>>,

        /// Parsed bid-opening date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub bid_opening_date: Option<String>,

        /// The portal's own bid-opening string, verbatim.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub bid_opening_raw: Option<String>,

        /// `{scheme, code}` entries over `nigp`, `unspsc`, `naics`, `text`, `unknown`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub category_codes: Option<Value>,

        /// Buyer contact.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub contact: Option<SledContact>,

        /// When a complete crawl of the portal first found the solicitation gone, stamped only if that was before its deadline.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub delisted_at: Option<String>,

        /// Free-text description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// When Tango first observed the solicitation.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub first_seen_at: Option<String>,

        /// Whether the solicitation advertises at least one document.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub has_documents: Option<bool>,

        /// Level of government: `state`, `local` or `education`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub jurisdiction: Option<String>,

        /// When Tango observed the newest substantive change.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_change_seen_at: Option<String>,

        /// The most recent scrape that observed it at all.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_seen_at: Option<String>,

        /// Denormalized counts.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub meta: Option<SledMeta>,

        /// When the Tango row last changed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub modified: Option<String>,

        /// Tango-minted stable primary key; the detail lookup value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub opportunity_id: Option<String>,

        /// The buyer.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<SledOpportunityOrganization>,

        /// When the portal published it, where it publishes a date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub posted_date: Option<String>,

        /// The platform's unparsed payload.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub raw: Option<Value>,

        /// Current response deadline.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub response_deadline: Option<String>,

        /// The first deadline ever observed, which is what makes a moved deadline legible.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub response_deadline_original: Option<String>,

        /// Observed amendment history.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub revisions: Option<Vec<SledRevision>>,

        /// The passage that matched, injected only under `?search=` and only on rows that matched on their description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub snippet: Option<String>,

        /// The number a human would quote.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_number: Option<String>,

        /// `rfp`, `ifb`, `rfq`, `rfi`, `itb`, `sole_source`, `grant` or `other`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_type: Option<String>,

        /// Where the type came from: `portal`, `title`, `description` or `none`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_type_source: Option<String>,

        /// The portal's own status word, frozen at last capture.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_status: Option<String>,

        /// Link to the solicitation on its own portal.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_url: Option<String>,

        /// Two-letter state or territory code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state: Option<String>,

        /// Tango-derived liveness: `open`, `closed`, `awarded`, `cancelled`, `unknown`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub status: Option<String>,

        /// When Tango last recomputed `status`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub status_computed_at: Option<String>,

        /// Which input decided `status`: `deadline_future`, `deadline_past`, `no_deadline`, `source_terminal`, `delisted`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub status_reason: Option<String>,

        /// Solicitation title.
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
    /// The `attachments` expand on a [`SledOpportunityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct SledAttachment {
        /// Characters extracted.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub char_count: Option<i64>,

        /// Content checksum.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub checksum: Option<String>,

        /// Whether the document was retrieved.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub download_status: Option<String>,

        /// File extension.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extension: Option<String>,

        /// The document's extracted body.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extracted_text: Option<String>,

        /// `completed`, `empty` or `failed`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extraction_status: Option<String>,

        /// When Tango first observed this document on the record.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub first_seen_at: Option<String>,

        /// The stored object's checksum disagrees with what this record advertised — another solicitation's bytes under the same key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_contested: Option<bool>,

        /// An auto-generated portal cover sheet rather than a document the agency wrote.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_generated_summary: Option<bool>,

        /// Guessed from the extension; the extraction pass sniffs the bytes regardless.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub mime_type: Option<String>,

        /// File name as advertised.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Page count, where the format has pages.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub pages: Option<i64>,

        /// The stored object's size.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub size_bytes: Option<i64>,

        /// Words extracted.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub word_count: Option<i64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `contact` expand on a [`SledOpportunityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct SledContact {
        /// Buyer contact email, as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub email: Option<String>,

        /// Buyer contact name, as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Buyer contact phone, as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub phone: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `meta` expand on a [`SledOpportunityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct SledMeta {
        /// Documents the record holds, excluding auto-generated cover sheets.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub attachment_count: Option<i64>,

        /// Jurisdiction declared.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub jurisdiction_declared: Option<bool>,

        /// Whether the portal's own amendment marker moved at the emission behind `last_change_seen_at`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_change_source_declared: Option<bool>,

        /// Kind of the newest substantive revision.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_revision_kind: Option<String>,

        /// Substantive revisions, excluding `enrichment`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub revision_count: Option<i64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `organization` expand on a [`SledOpportunityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct SledOpportunityOrganization {
        /// The buying body as raw published text.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency: Option<String>,

        /// `state`, `local` or `education`; null where the portal cannot distinguish.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub level: Option<String>,

        /// Two-letter state or territory code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `revisions` expand on a [`SledOpportunityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct SledRevision {
        /// Which fields moved.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub changed_fields: Option<Vec<String>>,

        /// The per-field before and after.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub changes: Option<Value>,

        /// `deadline_change`, `status_change`, `documents_added`, `documents_removed`, `documents_replaced`, `title_change`, `content_change` — plus…
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub kind: Option<String>,

        /// The scrape that saw this change.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub observed_at: Option<String>,

        /// 1-based within the record; what to page the history by.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub sequence: Option<i64>,

        /// `true` only where a portal's own amendment marker changed at this emission — about 5% of revisions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_declared: Option<bool>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// A state or local (SLED) procurement forecast.
    ///
    /// Returned by [`Client::list_sled_forecasts`](crate::Client::list_sled_forecasts) and [`Client::get_sled_forecast`](crate::Client::get_sled_forecast).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct SledForecastRecord {
        /// The buying body as raw published text.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency: Option<String>,

        /// `name`, `email`, `phone`, as published.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub contact: Option<SledContact>,

        /// The number the state expects to award under, where it publishes one in advance.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_number: Option<String>,

        /// Expected term as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_term: Option<String>,

        /// Delivery or performance location as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub delivery_location: Option<String>,

        /// Free-text description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// The start of the published quarter, not a posting date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub estimated_advertisement_date: Option<String>,

        /// The portal's own words, verbatim — e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub estimated_advertisement_raw: Option<String>,

        /// `min`, `max`, `raw`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub estimated_value: Option<SledEstimatedValue>,

        /// When Tango first observed the forecast.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub first_seen_at: Option<String>,

        /// Tango-minted stable primary key; the detail lookup value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub forecast_id: Option<String>,

        /// Whether the forecast advertises at least one document.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub has_documents: Option<bool>,

        /// Incumbent vendor name as published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub incumbent_name: Option<String>,

        /// The most recent scrape that observed it.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_seen_at: Option<String>,

        /// Published MBE/DBE participation goal.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub mbe_dbe_goal: Option<String>,

        /// When the Tango row last changed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub modified: Option<String>,

        /// `state`, `level`, `agency` — narrower than a solicitation's, since the forecast feed carries no sub-state jurisdiction.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<SledForecastOrganization>,

        /// The portal's own category word, passed through verbatim.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub procurement_category: Option<String>,

        /// The portal's own method word, passed through verbatim.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub procurement_method: Option<String>,

        /// The platform's unparsed payload.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub raw: Option<Value>,

        /// The portal's own status word, where it publishes one.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_status: Option<String>,

        /// Link to the forecast on its own portal.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_url: Option<String>,

        /// Two-letter state code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state: Option<String>,

        /// Forecast title.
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
    /// The `estimated_value` expand on a [`SledForecastRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct SledEstimatedValue {
        /// High end.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub max: Option<f64>,

        /// Low end of the published award band.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub min: Option<f64>,

        /// The portal's free-text award band, preserved verbatim.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub raw: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `organization` expand on a [`SledForecastRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct SledForecastOrganization {
        /// Agency.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency: Option<String>,

        /// Level.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub level: Option<String>,

        /// State.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
