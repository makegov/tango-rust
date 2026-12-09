//! `GsaElibraryContractRecord`: GSA schedule contracts at `/api/gsa_elibrary_contracts/`.

use crate::models::de::shaped_record;
use crate::models::RecipientSummary;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A GSA Multiple Award Schedule contract from GSA eLibrary.
    ///
    /// Returned by [`Client::list_gsa_elibrary_contracts`](crate::Client::list_gsa_elibrary_contracts) and [`Client::get_gsa_elibrary_contract`](crate::Client::get_gsa_elibrary_contract).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GsaElibraryContractRecord {
        /// MAS contract number (join key to IDV `piid`, best-effort).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_number: Option<String>,

        /// Cooperative Purchasing program flag (best-effort).
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub cooperative_purchasing: Option<bool>,

        /// Disaster Recovery Purchasing program flag (best-effort).
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub disaster_recovery_purchasing: Option<bool>,

        /// Public document URLs (T&Cs, price list, catalog), best-effort merged.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub file_urls: Option<Vec<String>>,

        /// Null.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub idv: Option<GsaElibraryContractIdv>,

        /// Null.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recipient: Option<RecipientSummary>,

        /// Schedule identifier, typically `MAS`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub schedule: Option<String>,

        /// Special Item Numbers (SINs).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub sins: Option<Vec<String>>,

        /// UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uei: Option<String>,

        /// Tango internal identifier for this persisted record.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `idv` expand on a [`GsaElibraryContractRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct GsaElibraryContractIdv {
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

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
