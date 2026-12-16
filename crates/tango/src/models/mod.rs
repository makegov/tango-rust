//! Typed response and input models for the Tango API.
//!
//! Every shaped resource has a record type (`ContractRecord`, `EntityRecord`, …) whose fields are the API's full `shape` vocabulary for that resource.
//! Every field is optional, because a shape can omit anything: a field the request did not ask for is absent, so it decodes as `None`.
//! Nested expands are typed as their own records, and one record serves every payload the API reuses (for example [`OrganizationOfficePayload`] for every office expand).
//!
//! The shaped records, and the payloads nested in them, are generated from the API's shape contract and the JSON types prod sends for each field by `cargo xtask models` (see `xtask/models/`) into the private `generated` module and re-exported here; the rest of this module is written by hand.
//!
//! # Forward-compatible `extra` field
//!
//! Every typed model carries `#[serde(flatten)] pub extra: HashMap<String, Value>`, so a key the SDK does not model (a field the API adds, or an alias in a custom `shape` like `key::id`) surfaces as `extra["new_field"]` instead of being dropped.
//! Re-encoding a model with `serde_json::to_value` re-emits those extras, so it gives back a JSON object with every non-null key the API sent.
//! A value a field's decoder coerced comes back normalized: a code sent as `97` as `"97"`, a count sent as `"12"` as `12`, a flag sent as `"Y"` as `true`, a compact date as `YYYY-MM-DD`, a timestamp as RFC 3339 in UTC, and a bare leaf such as `set_aside: "SBA"` as `{"code": "SBA"}`.
//!
//! # Dates and timestamps
//!
//! A date field is a [`chrono::NaiveDate`], read from `YYYY-MM-DD` or the compact `YYYYMMDD` some source fields send.
//! A timestamp field is a [`chrono::DateTime<Utc>`](chrono::DateTime), read from ISO 8601: the API sends many timestamps with no UTC offset, and those are UTC.
//! A string that doesn't parse leaves the field `None` and lands in `extra`, like any other mistyped value; text fields that carry a date as the source wrote it (`decision_date_raw`, `bid_opening_raw`) stay strings.
//!
//! A shaped record also keeps a modeled key there when its value doesn't fit the field's type, leaving the field `None` instead of failing the page.

pub(crate) mod de;
pub mod ebuy;
mod generated;
pub mod resolve;
pub mod validate;
pub mod webhook;

pub use ebuy::{EbuyAccess, EbuyOpportunity};
pub use generated::*;
pub use resolve::{ResolveCandidate, ResolveInput, ResolveResult, ResolveTargetType};
pub use validate::{ValidateInput, ValidateInputType, ValidateResult};
pub use webhook::{
    WebhookAlert, WebhookAlertCreateInput, WebhookAlertUpdateInput, WebhookEndpoint,
    WebhookEndpointCreateInput, WebhookEndpointRotateSecretInput, WebhookEndpointUpdateInput,
    WebhookEventType, WebhookEventTypesResponse, WebhookSampleDelivery,
    WebhookSamplePayloadResponse, WebhookSamplePayloadSample, WebhookTestDeliveryResult,
};
