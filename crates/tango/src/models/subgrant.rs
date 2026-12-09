//! `SubgrantRecord`: subgrants at `/api/assistance/subgrants/`.

use crate::models::de::shaped_record;
use crate::models::{
    FsrsDetails, HighlyCompensatedOfficer, OrganizationOfficePayload, RecipientSummary,
    SubawardPlaceOfPerformance,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A subgrant reported against a prime financial-assistance award.
    ///
    /// Returned by [`Client::list_subgrants`](crate::Client::list_subgrants), [`Client::get_subgrant`](crate::Client::get_subgrant), and the per-award and per-entity subgrant lists.
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct SubgrantRecord {
        /// The reported amount is not plausibly a subgrant.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub amount_suspect: Option<bool>,

        /// The prime award's assistance listings (CFDA number and title) as reported; several are `;`-separated.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub assistance_listings: Option<String>,

        /// Canonical identifier of the prime assistance award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_key: Option<String>,

        /// The `awarding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awarding_office: Option<OrganizationOfficePayload>,

        /// Prime award FAIN.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fain: Option<String>,

        /// The `fsrs_details` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fsrs_details: Option<FsrsDetails>,

        /// The `funding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_office: Option<OrganizationOfficePayload>,

        /// The `highly_compensated_officers` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub highly_compensated_officers: Option<Vec<HighlyCompensatedOfficer>>,

        /// The report UUID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// The `place_of_performance` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<SubawardPlaceOfPerformance>,

        /// The place-of-performance record.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub place_of_performance_id: Option<String>,

        /// Place-of-performance congressional district under current boundaries.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub pop_cd_current: Option<String>,

        /// Place-of-performance congressional district as reported.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub pop_cd_original: Option<String>,

        /// Which financial-assistance resource held the prime award when Tango processed the report: `grant`, `loan`, `direct_payment` or `other`; `null`…
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub prime_assistance_group: Option<String>,

        /// Prime recipient UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub prime_awardee_uei: Option<String>,

        /// The `prime_recipient` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub prime_recipient: Option<RecipientSummary>,

        /// The prime recipient's entity id.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub prime_recipient_id: Option<String>,

        /// The subgrantee's entity id.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub recipient_id: Option<String>,

        /// The subgrantee parent's entity id.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub recipient_parent_id: Option<String>,

        /// Subgrantee parent UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub recipient_parent_uei: Option<String>,

        /// Subgrantee UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub recipient_uei: Option<String>,

        /// When the report stopped being published; `null` while live.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub retired_at: Option<String>,

        /// The `subgrant_details` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subgrant_details: Option<SubgrantDetails>,

        /// The `subgrant_recipient` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subgrant_recipient: Option<RecipientSummary>,

        /// The prime award's page on USAspending.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub usaspending_permalink: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `subgrant_details` expand on a [`SubgrantRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct SubgrantDetails {
        /// Action date (ISO 8601 timestamp).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub action_date: Option<String>,

        /// Amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub amount: Option<f64>,

        /// Description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// Number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub number: Option<String>,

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
