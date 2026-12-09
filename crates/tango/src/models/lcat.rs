//! `LcatRecord`: labor-category rates under `/api/entities/{uei}/lcats/` and `/api/idvs/{key}/lcats/`.

use crate::models::de::shaped_record;
use crate::models::{CodeDescription, RecipientSummary};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A labor-category rate (LCAT) from GSA CALC.
    ///
    /// Returned by [`Client::list_lcats`](crate::Client::list_lcats).
    /// Also the row type of [`Client::list_entity_lcats`](crate::Client::list_entity_lcats) and [`Client::list_idv_lcats`](crate::Client::list_idv_lcats).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct LcatRecord {
        /// The `business_size` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub business_size: Option<CodeDescription>,

        /// Service category.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub category: Option<String>,

        /// Contract period end date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_end: Option<String>,

        /// Contract period start date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_start: Option<String>,

        /// Current hourly rate.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub current_price: Option<f64>,

        /// Required education level.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub education_level: Option<String>,

        /// Experience range description (e.g., "5-7 years").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub experience_range: Option<String>,

        /// The `idv` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub idv: Option<LcatIdv>,

        /// Labor category title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub labor_category: Option<String>,

        /// Minimum years of experience required.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub min_years_experience: Option<i64>,

        /// The `recipient` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recipient: Option<RecipientSummary>,

        /// GSA schedule name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub schedule: Option<String>,

        /// Security clearance requirement.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub security_clearance: Option<String>,

        /// Special Item Number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sin: Option<String>,

        /// Service subcategory.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub subcategory: Option<String>,

        /// Deterministic primary key (derived from external CALC ID).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Work location type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub worksite: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `idv` expand on a [`LcatRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct LcatIdv {
        /// Award date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Key.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// PIID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub piid: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
