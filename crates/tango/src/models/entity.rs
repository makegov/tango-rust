//! `EntityRecord`: vendors and recipients at `/api/entities/`.

use crate::models::de::shaped_record;
use crate::models::{CodeDescription, FederalObligations};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A vendor or recipient entity, keyed by its UEI.
    ///
    /// Returned by [`Client::list_entities`](crate::Client::list_entities) and [`Client::get_entity`](crate::Client::get_entity).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EntityRecord {
        /// Secondary business website URL, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub additional_website: Option<String>,

        /// Business type classifications.
        #[serde(
            default,
            deserialize_with = "crate::models::de::code_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub business_types: Option<Vec<CodeDescription>>,

        /// Commercial and Government Entity (CAGE) code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cage_code: Option<String>,

        /// Capability narrative, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub capabilities: Option<String>,

        /// URL to a capabilities statement document, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub capabilities_link: Option<String>,

        /// Congressional district (e.g., for physical location).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub congressional_district: Option<String>,

        /// Country of incorporation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub country_of_incorporation: Option<CodeDescription>,

        /// County name for the entity's physical location, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub county: Option<String>,

        /// Current principals/officers on file, when available (e.g., "Jane Smith - CEO; John Doe - VP").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub current_principals: Option<String>,

        /// "Doing business as" name, when different from legal name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub dba_name: Option<String>,

        /// Entity description, when available (e.g., from DSBS).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Display name for the entity (e.g., legal name or DBA when useful).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub display_name: Option<String>,

        /// Department of Defense Activity Address Code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub dodaac: Option<String>,

        /// Primary email address on file.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub email_address: Option<String>,

        /// Entity division name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub entity_division_name: Option<String>,

        /// Entity division number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub entity_division_number: Option<String>,

        /// Date the entity was started/established.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub entity_start_date: Option<String>,

        /// Entity structure.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub entity_structure: Option<CodeDescription>,

        /// Entity type.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub entity_type: Option<CodeDescription>,

        /// Entity website or profile URL, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub entity_url: Option<String>,

        /// Entity validation source (e.g., "E&Y").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub evs_source: Option<String>,

        /// Whether the entity has an active exclusion ("Y"/"N").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub exclusion_status_flag: Option<String>,

        /// URL for exclusion details, if applicable.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub exclusion_url: Option<String>,

        /// Federal contract obligations.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub federal_obligations: Option<FederalObligations>,

        /// Fiscal year end close date (e.g., "12/31").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year_end_close_date: Option<String>,

        /// G2x about.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub g2x_about: Option<Value>,

        /// G2x ai summary.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub g2x_ai_summary: Option<Value>,

        /// G2x employee count.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub g2x_employee_count: Option<Value>,

        /// Highest-level corporate owner.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub highest_owner: Option<EntityOwner>,

        /// Immediate parent entity.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub immediate_owner: Option<EntityOwner>,

        /// Keywords or capability text, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub keywords: Option<String>,

        /// Date the entity record was last updated.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_update_date: Option<String>,

        /// Official legal business name as registered in SAM.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub legal_business_name: Option<String>,

        /// Mailing address.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mailing_address: Option<EntityAddress>,

        /// NAICS codes.
        #[serde(
            default,
            deserialize_with = "crate::models::de::code_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub naics_codes: Option<Vec<EntityNaicsCode>>,

        /// NAICS codes for which the entity qualifies as a small business (e.g., `["541511", "541512"]`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub naics_small_codes: Option<Value>,

        /// Non-federal government certifications, when available (e.g., "AS9100C; FAA/EASA").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub non_fed_govt_certifications: Option<String>,

        /// Organization structure.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization_structure: Option<CodeDescription>,

        /// The `past_performance` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub past_performance: Option<EntityPastPerformance>,

        /// Physical address.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub physical_address: Option<EntityAddress>,

        /// Primary NAICS code (6-digit).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub primary_naics: Option<String>,

        /// Profit structure.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub profit_structure: Option<CodeDescription>,

        /// Product/Service Codes associated with the entity.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub psc_codes: Option<Value>,

        /// Whether the entity record is publicly visible ("Y"/"N").
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub public_display_flag: Option<bool>,

        /// Purpose of registration.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub purpose_of_registration: Option<CodeDescription>,

        /// Whether the entity is registered in SAM (e.g., "Y"/"N").
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub registered: Option<bool>,

        /// Current SAM registration status (e.g., "Active").
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub registration_status: Option<bool>,

        /// Related entities — corporate ownership, corporate succession, and reported prime/subcontractor ties.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub relationships: Option<Vec<EntityRelationship>>,

        /// Date the entity's SAM registration was activated.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sam_activation_date: Option<String>,

        /// Date the entity's SAM registration expires.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sam_expiration_date: Option<String>,

        /// Date the entity was registered in SAM.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sam_registration_date: Option<String>,

        /// SBA certifications.
        #[serde(
            default,
            deserialize_with = "crate::models::de::code_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub sba_business_types: Option<Vec<EntitySbaBusinessType>>,

        /// Special equipment or materials the entity possesses, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub special_equip_material: Option<String>,

        /// State of incorporation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub state_of_incorporation: Option<CodeDescription>,

        /// Registration submission date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub submission_date: Option<String>,

        /// Unique Entity Identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei: Option<String>,

        /// UEI creation date, if applicable.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei_creation_date: Option<String>,

        /// UEI expiration date, if applicable.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei_expiration_date: Option<String>,

        /// UEI status (e.g., "Active").
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei_status: Option<bool>,

        /// Internal primary key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// The `workforce` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub workforce: Option<EntityWorkforce>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `highest_owner` expand on an [`EntityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EntityOwner {
        /// Cage code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cage_code: Option<String>,

        /// Legal business name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub legal_business_name: Option<String>,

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

