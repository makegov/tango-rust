//! Typed response and input models for fixed-schema Tango endpoints.
//!
//! For shape-driven list endpoints (contracts, IDVs, entities, …) the SDK
//! returns [`crate::Record`] (a [`serde_json::Map`]) instead — shape selection
//! changes the schema, so a fixed Rust struct can't capture every combination.
//! See [`crate::shapes`] for the available presets.
//!
//! # Forward-compatible `extra` field
//!
//! Every typed model carries `#[serde(flatten)] pub extra: HashMap<String, Value>`
//! so server-side schema additions surface as `extra["new_field"]` rather than
//! being silently dropped during deserialization. Round-tripping a typed model
//! through `serde_json::to_value` will re-emit those extras.

pub mod agency;
pub mod assistance;
pub mod awards;
pub mod budget;
pub mod common;
pub mod contract;
pub mod contract_appeal;
mod de;
pub mod ebuy;
pub mod gsa;
pub mod idv;
pub mod lcat;
pub mod ota;
pub mod protest;
pub mod resolve;
pub mod subaward;
pub mod subgrant;
pub mod validate;
pub mod webhook;

pub use agency::AgencyRecord;
pub use assistance::{
    AssistanceAwardListing, AssistanceAwardRecord, AssistanceListingSummary,
    AssistancePlaceOfPerformance, AssistanceRecipient, AssistanceRecipientAddress,
    AssistanceRecipientOwner, AssistanceTransaction,
};
pub use awards::FiscalYearObligation;
pub use budget::{
    budget_data_through_period, BudgetSourceAnomaly, BudgetSourceAnomalyRow,
    BudgetSourceAnomalySource,
};
pub use common::{
    AwardCompetition, AwardOfficers, AwardPlaceOfPerformance, AwardRecipient, AwardTransaction,
    CodeDescription, FederalObligations, FsrsDetails, HighlyCompensatedOfficer,
    LegislativeMandates, OrganizationOfficePayload, ParentAward, PeriodOfPerformance,
    RecipientSummary, SubawardPlaceOfPerformance, SubawardsSummary,
};
pub use contract::{ContractRecord, VehicleSummary};
pub use contract_appeal::ContractAppealRecord;
pub use ebuy::{EbuyAccess, EbuyOpportunity};
pub use gsa::{GsaElibraryContractIdv, GsaElibraryContractRecord};
pub use idv::{IDVGsaElibrary, IDVRecord};
pub use lcat::{LcatIdv, LcatRecord};
pub use ota::{OTARecord, OTIDVRecord};
pub use protest::ProtestRecord;
pub use resolve::{ResolveCandidate, ResolveInput, ResolveResult, ResolveTargetType};
pub use subaward::{SubawardDetails, SubawardRecord};
pub use subgrant::{SubgrantDetails, SubgrantRecord};
pub use validate::{ValidateInput, ValidateInputType, ValidateResult};
pub use webhook::{
    WebhookAlert, WebhookAlertCreateInput, WebhookAlertUpdateInput, WebhookEndpoint,
    WebhookEndpointCreateInput, WebhookEndpointUpdateInput, WebhookEventType,
    WebhookEventTypesResponse, WebhookSampleDelivery, WebhookSamplePayloadResponse,
    WebhookTestDeliveryResult,
};
