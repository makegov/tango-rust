//! Reference-data records: NAICS codes, PSCs, MAS SINs, business types, and assistance listings.

use crate::models::de::shaped_record;
use crate::models::FederalObligations;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A NAICS code.
    ///
    /// Returned by [`Client::list_naics`](crate::Client::list_naics) and [`Client::get_naics`](crate::Client::get_naics).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct NaicsRecord {
        /// NAICS code (primary key).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<i64>,

        /// NAICS industry description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Obligation rollups for this NAICS.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub federal_obligations: Option<FederalObligations>,

        /// SBA size standards for this NAICS.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub size_standards: Option<NaicsSizeStandards>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `size_standards` expand on a [`NaicsRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct NaicsSizeStandards {
        /// Employee limit.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub employee_limit: Option<i64>,

        /// Revenue limit.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub revenue_limit: Option<f64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// A product and service code (PSC).
    ///
    /// Returned by [`Client::list_psc`](crate::Client::list_psc) and [`Client::get_psc`](crate::Client::get_psc).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct PscRecord {
        /// Category (e.g., `S` Service, `P` Product).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub category: Option<String>,

        /// PSC code (primary key).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// Full current description record (`name`, `description`, dates, includes/excludes).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub current: Option<Vec<PscDescription>>,

        /// Historical descriptions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub historical: Option<Vec<PscDescription>>,

        /// Level 1 category name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub level_1_category: Option<String>,

        /// Level 1 category code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub level_1_category_code: Option<i64>,

        /// Level 2 category name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub level_2_category: Option<String>,

        /// Level 2 category code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub level_2_category_code: Option<String>,

        /// Parent PSC code in hierarchy.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub parent: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `current` expand on a [`PscRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct PscDescription {
        /// Active.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub active: Option<bool>,

        /// Description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// End date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub end_date: Option<String>,

        /// Excludes.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub excludes: Option<String>,

        /// Includes.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub includes: Option<String>,

        /// Name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Start date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub start_date: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// A GSA Multiple Award Schedule special item number (SIN).
    ///
    /// Returned by [`Client::list_mas_sins`](crate::Client::list_mas_sins) and [`Client::get_mas_sin`](crate::Client::get_mas_sin).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct MasSinRecord {
        /// Null.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Null.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub expiration_date: Option<String>,

        /// Large category code (e.g., `A`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub large_category_code: Option<String>,

        /// Large category name (e.g., `Office Management`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub large_category_name: Option<String>,

        /// NAICS codes associated with the SIN.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub naics_codes: Option<Value>,

        /// OLM flag (`Y/N` in source).
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub olm: Option<bool>,

        /// Null.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub psc_code: Option<String>,

        /// Null.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub service_comm_code: Option<String>,

        /// Null.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub set_aside_code: Option<String>,

        /// Special Item Number code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sin: Option<String>,

        /// Whether SIN is eligible for state/local/cooperative purchasing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub state_local: Option<bool>,

        /// Subcategory code (e.g., `A01`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sub_category_code: Option<String>,

        /// Subcategory name (e.g., `Audio Visual Products`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sub_category_name: Option<String>,

        /// TDR flag (`Y/N` in source).
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub tdr: Option<bool>,

        /// SIN title (normalized to remove leading SIN code prefix).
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
    /// A SAM.gov business type.
    ///
    /// Returned by [`Client::list_business_types`](crate::Client::list_business_types) and [`Client::get_business_type`](crate::Client::get_business_type).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct BusinessTypeRecord {
        /// SAM code for the business type (e.g., 2-character).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// Human-readable business type name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// An assistance listing (CFDA program) from the catalog.
    ///
    /// Returned by [`Client::list_assistance_listings`](crate::Client::list_assistance_listings) and [`Client::get_assistance_listing`](crate::Client::get_assistance_listing).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AssistanceListingRecord {
        /// Applicant eligibility description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub applicant_eligibility: Option<String>,

        /// Date archived, when applicable.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub archived_date: Option<String>,

        /// Benefit eligibility description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub benefit_eligibility: Option<String>,

        /// CFDA program number (primary key; digits and dots, e.g., "84.027").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub number: Option<String>,

        /// Program objectives.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub objectives: Option<String>,

        /// Popular or common name, when available.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub popular_name: Option<String>,

        /// Date published.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub published_date: Option<String>,

        /// Program title.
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
