//! `AwardAnnouncementRecord`: award announcements at `/api/news/award_announcements/`.

use crate::models::de::shaped_record;
use crate::models::OrganizationOfficePayload;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// An award announcement: a DoD daily contracts release entry or a generated announcement.
    ///
    /// Returned by [`Client::list_award_announcements`](crate::Client::list_award_announcements) and [`Client::get_award_announcement`](crate::Client::get_award_announcement).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct AwardAnnouncementRecord {
        /// What the announcement reports — see `action_type`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub action_type: Option<String>,

        /// The headline dollar figure, in US dollars, including any applied correction.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub amount: Option<f64>,

        /// The kind of generated announcement — see `announcement_type`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub announcement_type: Option<String>,

        /// The award's date; the earliest of them when a row covers several awards.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// The kind of award linked.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_kind: Option<String>,

        /// Tango awards the announcement links to.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_uuids: Option<Vec<String>>,

        /// The number of awardees named.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee_count: Option<i64>,

        /// The awardees named — see `awardees`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awardees: Option<Vec<AwardAnnouncementAwardee>>,

        /// `true` for a civilian award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub civilian: Option<bool>,

        /// The DoD component heading the paragraph in the release, such as `NAVY`, normalized to one spelling per organization.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub component: Option<String>,

        /// The contracting activity named in the release.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contracting_activity: Option<String>,

        /// The Department of War's corrections applied to the announcement — see `corrections`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub corrections: Option<Value>,

        /// `true` when the announcement reports a modification to an existing contract.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_modification: Option<bool>,

        /// Official: the announcement names more than one awardee.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_multiple_award: Option<bool>,

        /// `true` when a correction says the award was not released, not awarded or rescinded.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_withdrawn: Option<bool>,

        /// Funds obligated at award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated_at_award: Option<f64>,

        /// The awarding organization — see `organization`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<OrganizationOfficePayload>,

        /// Contract numbers named, upper-cased with dashes and other punctuation removed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub piids: Option<Vec<String>>,

        /// Official: the date of the release.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub published_date: Option<String>,

        /// `official_release` or `makegov_generated`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source: Option<String>,

        /// The source's display name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_name: Option<String>,

        /// On an official row, the release's article id and the paragraph's position, as `article:position`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_record_id: Option<String>,

        /// The release on war.gov.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_url: Option<String>,

        /// The announcement.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub text: Option<String>,

        /// Official: the title of the day's release, such as `Contracts for Oct.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub title: Option<String>,

        /// Primary key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// What `amount` measures — see `value_kind`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub value_kind: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `awardees` expand on an [`AwardAnnouncementRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AwardAnnouncementAwardee {
        /// Location.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub location: Option<Value>,

        /// Name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Small business.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub small_business: Option<Value>,

        /// UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
