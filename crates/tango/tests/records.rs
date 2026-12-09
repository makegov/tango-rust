//! Decode tests for every typed record, against rows built from the API's shape contract for that resource (`fixtures/records.json`).
//!
//! A `full` row carries every field the shape vocabulary allows, nested expands included; a `default` row is the resource's server default shape.

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

fn fixtures() -> &'static Value {
    static FIXTURES: OnceLock<Value> = OnceLock::new();
    FIXTURES.get_or_init(|| {
        serde_json::from_str(include_str!("fixtures/records.json")).expect("fixtures parse")
    })
}

fn row(model: &str, which: &str) -> Value {
    let row = fixtures()[model][which].clone();
    assert!(row.is_object(), "no {which} row for {model}");
    row
}

trait Extra {
    fn extra(&self) -> &HashMap<String, Value>;
}

fn decode<T: DeserializeOwned>(model: &str, row: Value) -> T {
    serde_json::from_value(row).unwrap_or_else(|e| panic!("{model}: {e}"))
}

fn full_row_decodes_every_field_typed<T: DeserializeOwned + Serialize + Extra>(model: &str) {
    let full = row(model, "full");
    let rec: T = decode(model, full.clone());
    assert!(
        rec.extra().is_empty(),
        "{model} left keys untyped: {:?}",
        rec.extra().keys().collect::<Vec<_>>()
    );
    assert_eq!(serde_json::to_value(&rec).expect("encode"), full, "{model}");
}

fn default_shape_row_decodes<T: DeserializeOwned + Extra>(model: &str) {
    let rec: T = decode(model, row(model, "default"));
    assert!(
        rec.extra().is_empty(),
        "{model} left default-shape keys untyped: {:?}",
        rec.extra().keys().collect::<Vec<_>>()
    );
}

fn unknown_key_lands_in_extra<T: DeserializeOwned + Serialize + Extra>(model: &str) {
    let mut row = row(model, "default");
    let unknown = json!({"nested": [1, 2], "flag": true});
    row["zz_not_in_the_contract"] = unknown.clone();
    let rec: T = decode(model, row);
    assert_eq!(
        rec.extra().get("zz_not_in_the_contract"),
        Some(&unknown),
        "{model}"
    );
    assert_eq!(
        serde_json::to_value(&rec).expect("encode")["zz_not_in_the_contract"],
        unknown,
        "{model}"
    );
}

fn mistyped_values_land_in_extra<T: DeserializeOwned + Serialize + Extra>(model: &str) {
    let full = row(model, "full");
    let wrong = json!([[1]]);
    for key in full.as_object().expect("object").keys() {
        let mut row = full.clone();
        row[key] = wrong.clone();
        let rec: T = decode(model, row);
        let typed = serde_json::to_value(&rec).expect("encode")[key] == wrong;
        assert!(
            typed || rec.extra().get(key) == Some(&wrong),
            "{model}.{key} dropped a mistyped value"
        );
        assert!(
            rec.extra().keys().all(|k| k == key),
            "{model}.{key} pushed other keys into extra: {:?}",
            rec.extra().keys().collect::<Vec<_>>()
        );
    }
}

macro_rules! records {
    ($($module:ident: $ty:ident),* $(,)?) => {$(
        impl Extra for tango::models::$ty {
            fn extra(&self) -> &HashMap<String, Value> {
                &self.extra
            }
        }

        mod $module {
            #[test]
            fn full_row_decodes_every_field_typed() {
                super::full_row_decodes_every_field_typed::<tango::models::$ty>(stringify!($ty));
            }

            #[test]
            fn mistyped_values_land_in_extra() {
                super::mistyped_values_land_in_extra::<tango::models::$ty>(stringify!($ty));
            }
        }
    )*};
}

macro_rules! top_records {
    ($($module:ident: $ty:ident),* $(,)?) => {$(
        impl Extra for tango::models::$ty {
            fn extra(&self) -> &HashMap<String, Value> {
                &self.extra
            }
        }

        mod $module {
            #[test]
            fn full_row_decodes_every_field_typed() {
                super::full_row_decodes_every_field_typed::<tango::models::$ty>(stringify!($ty));
            }

            #[test]
            fn mistyped_values_land_in_extra() {
                super::mistyped_values_land_in_extra::<tango::models::$ty>(stringify!($ty));
            }

            #[test]
            fn default_shape_row_decodes() {
                super::default_shape_row_decodes::<tango::models::$ty>(stringify!($ty));
            }

            #[test]
            fn unknown_key_lands_in_extra() {
                super::unknown_key_lands_in_extra::<tango::models::$ty>(stringify!($ty));
            }
        }
    )*};
}