shaped_record! {
    /// The `mailing_address` expand on an [`EntityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EntityAddress {
        /// Address line1.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub address_line1: Option<String>,

        /// Address line2.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub address_line2: Option<String>,

        /// City.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub city: Option<String>,

        /// Country code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country_code: Option<String>,

        /// Country name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub country_name: Option<String>,

        /// County.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub county: Option<String>,

        /// County code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub county_code: Option<String>,

        /// Fips code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fips_code: Option<String>,

        /// State or province code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_or_province_code: Option<String>,

        /// Zip code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip_code: Option<String>,

        /// Zip code plus4.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub zip_code_plus4: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `naics_codes` expand on an [`EntityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EntityNaicsCode {
        /// Code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// Sba small business.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub sba_small_business: Option<bool>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `past_performance` expand on an [`EntityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EntityPastPerformance {
        /// Summary.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub summary: Option<Value>,

        /// Top agencies.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub top_agencies: Option<Vec<Value>>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `relationships` expand on an [`EntityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EntityRelationship {
        /// Confidence.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub confidence: Option<String>,

        /// Display name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub display_name: Option<String>,

        /// Relation.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub relation: Option<String>,

        /// Source.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source: Option<String>,

        /// Type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub r#type: Option<String>,

        /// UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei: Option<String>,

        /// Verification method.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub verification_method: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `sba_business_types` expand on an [`EntityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EntitySbaBusinessType {
        /// Code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// Description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Entry date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub entry_date: Option<String>,

        /// Exit date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub exit_date: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `workforce` expand on an [`EntityRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct EntityWorkforce {
        /// Last verified (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_verified: Option<String>,

        /// Location count.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub location_count: Option<i64>,

        /// Locations.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub locations: Option<Vec<String>>,

        /// Number of employees.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub number_of_employees: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

impl crate::models::de::FromScalar for EntityNaicsCode {
    fn from_scalar(value: String) -> Self {
        Self {
            code: Some(value),
            ..Self::default()
        }
    }
}

impl crate::models::de::FromScalar for EntitySbaBusinessType {
    fn from_scalar(value: String) -> Self {
        Self {
            code: Some(value),
            ..Self::default()
        }
    }
}
