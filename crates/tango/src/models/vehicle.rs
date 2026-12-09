//! `VehicleRecord` and `VehicleAwardeeRecord`: contract vehicles at `/api/vehicles/`.

use crate::models::de::shaped_record;
use crate::models::{
    AwardCompetition, AwardOfficers, AwardPlaceOfPerformance, AwardRecipient, AwardTransaction,
    CodeDescription, ContractRecord, FiscalYearObligation, IDVGsaElibrary, LegislativeMandates,
    OpportunityRecord, OrganizationOfficePayload, ParentAward, PeriodOfPerformance,
    SubawardsSummary,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

shaped_record! {
    /// A contract vehicle: the solicitation that a group of IDVs was awarded under.
    ///
    /// Returned by [`Client::list_vehicles`](crate::Client::list_vehicles) and [`Client::get_vehicle`](crate::Client::get_vehicle).
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct VehicleRecord {
        /// The `agency_details` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub agency_details: Option<VehicleAgencyDetails>,

        /// Agency identifier derived from the IDV award `key` suffix (award-key convention).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub agency_id: Option<String>,

        /// Earliest IDV award date associated with the vehicle.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_date: Option<String>,

        /// Deprecated — same value as `order_winner_count`, kept for existing clients and removed in the next major API version.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub awardee_count: Option<i64>,

        /// The `awardees` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub awardees: Option<Vec<VehicleAwardeeRecord>>,

        /// The `competition_details` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub competition_details: Option<VehicleCompetitionDetails>,

        /// Aggregated contract type for the vehicle.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub contract_type: Option<CodeDescription>,

        /// Longest common substring across the vehicle's IDV descriptions.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub description: Option<Vec<String>>,

        /// Set of distinct descriptions found across the underlying IDVs.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string_list",
            skip_serializing_if = "Option::is_none"
        )]
        pub descriptions: Option<Vec<String>>,

        /// Representative fiscal year for the vehicle (derived from the underlying IDVs).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub fiscal_year: Option<i64>,

        /// Number of distinct companies holding at least one of the vehicle's contracts (IDVs).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub holder_count: Option<i64>,

        /// Number of IDV awards in the vehicle (precomputed rollup).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub idv_count: Option<i64>,

        /// `true` for GWAC-orphan vehicles whose solicitation identifier was recovered via the `ACRO:` prefix convention.
        #[serde(
            default,
            deserialize_with = "crate::models::de::boolean",
            skip_serializing_if = "Option::is_none"
        )]
        pub is_synthetic_solicitation: Option<bool>,

        /// Latest order-by date across the vehicle's IDVs.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub last_date_to_order: Option<String>,

        /// Most recent IDV award date associated with the vehicle.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub latest_award_date: Option<String>,

        /// The `metrics` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub metrics: Option<VehicleMetrics>,

        /// NAICS code from the linked SAM.gov Opportunity.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub naics_code: Option<i64>,

        /// Name.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,

        /// The `opportunity` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub opportunity: Option<OpportunityRecord>,

        /// Foreign key to the linked SAM.gov Opportunity (if any).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub opportunity_id: Option<String>,

        /// Total number of child awards/orders under the vehicle's IDVs (precomputed rollup).
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub order_count: Option<i64>,

        /// Number of distinct companies that have won at least one task order under the vehicle.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub order_winner_count: Option<i64>,

        /// Live awarding-org snapshot: `{organization_id, office_code, office_name, agency_code, agency_name, department_code, department_name}`.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub organization: Option<OrganizationOfficePayload>,

        /// Best-effort mapping to a canonical Tango Organization, for consistent agency joins/filtering.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub organization_id: Option<String>,

        /// Program acronym (e.g., `ALLIANT`, `OASIS`) when present.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub program_acronym: Option<String>,

        /// Product/Service Code from the linked SAM.gov Opportunity.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub psc_code: Option<String>,

        /// Set-aside type from the linked SAM.gov Opportunity.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub set_aside: Option<String>,

        /// First notice date from the linked SAM.gov Opportunity.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_date: Option<String>,

        /// Description of the solicitation from the latest SAM.gov notice (via linked Opportunity).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_description: Option<String>,

        /// Solicitation identifier shared by the underlying IDVs.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_identifier: Option<String>,

        /// Title of the solicitation from the latest SAM.gov notice (via linked Opportunity).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_title: Option<String>,

        /// Sum of obligations across child awards/orders (precomputed rollup).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub total_obligated: Option<f64>,

        /// Aggregated IDC type for the vehicle.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_idc: Option<CodeDescription>,

        /// Stable identifier for the vehicle in Tango.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Sum of total contract value across child awards/orders under the vehicle's IDVs (computed at query time).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub vehicle_contracts_value: Option<f64>,

        /// Sum of obligations across child awards/orders under the vehicle's IDVs (computed at query time).
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub vehicle_obligations: Option<f64>,

        /// Aggregated IDV type for the vehicle, derived from underlying IDVs.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub vehicle_type: Option<CodeDescription>,

        /// Choice indicating which agencies may order against the vehicle.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub who_can_use: Option<CodeDescription>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `agency_details` expand on a [`VehicleRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct VehicleAgencyDetails {
        /// Awarding office.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub awarding_office: Option<OrganizationOfficePayload>,

        /// Funding office.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub funding_office: Option<OrganizationOfficePayload>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// One awardee (an IDV) on a contract vehicle.
    ///
    /// Returned by [`Client::list_vehicle_awardees`](crate::Client::list_vehicle_awardees).
    /// Also the element type of a vehicle's `awardees(...)` expand.
    /// Every field is optional because the response follows the requested `shape`: a field the caller did not ask for is absent rather than null.
    /// Keys the SDK does not model land in [`extra`](Self::extra), so a custom shape loses nothing.
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct VehicleAwardeeRecord {
        /// Award date (ISO 8601 date).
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

        /// Description.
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

        /// Fiscal year.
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

        /// IDV contracts value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub idv_contracts_value: Option<f64>,

        /// IDV obligations.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub idv_obligations: Option<f64>,

        /// The `idv_type` expand.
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

        /// Key.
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

        /// The `multiple_or_single_award_idv` expand.
        #[serde(
            default,
            deserialize_with = "crate::models::de::object_or_scalar",
            skip_serializing_if = "Option::is_none"
        )]
        pub multiple_or_single_award_idv: Option<CodeDescription>,

        /// The `naics` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub naics: Option<CodeDescription>,

        /// NAICS code.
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

        /// Obligated.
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

        /// Order count.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub order_count: Option<i64>,

        /// Ordering procedure.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub ordering_procedure: Option<String>,

        /// The `orders` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub orders: Option<Vec<ContractRecord>>,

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

        /// PIID.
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

        /// PSC code.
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

        /// The `set_aside` expand.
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

        /// The `subawards_summary` expand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subawards_summary: Option<SubawardsSummary>,

        /// Subcontracting plan.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub subcontracting_plan: Option<String>,

        /// Title.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub title: Option<String>,

        /// Total contract value.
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

        /// The `transactions` expand, one entry per item.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transactions: Option<Vec<AwardTransaction>>,

        /// Type of fee for use of service.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub type_of_fee_for_use_of_service: Option<String>,

        /// The `type_of_idc` expand.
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

        /// UUID.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub uuid: Option<String>,

        /// Vehicle UUID.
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
    /// The `competition_details` expand on a [`VehicleRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
    pub struct VehicleCompetitionDetails {
        /// Commercial item acquisition procedures.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub commercial_item_acquisition_procedures: Option<String>,

        /// Evaluated preference.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub evaluated_preference: Option<String>,

        /// Extent competed.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub extent_competed: Option<String>,

        /// Most recent solicitation date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub most_recent_solicitation_date: Option<String>,

        /// Number of offers received.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub number_of_offers_received: Option<i64>,

        /// Original solicitation date (ISO 8601 date).
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub original_solicitation_date: Option<String>,

        /// Other than full and open competition.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub other_than_full_and_open_competition: Option<String>,

        /// Set aside.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub set_aside: Option<String>,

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

        /// Solicitation procedures.
        #[serde(
            default,
            deserialize_with = "crate::models::de::string",
            skip_serializing_if = "Option::is_none"
        )]
        pub solicitation_procedures: Option<String>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}