top_records! {
    agency_record: AgencyRecord,
    department_record: DepartmentRecord,
    office_record: OfficeRecord,
    organization_record: OrganizationRecord,
    contract_record: ContractRecord,
    idv_record: IDVRecord,
    ota_record: OTARecord,
    otidv_record: OTIDVRecord,
    subaward_record: SubawardRecord,
    subgrant_record: SubgrantRecord,
    assistance_award_record: AssistanceAwardRecord,
    vehicle_record: VehicleRecord,
    vehicle_awardee_record: VehicleAwardeeRecord,
    opportunity_record: OpportunityRecord,
    gsa_elibrary_contract_record: GsaElibraryContractRecord,
    lcat_record: LcatRecord,
    entity_record: EntityRecord,
    notice_record: NoticeRecord,
    forecast_record: ForecastRecord,
    grant_record: GrantRecord,
    exclusion_record: ExclusionRecord,
    federal_register_document_record: FederalRegisterDocumentRecord,
    it_dashboard_investment_record: ITDashboardInvestmentRecord,
    award_announcement_record: AwardAnnouncementRecord,
    dibbs_rfq_record: DibbsRfqRecord,
    dibbs_rfp_record: DibbsRfpRecord,
    dibbs_award_record: DibbsAwardRecord,
    ebuy_request_record: EbuyRequestRecord,
    sbir_topic_record: SbirTopicRecord,
    sbir_solicitation_record: SbirSolicitationRecord,
    sled_opportunity_record: SledOpportunityRecord,
    sled_forecast_record: SledForecastRecord,
    budget_account_record: BudgetAccountRecord,
    contract_appeal_record: ContractAppealRecord,
    protest_record: ProtestRecord,
    naics_record: NaicsRecord,
    psc_record: PscRecord,
    mas_sin_record: MasSinRecord,
    business_type_record: BusinessTypeRecord,
    assistance_listing_record: AssistanceListingRecord,
}

records! {
    organization_summary: OrganizationSummary,
    organization_budget_appropriation: OrganizationBudgetAppropriation,
    organization_budget_spending: OrganizationBudgetSpending,
    code_description: CodeDescription,
    organization_office_payload: OrganizationOfficePayload,
    award_competition: AwardCompetition,
    legislative_mandates: LegislativeMandates,
    award_officers: AwardOfficers,
    parent_award: ParentAward,
    period_of_performance: PeriodOfPerformance,
    award_place_of_performance: AwardPlaceOfPerformance,
    award_recipient: AwardRecipient,
    subawards_summary: SubawardsSummary,
    award_transaction: AwardTransaction,
    vehicle_summary: VehicleSummary,
    idv_gsa_elibrary: IDVGsaElibrary,
    fsrs_details: FsrsDetails,
    highly_compensated_officer: HighlyCompensatedOfficer,
    subaward_place_of_performance: SubawardPlaceOfPerformance,
    recipient_summary: RecipientSummary,
    subaward_details: SubawardDetails,
    subgrant_details: SubgrantDetails,
    assistance_listing_summary: AssistanceListingSummary,
    assistance_place_of_performance: AssistancePlaceOfPerformance,
    assistance_recipient: AssistanceRecipient,
    assistance_recipient_address: AssistanceRecipientAddress,
    vehicle_agency_details: VehicleAgencyDetails,
    vehicle_competition_details: VehicleCompetitionDetails,
    vehicle_metrics: VehicleMetrics,
    opportunity_attachment: OpportunityAttachment,
    opportunity_award: OpportunityAward,
    latest_notice: LatestNotice,
    opportunity_meta: OpportunityMeta,
    notice_type: NoticeType,
    notice_history_entry: NoticeHistoryEntry,
    opportunity_place_of_performance: OpportunityPlaceOfPerformance,
    opportunity_contact: OpportunityContact,
    gsa_elibrary_contract_idv: GsaElibraryContractIdv,
    lcat_idv: LcatIdv,
    federal_obligations: FederalObligations,
    entity_owner: EntityOwner,
    entity_address: EntityAddress,
    entity_naics_code: EntityNaicsCode,
    entity_past_performance: EntityPastPerformance,
    entity_relationship: EntityRelationship,
    entity_sba_business_type: EntitySbaBusinessType,
    entity_workforce: EntityWorkforce,
    notice_address: NoticeAddress,
    notice_archive: NoticeArchive,
    notice_opportunity: NoticeOpportunity,
    forecast_display: ForecastDisplay,
    grant_additional_info: GrantAdditionalInfo,
    grant_attachment: GrantAttachment,
    grant_cfda_number: GrantCfdaNumber,
    grant_funding_details: GrantFundingDetails,
    grant_grantor_contact: GrantGrantorContact,
    grant_important_dates: GrantImportantDates,
    it_dashboard_investment_details: ITDashboardInvestmentDetails,
    it_dashboard_investment_funding: ITDashboardInvestmentFunding,
    award_announcement_awardee: AwardAnnouncementAwardee,
    dibbs_awardee: DibbsAwardee,
    ebuy_attachment: EbuyAttachment,
    sbir_topic_grant: SbirTopicGrant,
    sbir_topic_opportunity: SbirTopicOpportunity,
    sbir_topic_solicitation: SbirTopicSolicitation,
    sbir_solicitation_document: SbirSolicitationDocument,
    sbir_solicitation_topic: SbirSolicitationTopic,
    sled_attachment: SledAttachment,
    sled_contact: SledContact,
    sled_meta: SledMeta,
    sled_opportunity_organization: SledOpportunityOrganization,
    sled_revision: SledRevision,
    sled_estimated_value: SledEstimatedValue,
    sled_forecast_organization: SledForecastOrganization,
    budget_account_appendix: BudgetAccountAppendix,
    budget_account_narrative: BudgetAccountNarrative,
    protest_decision: ProtestDecision,
    protest_docket: ProtestDocket,
    protest_resolved_agency: ProtestResolvedAgency,
    protest_resolved_entity: ProtestResolvedEntity,
    naics_size_standards: NaicsSizeStandards,
    psc_description: PscDescription,
}

#[test]
fn every_record_has_a_fixture() {
    let models = fixtures().as_object().expect("object");
    assert!(models.len() >= 100, "only {} fixtures", models.len());
    assert!(models.contains_key("ContractRecord"));
    assert!(models.contains_key("OrganizationOfficePayload"));
}
