//! Agency, department, and office records: `/api/agencies/`, `/api/departments/`, and `/api/offices/`.

use crate::models::de::shaped_record;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A federal agency, keyed by its code (e.g. `"9700"` for the Department of Defense).
    ///
    /// Returned by [`Client::list_agencies`](crate::Client::list_agencies) and [`Client::get_agency`](crate::Client::get_agency).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct AgencyRecord {
        /// Common abbreviation (e.g. `"DOD"`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub abbreviation: Option<String>,

        /// Always `None`: the API's agency payload has no such field. Use [`code`](Self::code).
        #[deprecated(
            note = "the API never sends it, so it is always None; use `code`. Removed in the next major version."
        )]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub agency_id: Option<String>,

        /// FPDS 4-digit agency code (primary key for the legacy endpoint).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// The `department` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub department: Option<DepartmentRecord>,

        /// Human-readable agency name.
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
    /// A federal department.
    ///
    /// Returned by [`Client::list_departments`](crate::Client::list_departments) and [`Client::get_department`](crate::Client::get_department).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct DepartmentRecord {
        /// Common abbreviation (e.g., "DOD").
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub abbreviation: Option<String>,

        /// CGAC code (same as `code` for departments).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cgac: Option<String>,

        /// CGAC 3-character department code (primary key for the legacy endpoint).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// URL to congressional budget justification.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub congressional_justification: Option<String>,

        /// Department description/mission.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Full department name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// Department website URL.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub website: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// A federal contracting or funding office.
    ///
    /// Returned by [`Client::list_offices`](crate::Client::list_offices) and [`Client::get_office`](crate::Client::get_office).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct OfficeRecord {
        /// The `agency` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub agency: Option<AgencyRecord>,

        /// Parent agency code (resolved from `agency.code`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_code: Option<String>,

        /// Parent agency name (resolved from `agency.name`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_name: Option<String>,

        /// Office code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub code: Option<String>,

        /// The `department` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub department: Option<DepartmentRecord>,

        /// Parent department code (resolved from `agency.department.code`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub department_code: Option<i64>,

        /// Parent department name (resolved from `agency.department.name`).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub department_name: Option<String>,

        /// Office name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// For awarding offices, the Activity Address Code (`aac_code`) that matches the first 6 characters of the contract PIID; falls back to `code`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub office_code: Option<String>,

        /// Alias for `name`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub office_name: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
