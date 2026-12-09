//! `ForecastRecord`: procurement forecasts at `/api/forecasts/`.

use crate::models::de::shaped_record;
use crate::models::OrganizationOfficePayload;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A procurement forecast from an agency feed.
    ///
    /// Returned by [`Client::list_forecasts`](crate::Client::list_forecasts) and [`Client::get_forecast`](crate::Client::get_forecast).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct ForecastRecord {
        /// Agency acronym or name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency: Option<String>,

        /// Expected award date.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub anticipated_award_date: Option<String>,

        /// Contract vehicle type (display-derived).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub contract_vehicle: Option<Value>,

        /// When the record was created in Tango.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub created: Option<String>,

        /// Forecast description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// The `display` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub display: Option<ForecastDisplay>,

        /// Estimated period of performance (display-derived).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub estimated_period: Option<Value>,

        /// Identifier from the source system.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub external_id: Option<String>,

        /// Federal fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// Primary key for the forecast in Tango.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub id: Option<i64>,

        /// Whether the forecast is active.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_active: Option<bool>,

        /// When the record was last updated.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub modified: Option<String>,

        /// NAICS code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub naics_code: Option<String>,

        /// The `organization` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub organization: Option<OrganizationOfficePayload>,

        /// Organization ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub organization_id: Option<String>,

        /// Place of performance (display-derived).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<Value>,

        /// Primary contact for the forecast (display-derived).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub primary_contact: Option<Value>,

        /// Raw JSON from the source (expand for full payload).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub raw_data: Option<Value>,

        /// Set-aside designation (display-derived).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub set_aside: Option<Value>,

        /// Agency or system that provided the forecast (e.g., "HHS", "DHS").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub source_system: Option<String>,

        /// Status (e.g., active, cancelled).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub status: Option<String>,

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
    /// The `display` expand on a [`ForecastRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct ForecastDisplay {
        /// Agency.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub agency: Option<Value>,

        /// Anticipated award date.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub anticipated_award_date: Option<Value>,

        /// Contract vehicle.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub contract_vehicle: Option<Value>,

        /// Description.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub description: Option<Value>,

        /// Estimated period.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub estimated_period: Option<Value>,

        /// Fiscal year.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fiscal_year: Option<Value>,

        /// NAICS code.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub naics_code: Option<Value>,

        /// Place of performance.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<Value>,

        /// Primary contact.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub primary_contact: Option<Value>,

        /// Set aside.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub set_aside: Option<Value>,

        /// Status.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub status: Option<Value>,

        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub title: Option<Value>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
