//! `OTARecord` and `OTIDVRecord`: other transaction agreements at `/api/otas/` and `/api/otidvs/`.

use crate::models::de::shaped_record;
use crate::models::{
    AwardPlaceOfPerformance, AwardRecipient, AwardTransaction, CodeDescription,
    FiscalYearObligation, OrganizationOfficePayload, ParentAward, PeriodOfPerformance,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// An other transaction agreement (OTA) award.
    ///
    /// Returned by [`Client::list_otas`](crate::Client::list_otas) and [`Client::get_ota`](crate::Client::get_ota).
    /// Also the row type of an entity's OTAs and an OT IDV's awards.
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct OTARecord {
        /// Date the OTA was awarded.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Award type code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_type: Option<CodeDescription>,

        /// The `awarding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awarding_office: Option<OrganizationOfficePayload>,

        /// Base plus exercised options.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub base_and_exercised_options_value: Option<f64>,

        /// Consortia indicator.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub consortia: Option<String>,

        /// Consortia UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub consortia_uei: Option<String>,

        /// OTA description/title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// DoD acquisition program identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub dod_acquisition_program: Option<String>,

        /// Extent competed code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub extent_competed: Option<CodeDescription>,

        /// Federal fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// The `funding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_office: Option<OrganizationOfficePayload>,

        /// Canonical award identifier (FPDS).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// Non-governmental dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub non_governmental_dollars: Option<f64>,

        /// Non-traditional government contractor participation indicator.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub non_traditional_government_contractor_participation: Option<String>,

        /// Total obligated amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated: Option<f64>,

        /// The `obligations_by_fiscal_year` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub obligations_by_fiscal_year: Option<Vec<FiscalYearObligation>>,

        /// The `parent_award` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_award: Option<ParentAward>,

        /// Parent award modification number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub parent_award_modification_number: Option<String>,

        /// The `period_of_performance` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub period_of_performance: Option<PeriodOfPerformance>,

        /// Procurement Instrument Identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub piid: Option<String>,

        /// The `place_of_performance` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<AwardPlaceOfPerformance>,

        /// The `psc` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub psc: Option<CodeDescription>,

        /// Product/Service Code on the award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub psc_code: Option<String>,

        /// The `recipient` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recipient: Option<AwardRecipient>,

        /// Total value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_contract_value: Option<f64>,

        /// Modification/transaction records.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transactions: Option<Vec<AwardTransaction>>,

        /// Type of OT agreement code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_ot_agreement: Option<CodeDescription>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// An other transaction IDV (OT IDV) award.
    ///
    /// Returned by [`Client::list_otidvs`](crate::Client::list_otidvs) and [`Client::get_otidv`](crate::Client::get_otidv).
    /// Also the row type of an entity's OT IDVs.
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct OTIDVRecord {
        /// Date the OTIDV was awarded.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// The `awarding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awarding_office: Option<OrganizationOfficePayload>,

        /// Base plus exercised options.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub base_and_exercised_options_value: Option<f64>,

        /// Consortia indicator.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub consortia: Option<String>,

        /// Consortia UEI.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub consortia_uei: Option<String>,

        /// OTIDV description/title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// DoD acquisition program identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub dod_acquisition_program: Option<String>,

        /// Extent competed code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub extent_competed: Option<CodeDescription>,

        /// Federal fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// The `funding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_office: Option<OrganizationOfficePayload>,

        /// IDV type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub idv_type: Option<String>,

        /// Canonical award identifier (FPDS).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// Non-governmental dollars.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub non_governmental_dollars: Option<f64>,

        /// Non-traditional government contractor participation indicator.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub non_traditional_government_contractor_participation: Option<String>,

        /// Total obligated amount.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligated: Option<f64>,

        /// The `obligations_by_fiscal_year` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub obligations_by_fiscal_year: Option<Vec<FiscalYearObligation>>,

        /// The `period_of_performance` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub period_of_performance: Option<PeriodOfPerformance>,

        /// Procurement Instrument Identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub piid: Option<String>,

        /// The `place_of_performance` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<AwardPlaceOfPerformance>,

        /// The `psc` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub psc: Option<CodeDescription>,

        /// Product/Service Code on the award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub psc_code: Option<String>,

        /// The `recipient` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recipient: Option<AwardRecipient>,

        /// Total value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_contract_value: Option<f64>,

        /// Modification/transaction records.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transactions: Option<Vec<AwardTransaction>>,

        /// Type of OT agreement code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_ot_agreement: Option<CodeDescription>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
