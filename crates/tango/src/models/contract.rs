//! `ContractRecord`: contract awards at `/api/contracts/` and every contract list under another resource.

use crate::models::de::shaped_record;
use crate::models::{
    AwardCompetition, AwardOfficers, AwardPlaceOfPerformance, AwardRecipient, AwardTransaction,
    CodeDescription, FiscalYearObligation, LegislativeMandates, OrganizationOfficePayload,
    ParentAward, PeriodOfPerformance, SubawardsSummary,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A definitive contract award from FPDS.
    ///
    /// Returned by [`Client::list_contracts`](crate::Client::list_contracts) and [`Client::get_contract`](crate::Client::get_contract).
    /// Also the row type of every contract list under another resource: an agency's, an entity's, an IDV's awards, and a vehicle's orders.
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct ContractRecord {
        /// Date the contract was awarded.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Type of award (e.g., contract type code and description).
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_type: Option<CodeDescription>,

        /// The `awarding_office` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awarding_office: Option<OrganizationOfficePayload>,

        /// Base contract value plus exercised options.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub base_and_exercised_options_value: Option<f64>,

        /// The `commercial_item_acquisition_procedures` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub commercial_item_acquisition_procedures: Option<CodeDescription>,

        /// The `competition` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub competition: Option<AwardCompetition>,

        /// The `consolidated_contract` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub consolidated_contract: Option<CodeDescription>,

        /// The `contingency_humanitarian_or_peacekeeping_operation` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub contingency_humanitarian_or_peacekeeping_operation: Option<CodeDescription>,

        /// The `contract_bundling` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub contract_bundling: Option<CodeDescription>,

        /// Contract financing.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_financing: Option<String>,

        /// The `cost_accounting_standards_clause` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cost_accounting_standards_clause: Option<CodeDescription>,

        /// The `cost_or_pricing_data` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cost_or_pricing_data: Option<CodeDescription>,

        /// Contract description or title, when available.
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

        /// The `domestic_or_foreign_entity` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub domestic_or_foreign_entity: Option<CodeDescription>,

        /// The `epa_designated_product` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub epa_designated_product: Option<CodeDescription>,

        /// The `evaluated_preference` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub evaluated_preference: Option<CodeDescription>,

        /// The `fair_opportunity_limited_sources` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fair_opportunity_limited_sources: Option<CodeDescription>,

        /// The `fed_biz_opps` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fed_biz_opps: Option<CodeDescription>,

        /// Federal fiscal year of the award (Oct–Sep).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// The `foreign_funding` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub foreign_funding: Option<CodeDescription>,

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

        /// The `information_technology_commercial_item_category` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub information_technology_commercial_item_category: Option<CodeDescription>,

        /// The `inherently_governmental_functions` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub inherently_governmental_functions: Option<CodeDescription>,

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

        /// The `naics` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub naics: Option<CodeDescription>,

        /// NAICS code on the award (when stored as a single code).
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

        /// Total obligated amount (dollars) on the contract.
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

        /// The `parent_award` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_award: Option<ParentAward>,

        /// The `performance_based_service_acquisition` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub performance_based_service_acquisition: Option<CodeDescription>,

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

        /// The `place_of_manufacture` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_manufacture: Option<CodeDescription>,

        /// The `place_of_performance` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub place_of_performance: Option<AwardPlaceOfPerformance>,

        /// Price evaluation percent difference.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub price_evaluation_percent_difference: Option<String>,

        /// The `psc` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub psc: Option<CodeDescription>,

        /// Product/Service Code on the award (when stored as a single code).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub psc_code: Option<String>,

        /// Purchase card as payment method.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub purchase_card_as_payment_method: Option<String>,

        /// The `recipient` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recipient: Option<AwardRecipient>,

        /// The `recovered_materials_sustainability` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub recovered_materials_sustainability: Option<CodeDescription>,

        /// The `research` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub research: Option<CodeDescription>,

        /// The `sam_exception` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub sam_exception: Option<CodeDescription>,

        /// Set-aside type (e.g., small business, 8(a)).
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

        /// Summary of subawards under this contract.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subawards_summary: Option<SubawardsSummary>,

        /// The `subcontracting_plan` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subcontracting_plan: Option<CodeDescription>,

        /// Total value of the contract (base + options, when reported).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_contract_value: Option<f64>,

        /// The `tradeoff_process` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tradeoff_process: Option<CodeDescription>,

        /// List of transaction/modification records.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transactions: Option<Vec<AwardTransaction>>,

        /// Type of set aside source.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_set_aside_source: Option<String>,

        /// The `undefinitized_action` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub undefinitized_action: Option<CodeDescription>,

        /// The `vehicle` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub vehicle: Option<VehicleSummary>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `vehicle` expand on a [`ContractRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct VehicleSummary {
        /// Agency ID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_id: Option<String>,

        /// Award date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Contract type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_type: Option<String>,

        /// Description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<Vec<String>>,

        /// Fiscal year.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// Last date to order (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_date_to_order: Option<String>,

        /// NAICS code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub naics_code: Option<i64>,

        /// PSC code.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub psc_code: Option<String>,

        /// Set aside.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub set_aside: Option<String>,

        /// Solicitation date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_date: Option<String>,

        /// Solicitation description.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_description: Option<String>,

        /// Solicitation identifier.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_identifier: Option<String>,

        /// Solicitation title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_title: Option<String>,

        /// Type of IDC.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_idc: Option<String>,

        /// UUID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Vehicle type.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub vehicle_type: Option<String>,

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
