//! `OpportunityRecord` and `NoticeRecord`: SAM.gov contract opportunities at `/api/opportunities/` and `/api/notices/`.

use crate::models::de::shaped_record;
use crate::models::{AgencyRecord, CodeDescription, DepartmentRecord, OrganizationOfficePayload};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A SAM.gov contract opportunity: every notice for one solicitation, rolled up.
    ///
    /// Returned by [`Client::list_opportunities`](crate::Client::list_opportunities) and [`Client::get_opportunity`](crate::Client::get_opportunity).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OpportunityRecord {
        /// Whether the opportunity is active.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub active: Option<bool>,

        /// The `agency` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub agency: Option<AgencyRecord>,

        /// Agency code associated with the opportunity (when available).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_id: Option<String>,

        /// Archive date for the opportunity (derived from SAM.gov notice archive metadata when present).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub archive_date: Option<String>,

        /// The `attachments` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub attachments: Option<Vec<OpportunityAttachment>>,

        /// Award amount from the opportunity's own award notice, as SAM publishes it (a string, not a number).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_amount: Option<String>,

        /// On a solicitation, the total number of award opportunities linked back to it (not capped).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_count: Option<i64>,

        /// Award date from the opportunity's own award notice.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Award number when awarded.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_number: Option<String>,

        /// `true` when the opportunity carries an award number or has award notices linked back to it.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub awarded: Option<bool>,

        /// Awardee name from the opportunity's own award notice.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee: Option<String>,

        /// Awardee UEI from the opportunity's own award notice.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee_uei: Option<String>,

        /// On a solicitation, up to ten of the most recent linked awards.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awards: Option<Vec<OpportunityAward>>,

        /// The `department` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub department: Option<DepartmentRecord>,

        /// Department code associated with the opportunity (when available).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub department_id: Option<i64>,

        /// Opportunity description (from latest notice).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// First notice date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub first_notice_date: Option<String>,

        /// Last notice date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_notice_date: Option<String>,

        /// The `latest_notice` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub latest_notice: Option<LatestNotice>,

        /// The Tango `notice_id` of the latest notice associated with this opportunity (when available).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub latest_notice_id: Option<String>,

        /// Metadata: `notices_count`, `attachments_count`, `files_count`, `links_count`, `notice_type`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub meta: Option<OpportunityMeta>,

        /// NAICS code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub naics_code: Option<i64>,

        /// The `notice_history` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub notice_history: Option<Vec<NoticeHistoryEntry>>,

        /// Contracting office.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub office: Option<OrganizationOfficePayload>,

        /// Office code associated with the opportunity (when available).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub office_id: Option<String>,

        /// Primary identifier for the opportunity in Tango (parent notice).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub opportunity_id: Option<String>,

        /// Place of performance.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<OpportunityPlaceOfPerformance>,

        /// Primary contact (expand for subfields).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub primary_contact: Option<OpportunityContact>,

        /// Product/Service Code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub psc_code: Option<String>,

        /// Response deadline.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub response_deadline: Option<String>,

        /// Canonical SAM.gov opportunity URL.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sam_url: Option<String>,

        /// Secondary contact.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub secondary_contact: Option<OpportunityContact>,

        /// Set-aside code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub set_aside: Option<CodeDescription>,

        /// Present only on `/api/opportunities/?search=` rows when an attached document yields a matching excerpt: about 15–35 words with matched terms…
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub snippet: Option<String>,

        /// Solicitation number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_number: Option<String>,

        /// On an award, the `opportunity_id` of the solicitation it was made under.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_opportunity_id: Option<String>,

        /// Opportunity title (from latest notice).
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
    /// The `opportunity.attachments` expand on a [`VehicleRecord`](crate::models::VehicleRecord).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OpportunityAttachment {
        /// Attachment ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub attachment_id: Option<String>,

        /// Doc role.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub doc_role: Option<String>,

        /// Doc role alt.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub doc_role_alt: Option<String>,

        /// Extracted text.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extracted_text: Option<String>,

        /// Extraction status.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extraction_status: Option<String>,

        /// File size.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub file_size: Option<i64>,

        /// Mime type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub mime_type: Option<String>,

        /// Name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Posted date (ISO 8601 timestamp).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub posted_date: Option<String>,

        /// Resource ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub resource_id: Option<String>,

        /// Type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#type: Option<String>,

        /// URL.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub url: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `opportunity.awards` expand on a [`VehicleRecord`](crate::models::VehicleRecord).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OpportunityAward {
        /// Award amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_amount: Option<String>,

        /// Award date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Award number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_number: Option<String>,

        /// Awardee.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee: Option<String>,

        /// Awardee UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee_uei: Option<String>,

        /// Notice ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub notice_id: Option<String>,

        /// Opportunity ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub opportunity_id: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `opportunity.latest_notice` expand on a [`VehicleRecord`](crate::models::VehicleRecord).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct LatestNotice {
        /// Link.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub link: Option<String>,

        /// Notice ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub notice_id: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `opportunity.meta` expand on a [`VehicleRecord`](crate::models::VehicleRecord).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OpportunityMeta {
        /// Attachments count.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub attachments_count: Option<i64>,

        /// Files count.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub files_count: Option<i64>,

        /// Link.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub link: Option<String>,

        /// Links count.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub links_count: Option<i64>,

        /// The `notice_type` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub notice_type: Option<NoticeType>,

        /// Notices count.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub notices_count: Option<i64>,

        /// Parent notice ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub parent_notice_id: Option<String>,

        /// Related notice ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub related_notice_id: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `opportunity.meta.notice_type` expand on a [`VehicleRecord`](crate::models::VehicleRecord).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct NoticeType {
        /// Code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// Type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#type: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `opportunity.notice_history` expand on a [`VehicleRecord`](crate::models::VehicleRecord).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct NoticeHistoryEntry {
        /// Deleted.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub deleted: Option<bool>,

        /// Index.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub index: Option<i64>,

        /// Latest.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub latest: Option<bool>,

        /// Notice ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub notice_id: Option<String>,

        /// Notice type code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub notice_type_code: Option<String>,

        /// Parent notice ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub parent_notice_id: Option<String>,

        /// Posted date (ISO 8601 timestamp).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub posted_date: Option<String>,

        /// Related notice ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub related_notice_id: Option<String>,

        /// Solicitation number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_number: Option<String>,

        /// Title.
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
    /// The `opportunity.place_of_performance` expand on a [`VehicleRecord`](crate::models::VehicleRecord).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OpportunityPlaceOfPerformance {
        /// City.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub city: Option<String>,

        /// Country.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country: Option<String>,

        /// State.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state: Option<String>,

        /// Street address.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub street_address: Option<String>,

        /// Zip.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `opportunity.primary_contact` expand on a [`VehicleRecord`](crate::models::VehicleRecord).
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OpportunityContact {
        /// Email.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub email: Option<String>,

        /// Fax.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fax: Option<String>,

        /// Full name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub full_name: Option<String>,

        /// Phone.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub phone: Option<String>,

        /// Title.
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
    /// One SAM.gov contract opportunity notice.
    ///
    /// Returned by [`Client::list_notices`](crate::Client::list_notices) and [`Client::get_notice`](crate::Client::get_notice).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct NoticeRecord {
        /// Whether the notice is active (not archived/cancelled/deleted).
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub active: Option<bool>,

        /// Notice address.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub address: Option<NoticeAddress>,

        /// The `archive` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub archive: Option<NoticeArchive>,

        /// Number of attachments of every type, links included.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub attachment_count: Option<i64>,

        /// Attachments.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub attachments: Option<Vec<OpportunityAttachment>>,

        /// Award amount, as SAM publishes it (a string, not a number).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_amount: Option<String>,

        /// Award date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Award number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_number: Option<String>,

        /// Awardee name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee: Option<String>,

        /// Awardee UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee_uei: Option<String>,

        /// Notice description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Number of attachments with `type` `file`: documents attached to the notice.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub file_count: Option<i64>,

        /// Last modified.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_updated: Option<String>,

        /// Number of attachments with `type` `link`: URLs the notice lists that point somewhere else.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub link_count: Option<i64>,

        /// `parent_notice_id`, `related_notice_id`, `notice_type`, `link`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub meta: Option<OpportunityMeta>,

        /// NAICS code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub naics_code: Option<String>,

        /// Primary identifier for the notice in Tango.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub notice_id: Option<String>,

        /// Contracting office.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub office: Option<OrganizationOfficePayload>,

        /// Parent opportunity reference.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub opportunity: Option<NoticeOpportunity>,

        /// The Tango `opportunity_id` of the parent opportunity (when available).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub opportunity_id: Option<String>,

        /// Place of performance.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<OpportunityPlaceOfPerformance>,

        /// Posted date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub posted_date: Option<String>,

        /// The `primary_contact` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub primary_contact: Option<OpportunityContact>,

        /// Product/Service Code (classification_code).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub psc_code: Option<String>,

        /// Response deadline.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub response_deadline: Option<String>,

        /// Canonical SAM.gov notice URL.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sam_url: Option<String>,

        /// The `secondary_contact` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub secondary_contact: Option<OpportunityContact>,

        /// Set-aside description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub set_aside: Option<CodeDescription>,

        /// Solicitation number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_number: Option<String>,

        /// Notice title.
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
    /// The `address` expand on a [`NoticeRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct NoticeAddress {
        /// City.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub city: Option<String>,

        /// Country.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country: Option<String>,

        /// State.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state: Option<String>,

        /// Zip.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `archive` expand on a [`NoticeRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct NoticeArchive {
        /// Date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub date: Option<String>,

        /// Type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#type: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `opportunity` expand on a [`NoticeRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct NoticeOpportunity {
        /// Link.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub link: Option<String>,

        /// Opportunity ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub opportunity_id: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
