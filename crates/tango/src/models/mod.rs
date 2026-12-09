//! Typed response and input models for the Tango API.
//!
//! Every shaped resource has a record type (`ContractRecord`, `EntityRecord`, …) whose fields are the API's full `shape` vocabulary for that resource.
//! Every field is optional, because a shape can omit anything: a field the request did not ask for is absent, so it decodes as `None`.
//! Nested expands are typed as their own records, and one record serves every payload the API reuses (for example [`OrganizationOfficePayload`] for every office expand).
//!
//! The shaped records are generated from the API's shape contract by `cargo xtask models` (see `xtask/models/`) into the private `generated` module and re-exported here; the rest of this module is written by hand.
//!
//! # Forward-compatible `extra` field
//!
//! Every typed model carries `#[serde(flatten)] pub extra: HashMap<String, Value>`, so a key the SDK does not model (a field the API adds, or an alias in a custom `shape` like `key::id`) surfaces as `extra["new_field"]` instead of being dropped.
//! Round-tripping a model through `serde_json::to_value` re-emits those extras, which is also the way back to a raw JSON object.
//!
//! A shaped record also keeps a modeled key there when its value doesn't fit the field's type, leaving the field `None` instead of failing the page.

pub mod assistance;
pub mod awards;
pub mod budget;
mod de;
pub mod ebuy;
mod generated;
pub mod resolve;
pub mod validate;
pub mod webhook;

pub use assistance::{AssistanceAwardListing, AssistanceRecipientOwner, AssistanceTransaction};
pub use awards::FiscalYearObligation;
pub use budget::{BudgetSourceAnomaly, BudgetSourceAnomalyRow, BudgetSourceAnomalySource};
pub use ebuy::{EbuyAccess, EbuyOpportunity};
pub use generated::*;
pub use resolve::{ResolveCandidate, ResolveInput, ResolveResult, ResolveTargetType};
pub use validate::{ValidateInput, ValidateInputType, ValidateResult};
pub use webhook::{
    WebhookAlert, WebhookAlertCreateInput, WebhookAlertUpdateInput, WebhookEndpoint,
    WebhookEndpointCreateInput, WebhookEndpointUpdateInput, WebhookEventType,
    WebhookEventTypesResponse, WebhookSampleDelivery, WebhookSamplePayloadResponse,
    WebhookSamplePayloadSample, WebhookTestDeliveryResult,
};