shaped_record! {
    /// The `metrics` expand on a [`VehicleRecord`].
    #[derive(Debug, Clone, Default, Serialize, PartialEq)]
    pub struct VehicleMetrics {
        /// Avg offers received.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub avg_offers_received: Option<f64>,

        /// Avg order value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub avg_order_value: Option<f64>,

        /// Award concentration hhi.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub award_concentration_hhi: Option<f64>,

        /// Competed rate.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub competed_rate: Option<f64>,

        /// Days since last order.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub days_since_last_order: Option<i64>,

        /// Max order value.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub max_order_value: Option<f64>,

        /// Obligation to ceiling ratio.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub obligation_to_ceiling_ratio: Option<f64>,

        /// Order concentration hhi.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub order_concentration_hhi: Option<f64>,

        /// Recent obligations 24mo.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub recent_obligations_24mo: Option<f64>,

        /// Recent orders 24mo.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub recent_orders_24mo: Option<i64>,

        /// Top recipient share.
        #[serde(
            default,
            deserialize_with = "crate::models::de::float",
            skip_serializing_if = "Option::is_none"
        )]
        pub top_recipient_share: Option<f64>,

        /// Using agency count.
        #[serde(
            default,
            deserialize_with = "crate::models::de::int",
            skip_serializing_if = "Option::is_none"
        )]
        pub using_agency_count: Option<i64>,

        /// Fields the SDK does not model or whose value doesn't fit the field's type, as the API sent them: a custom `shape` loses nothing.
        #[serde(flatten)]
        pub extra: HashMap<String, Value>,
    }
}
