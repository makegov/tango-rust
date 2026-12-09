//! `IDVRecord`: indefinite delivery vehicles at `/api/idvs/`.

use crate::models::de::shaped_record;
use crate::models::{
    AwardCompetition, AwardOfficers, AwardPlaceOfPerformance, AwardRecipient, AwardTransaction,
    CodeDescription, ContractRecord, FiscalYearObligation, LegislativeMandates,
    OrganizationOfficePayload, ParentAward, PeriodOfPerformance, SubawardsSummary,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// An indefinite delivery vehicle (IDV) award from FPDS.
    ///
    /// Returned by [`Client::list_idvs`](crate::Client::list_idvs) and [`Client::get_idv`](crate::Client::get_idv).
    /// Also the row type of an entity's IDVs and an IDV's child IDVs.
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct IDVRecord {
        /// Date the IDV was awarded.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// The `awarding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awarding_office: Option<OrganizationOfficePayload>,

        /// The `awards` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awards: Option<Vec<ContractRecord>>,

        /// Commercial item acquisition procedures.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub commercial_item_acquisition_procedures: Option<String>,

        /// The `competition` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub competition: Option<AwardCompetition>,

        /// Consolidated contract.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub consolidated_contract: Option<String>,

        /// Contingency humanitarian or peacekeeping operation.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contingency_humanitarian_or_peacekeeping_operation: Option<String>,

        /// Contract bundling.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_bundling: Option<String>,

        /// Contract financing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_financing: Option<String>,

        /// Cost accounting standards clause.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cost_accounting_standards_clause: Option<String>,

        /// Cost or pricing data.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub cost_or_pricing_data: Option<String>,

        /// Contract description/title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<String>,

        /// Dod acquisition program.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub dod_acquisition_program: Option<String>,

        /// Dod transaction number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub dod_transaction_number: Option<i64>,

        /// Domestic or foreign entity.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub domestic_or_foreign_entity: Option<String>,

        /// Email address.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub email_address: Option<String>,

        /// Epa designated product.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub epa_designated_product: Option<String>,

        /// Evaluated preference.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub evaluated_preference: Option<String>,

        /// Fair opportunity limited sources.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fair_opportunity_limited_sources: Option<String>,

        /// Fed biz opps.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub fed_biz_opps: Option<String>,

        /// Fee range lower value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fee_range_lower_value: Option<i64>,

        /// Fee range upper value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fee_range_upper_value: Option<i64>,

        /// Federal fiscal year of the award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// Fixed fee value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub fixed_fee_value: Option<f64>,

        /// Foreign funding.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub foreign_funding: Option<String>,

        /// The `funding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub funding_office: Option<OrganizationOfficePayload>,

        /// Government furnished property.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub government_furnished_property: Option<String>,

        /// The `gsa_elibrary` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub gsa_elibrary: Option<IDVGsaElibrary>,

        /// IDV type (e.g., GWAC, IDIQ).
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub idv_type: Option<CodeDescription>,

        /// IDV website.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub idv_website: Option<String>,

        /// Inherently governmental functions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub inherently_governmental_functions: Option<String>,

        /// Canonical award identifier (stable across FPDS and USAspending).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub key: Option<String>,

        /// The `legislative_mandates` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub legislative_mandates: Option<LegislativeMandates>,

        /// Local area set aside.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub local_area_set_aside: Option<String>,

        /// Major program.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub major_program: Option<String>,

        /// Multiple or single award indicator.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub multiple_or_single_award_idv: Option<CodeDescription>,

        /// The `naics` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub naics: Option<CodeDescription>,

        /// NAICS code on the award.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub naics_code: Option<i64>,

        /// Number of actions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub number_of_actions: Option<i64>,

        /// Number of offers source.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub number_of_offers_source: Option<String>,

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

        /// The `officers` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub officers: Option<AwardOfficers>,

        /// Ordering procedure.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ordering_procedure: Option<String>,

        /// The `parent_award` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_award: Option<ParentAward>,

        /// Performance based service acquisition.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub performance_based_service_acquisition: Option<String>,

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

        /// Program acronym.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub program_acronym: Option<String>,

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

        /// Recovered materials sustainability.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub recovered_materials_sustainability: Option<String>,

        /// Research.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub research: Option<String>,

        /// Sam exception.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub sam_exception: Option<String>,

        /// Set-aside type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub set_aside: Option<CodeDescription>,

        /// Simplified procedures for certain commercial items.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub simplified_procedures_for_certain_commercial_items: Option<String>,

        /// Small business competitiveness demonstration program.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub small_business_competitiveness_demonstration_program: Option<String>,

        /// Solicitation identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_identifier: Option<String>,

        /// Summary of subawards.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subawards_summary: Option<SubawardsSummary>,

        /// Subcontracting plan.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub subcontracting_plan: Option<String>,

        /// Total value (base + options).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_contract_value: Option<f64>,

        /// Total estimated order value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_estimated_order_value: Option<f64>,

        /// Tradeoff process.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub tradeoff_process: Option<String>,

        /// Modification/transaction records.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transactions: Option<Vec<AwardTransaction>>,

        /// Type of fee for use of service.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_fee_for_use_of_service: Option<String>,

        /// Type of IDC (Indefinite Delivery Contract).
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_idc: Option<CodeDescription>,

        /// Undefinitized action.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub undefinitized_action: Option<String>,

        /// UUID of the Tango Vehicle this IDV is grouped under.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub vehicle_uuid: Option<String>,

        /// Who can use.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub who_can_use: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `gsa_elibrary` expand on an [`IDVRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct IDVGsaElibrary {
        /// Contract number.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_number: Option<String>,

        /// Cooperative purchasing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub cooperative_purchasing: Option<bool>,

        /// Disaster recovery purchasing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub disaster_recovery_purchasing: Option<bool>,

        /// External ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub external_id: Option<String>,

        /// Extracted text.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extracted_text: Option<String>,

        /// File urls.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub file_urls: Option<Vec<String>>,

        /// Schedule.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub schedule: Option<String>,

        /// Sins.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub sins: Option<Vec<String>>,

        /// Source data.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_data: Option<Value>,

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
