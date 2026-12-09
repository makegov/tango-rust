//! Typed response and input models for the Tango API.
//!
//! Every shaped resource has a record type (`ContractRecord`, `EntityRecord`, …) whose fields are the API's full `shape` vocabulary for that resource.
//! Every field is optional, because a shape can omit anything: a field the request did not ask for is absent, so it decodes as `None`.
//! Nested expands are typed as their own records, and one record serves every payload the API reuses (for example [`OrganizationOfficePayload`] for every office expand).
//!
//! # Forward-compatible `extra` field
//!
//! Every typed model carries `#[serde(flatten)] pub extra: HashMap<String, Value>`, so a key the SDK does not model (a field the API adds, or an alias in a custom `shape` like `key::id`) surfaces as `extra["new_field"]` instead of being dropped.
//! Round-tripping a model through `serde_json::to_value` re-emits those extras, which is also the way back to a raw JSON object.
//!
//! A shaped record also keeps a modeled key there when its value doesn't fit the field's type, leaving the field `None` instead of failing the page.

pub mod agency;
pub mod assistance;
pub mod award_announcement;
pub mod awards;
pub mod budget;
pub mod common;
pub mod contract;
pub mod contract_appeal;
mod de;
pub mod dibbs;
pub mod ebuy;
pub mod entity;
pub mod exclusion;
pub mod federal_register;
pub mod forecast;
pub mod grant;
pub mod gsa;
pub mod idv;
pub mod itdashboard;
pub mod lcat;
pub mod opportunity;
pub mod organization;
pub mod ota;
pub mod protest;
pub mod reference;
pub mod resolve;
pub mod sbir;
pub mod sled;
pub mod subaward;
pub mod subgrant;
pub mod validate;
pub mod vehicle;
pub mod webhook;

pub use agency::{AgencyRecord, DepartmentRecord, OfficeRecord};
pub use assistance::{
    AssistanceAwardListing, AssistanceAwardRecord, AssistanceListingSummary,
    AssistancePlaceOfPerformance, AssistanceRecipient, AssistanceRecipientAddress,
    AssistanceRecipientOwner, AssistanceTransaction,
};
pub use award_announcement::{AwardAnnouncementAwardee, AwardAnnouncementRecord};
pub use awards::FiscalYearObligation;
pub use budget::{
    budget_data_through_period, BudgetAccountAppendix, BudgetAccountNarrative, BudgetAccountRecord,
    BudgetSourceAnomaly, BudgetSourceAnomalyRow, BudgetSourceAnomalySource,
};
pub use common::{
    AwardCompetition, AwardOfficers, AwardPlaceOfPerformance, AwardRecipient, AwardTransaction,
    CodeDescription, FederalObligations, FsrsDetails, HighlyCompensatedOfficer,
    LegislativeMandates, OrganizationOfficePayload, ParentAward, PeriodOfPerformance,
    RecipientSummary, SubawardPlaceOfPerformance, SubawardsSummary,
};
pub use contract::{ContractRecord, VehicleSummary};
pub use contract_appeal::ContractAppealRecord;
pub use dibbs::{DibbsAwardRecord, DibbsAwardee, DibbsRfpRecord, DibbsRfqRecord};
pub use ebuy::{EbuyAccess, EbuyAttachment, EbuyOpportunity, EbuyRequestRecord};
pub use entity::{
    EntityAddress, EntityNaicsCode, EntityOwner, EntityPastPerformance, EntityRecord,
    EntityRelationship, EntitySbaBusinessType, EntityWorkforce,
};
pub use exclusion::ExclusionRecord;
pub use federal_register::FederalRegisterDocumentRecord;
pub use forecast::{ForecastDisplay, ForecastRecord};
pub use grant::{
    GrantAdditionalInfo, GrantAttachment, GrantCfdaNumber, GrantFundingDetails,
    GrantGrantorContact, GrantImportantDates, GrantRecord,
};
pub use gsa::{GsaElibraryContractIdv, GsaElibraryContractRecord};
pub use idv::{IDVGsaElibrary, IDVRecord};
pub use itdashboard::{
    ITDashboardInvestmentDetails, ITDashboardInvestmentFunding, ITDashboardInvestmentRecord,
};
pub use lcat::{LcatIdv, LcatRecord};
pub use opportunity::{
    LatestNotice, NoticeAddress, NoticeArchive, NoticeHistoryEntry, NoticeOpportunity,
    NoticeRecord, NoticeType, OpportunityAttachment, OpportunityAward, OpportunityContact,
    OpportunityMeta, OpportunityPlaceOfPerformance, OpportunityRecord,
};
pub use organization::{
    OrganizationBudgetAppropriation, OrganizationBudgetSpending, OrganizationRecord,
    OrganizationSummary,
};
pub use ota::{OTARecord, OTIDVRecord};
pub use protest::{
    ProtestDecision, ProtestDocket, ProtestRecord, ProtestResolvedAgency, ProtestResolvedEntity,
};
pub use reference::{
    AssistanceListingRecord, BusinessTypeRecord, MasSinRecord, NaicsRecord, NaicsSizeStandards,
    PscDescription, PscRecord,
};
pub use resolve::{ResolveCandidate, ResolveInput, ResolveResult, ResolveTargetType};
pub use sbir::{
    SbirSolicitationDocument, SbirSolicitationRecord, SbirSolicitationTopic, SbirTopicGrant,
    SbirTopicOpportunity, SbirTopicRecord, SbirTopicSolicitation,
};
pub use sled::{
    SledAttachment, SledContact, SledEstimatedValue, SledForecastOrganization, SledForecastRecord,
    SledMeta, SledOpportunityOrganization, SledOpportunityRecord, SledRevision,
};
pub use subaward::{SubawardDetails, SubawardRecord};
pub use subgrant::{SubgrantDetails, SubgrantRecord};
pub use validate::{ValidateInput, ValidateInputType, ValidateResult};
pub use vehicle::{
    VehicleAgencyDetails, VehicleAwardeeRecord, VehicleCompetitionDetails, VehicleMetrics,
    VehicleRecord,
};
pub use webhook::{
    WebhookAlert, WebhookAlertCreateInput, WebhookAlertUpdateInput, WebhookEndpoint,
    WebhookEndpointCreateInput, WebhookEndpointUpdateInput, WebhookEventType,
    WebhookEventTypesResponse, WebhookSampleDelivery, WebhookSamplePayloadResponse,
    WebhookSamplePayloadSample, WebhookTestDeliveryResult,
};
