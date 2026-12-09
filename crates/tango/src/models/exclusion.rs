//! `ExclusionRecord`: SAM.gov exclusions at `/api/exclusions/`.

use crate::models::de::shaped_record;
use crate::models::OrganizationOfficePayload;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A SAM.gov exclusion (debarment or suspension) record.
    ///
    /// Returned by [`Client::list_exclusions`](crate::Client::list_exclusions) and [`Client::get_exclusion`](crate::Client::get_exclusion).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct ExclusionRecord {
        /// Date the exclusion took effect.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub activate_date: Option<String>,

        /// Free-text comments.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub additional_comments: Option<String>,

        /// CAGE code on the exclusion record.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cage_code: Option<String>,

        /// Classification (e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub classification_type: Option<String>,

        /// SAM.gov record creation date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub create_date: Option<String>,

        /// Cross-reference / control code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ct_code: Option<String>,

        /// Date Tango observed the record drop out of the SAM catalog (exclusion lifted); null while still listed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub delisted_at: Option<String>,

        /// Computed display name — `entity_name` for firms, assembled name parts for individuals.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub display_name: Option<String>,

        /// Dun & Bradstreet open-data indicator.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub dnb_open_data: Option<String>,

        /// Legal business name (firms).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub entity_name: Option<String>,

        /// UEI of the resolved Tango entity, when the exclusion links to a registered entity (soft link, not an FK).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub entity_uei: Option<String>,

        /// EVS investigation status.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub evs_investigation_status: Option<String>,

        /// Code of the agency that created the exclusion.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub excluding_agency_code: Option<String>,

        /// Name of the excluding agency.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub excluding_agency_name: Option<String>,

        /// Primary key; 64-char SHA-256 hex digest over the record's identity.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub exclusion_key: Option<String>,

        /// Exclusion program (e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub exclusion_program: Option<String>,

        /// Type of exclusion (e.g.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub exclusion_type: Option<String>,

        /// First name (individuals).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub first_name: Option<String>,

        /// Computed: whether the exclusion is in force today (from `delisted_at`, `activate_date`, `termination_date`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_currently_excluded: Option<bool>,

        /// Whether the record is a FASCSA order.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_fascsa_order: Option<bool>,

        /// Last name (individuals).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_name: Option<String>,

        /// Middle name (individuals).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub middle_name: Option<String>,

        /// Additional locations (JSON).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub more_locations: Option<Value>,

        /// National Provider Identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub npi: Option<String>,

        /// The `organization` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<OrganizationOfficePayload>,

        /// Tango organization the excluding agency resolves to, at the most specific level SAM's code names (an office code links to that office); `null`…
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub organization_id: Option<String>,

        /// Name prefix (individuals).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub prefix: Option<String>,

        /// Primary address (flattened JSON).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub primary_address: Option<Value>,

        /// Related exclusion references (JSON).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub references: Option<Value>,

        /// Secondary address (flattened JSON).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub secondary_address: Option<Value>,

        /// Name suffix (individuals).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub suffix: Option<String>,

        /// Date the exclusion ends; year 2227 is SAM's INDEFINITE sentinel.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub termination_date: Option<String>,

        /// How the exclusion terminates.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub termination_type: Option<String>,

        /// SAM.gov Unique Entity Identifier on the exclusion record.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei: Option<String>,

        /// SAM.gov last-update date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub update_date: Option<String>,

        /// Vessel call sign (maritime exclusions).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub vessel_call_sign: Option<String>,

        /// Vessel flag.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub vessel_flag: Option<String>,

        /// Vessel gross registered tonnage.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub vessel_grt: Option<String>,

        /// Vessel owner.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub vessel_owner: Option<String>,

        /// Vessel tonnage.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub vessel_tonnage: Option<String>,

        /// Vessel type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub vessel_type: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
