//! Typed models for the Tango webhook management API.
//!
//! Wire types are mirrored from `tango-node/src/models/Webhooks.ts`. Every
//! struct carries `#[serde(flatten)] extra: HashMap<String, Value>` so a
//! server-side schema addition surfaces as `extra["new_field"]` rather than
//! being dropped during deserialization. Timestamps decode into UTC
//! `chrono` values; the API sends them with no offset, and they are UTC.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Webhook endpoints
// ---------------------------------------------------------------------------

/// A configured webhook endpoint.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookEndpoint {
    /// Endpoint UUID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Human-readable name (unique per user).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Destination URL the server will POST deliveries to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_url: Option<String>,
    /// Endpoint signing secret. Only [`Client::create_webhook_endpoint`](crate::Client::create_webhook_endpoint) and [`Client::rotate_webhook_endpoint_secret`](crate::Client::rotate_webhook_endpoint_secret) return it; every other read leaves it `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
    /// When the secret replaced by the last rotation stops signing deliveries; `None` when no rotation overlap is running.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub previous_secret_expires_at: Option<DateTime<Utc>>,
    /// Whether the endpoint is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// Why the endpoint was disabled, such as an administrator's pause or a maintenance freeze; an empty string while it is active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_reason: Option<String>,
    /// When the endpoint was disabled, automatically or by hand; `None` while it is active.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub disabled_at: Option<DateTime<Utc>>,
    /// When the endpoint was created.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub created_at: Option<DateTime<Utc>>,
    /// When the endpoint was last updated.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_at: Option<DateTime<Utc>>,
    /// Forward-compatible bucket.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Request body for
/// [`Client::create_webhook_endpoint`](crate::Client::create_webhook_endpoint).
///
/// `name` and `callback_url` are required. The Tango API enforces
/// `unique(user, name)` on endpoints; the SDK validates this client-side
/// for a cleaner error than the server's 400.
///
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookEndpointCreateInput {
    /// Human-readable name (must be unique per user).
    pub name: String,
    /// Destination URL.
    pub callback_url: String,
    /// Whether to enable on creation. Server defaults to `true` when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

impl WebhookEndpointCreateInput {
    /// A create body with `name` and `callback_url`, leaving `is_active` to the server's default (`true`).
    #[must_use]
    pub fn new(name: impl Into<String>, callback_url: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            callback_url: callback_url.into(),
            is_active: None,
        }
    }
}

/// Request body for [`Client::rotate_webhook_endpoint_secret`](crate::Client::rotate_webhook_endpoint_secret).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookEndpointRotateSecretInput {
    /// Hours the old secret keeps signing deliveries alongside the new one, 0 to 168; `0` retires it at once. The server defaults to 24 when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlap_hours: Option<u32>,
}

impl WebhookEndpointRotateSecretInput {
    /// A rotation whose old secret keeps signing for `overlap_hours`.
    #[must_use]
    pub fn with_overlap_hours(overlap_hours: u32) -> Self {
        Self {
            overlap_hours: Some(overlap_hours),
        }
    }
}

/// PATCH body for
/// [`Client::update_webhook_endpoint`](crate::Client::update_webhook_endpoint).
/// Only `Some` fields are sent.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookEndpointUpdateInput {
    /// New name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New callback URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_url: Option<String>,
    /// Enable/disable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

// ---------------------------------------------------------------------------
// Webhook event types + sample payloads + test delivery
// ---------------------------------------------------------------------------

/// One event type the server can emit.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookEventType {
    /// Wire name of the event type (e.g. `"alerts.contract.match"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    /// Human-readable description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Schema version of the event body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<i64>,
    /// Forward-compatible bucket.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Response from
/// [`Client::list_webhook_event_types`](crate::Client::list_webhook_event_types).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookEventTypesResponse {
    /// The event types the server can emit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_types: Vec<WebhookEventType>,
    /// Forward-compatible bucket.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// One timestamped batch of synthetic events in a sample-payload response.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WebhookSampleDelivery {
    /// When the sample was generated.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub timestamp: Option<DateTime<Utc>>,
    /// A fresh UUID for the sample delivery, as a real delivery carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_id: Option<String>,
    /// The events in this batch (each event is a free-form JSON object).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Value>,
    /// Forward-compatible bucket.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Wrapper around the per-type sample-delivery struct used in the all-types
/// variant of [`WebhookSamplePayloadResponse`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WebhookSamplePayloadSample {
    /// The sample delivery for one event type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_delivery: Option<WebhookSampleDelivery>,
    /// Forward-compatible bucket.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Response from
/// [`Client::get_webhook_sample_payload`](crate::Client::get_webhook_sample_payload).
///
/// Covers both variants the endpoint returns:
/// - The single-event-type variant (when `event_type` is passed): `event_type` and `sample_delivery` are populated.
/// - The all-types variant (when `event_type` is omitted): `samples` and `usage` are populated.
///
/// Both carry `signature_header`, `legacy_signature_header`, and `note`. Callers can branch on which fields are populated.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WebhookSamplePayloadResponse {
    /// Event type (single-variant only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    /// Sample delivery body (single-variant only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_delivery: Option<WebhookSampleDelivery>,
    /// Example `X-Tango-Webhook-Signature` header line, the header to verify.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_header: Option<String>,
    /// Example line for the deprecated `X-Tango-Signature` header, still sent alongside it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy_signature_header: Option<String>,
    /// Free-text guidance from the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Map of event type → sample (all-types variant).
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub samples: HashMap<String, WebhookSamplePayloadSample>,
    /// Free-text guidance (all-types variant).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<String>,
    /// Forward-compatible bucket.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Response from
/// [`Client::test_webhook_endpoint`](crate::Client::test_webhook_endpoint).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WebhookTestDeliveryResult {
    /// Whether the test POST succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
    /// HTTP status code returned by the destination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_code: Option<i64>,
    /// Response time of the destination, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_time_ms: Option<i64>,
    /// Echoed destination URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint_url: Option<String>,
    /// Human-readable message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Error message, when `success` is false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The synthetic body the server delivered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_payload: Option<Value>,
    /// Forward-compatible bucket.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

// ---------------------------------------------------------------------------
// Webhook alerts (filter-based subscription convenience API)
// ---------------------------------------------------------------------------

/// A filter-based webhook subscription.
///
/// The alerts API uses `name` + `filters` (whereas the canonical subscriptions
/// API uses `subscription_name` + `filter_definition`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WebhookAlert {
    /// Alert UUID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alert_id: Option<String>,
    /// Human-readable name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Resource type the alert filters (`"contract"`, `"opportunity"`, …; singular).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_type: Option<String>,
    /// Filter map applied against new resources.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<Value>,
    /// `"realtime"`, `"hourly"`, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency: Option<String>,
    /// Cron expression when `frequency = "custom"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cron_expression: Option<String>,
    /// Lifecycle status (`"active"`, `"paused"`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// When the alert was created.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub created_at: Option<DateTime<Utc>>,
    /// When the alert was last checked.
    #[serde(
        default,
        deserialize_with = "crate::models::de::datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_checked_at: Option<DateTime<Utc>>,
    /// Number of resources the alert has matched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub match_count: Option<i64>,
    /// Forward-compatible bucket.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Request body for
/// [`Client::create_webhook_alert`](crate::Client::create_webhook_alert).
///
/// `name`, `query_type`, and a non-empty `filters` map are required.
/// `query_type` is SINGULAR (`"contract"`, not `"contracts"`). For accounts
/// with multiple webhook endpoints, set `endpoint` to the destination UUID;
/// single-endpoint accounts may omit it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookAlertCreateInput {
    /// Human-readable name.
    pub name: String,
    /// Singular resource type (e.g. `"contract"`).
    pub query_type: String,
    /// Filter map applied against new resources (non-empty).
    pub filters: Value,
    /// `"realtime"`, `"hourly"`, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency: Option<String>,
    /// Cron expression when `frequency = "custom"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cron_expression: Option<String>,
    /// Destination endpoint UUID (required when the account has more than one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
}

/// PATCH body for
/// [`Client::update_webhook_alert`](crate::Client::update_webhook_alert).
///
/// Only `name`, `frequency`, `cron_expression`, and `is_active` are writable
/// server-side. `query_type` and `filters` are read-only after creation.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookAlertUpdateInput {
    /// New name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New frequency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency: Option<String>,
    /// New cron expression.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cron_expression: Option<String>,
    /// Enable / pause.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn utc(text: &str) -> Option<DateTime<Utc>> {
        DateTime::parse_from_rfc3339(text)
            .ok()
            .map(|t| t.with_timezone(&Utc))
    }

    #[test]
    fn endpoint_reads_every_field_the_api_returns() {
        let endpoint: WebhookEndpoint = serde_json::from_value(json!({
            "id": "6f1c2d3e-4b5a-4c7d-8e9f-0a1b2c3d4e5f",
            "name": "alerts",
            "callback_url": "https://hooks.example.com/tango",
            "secret": "a1b2c3",
            "is_active": false,
            "disabled_reason": "admin_disabled",
            "disabled_at": "2026-12-01T08:30:00.123456",
            "created_at": "2026-11-02T14:30:00",
            "updated_at": "2026-12-01T08:30:00.123456"
        }))
        .expect("decode");
        assert_eq!(endpoint.disabled_reason.as_deref(), Some("admin_disabled"));
        assert_eq!(endpoint.disabled_at, utc("2026-12-01T08:30:00.123456Z"));
        assert_eq!(endpoint.created_at, utc("2026-11-02T14:30:00Z"));
        assert!(endpoint.extra.is_empty());
    }

    #[test]
    fn an_endpoint_read_carries_no_secret_and_the_rotation_expiry() {
        let endpoint: WebhookEndpoint = serde_json::from_value(json!({
            "id": "6f1c2d3e-4b5a-4c7d-8e9f-0a1b2c3d4e5f",
            "name": "alerts",
            "callback_url": "https://hooks.example.com/tango",
            "is_active": true,
            "previous_secret_expires_at": "2026-12-12T15:00:00.5",
            "created_at": "2026-11-02T14:30:00"
        }))
        .expect("decode");
        assert_eq!(endpoint.secret, None);
        assert_eq!(
            endpoint.previous_secret_expires_at,
            utc("2026-12-12T15:00:00.5Z")
        );
        assert!(endpoint.extra.is_empty());
    }

    #[test]
    fn a_null_rotation_expiry_reads_as_none() {
        let endpoint: WebhookEndpoint =
            serde_json::from_value(json!({"id": "x", "previous_secret_expires_at": null}))
                .expect("decode");
        assert_eq!(endpoint.previous_secret_expires_at, None);
        assert!(endpoint.extra.is_empty());
    }

    #[test]
    fn rotate_secret_input_omits_an_unset_overlap() {
        assert_eq!(
            serde_json::to_value(WebhookEndpointRotateSecretInput::default()).unwrap(),
            json!({})
        );
        assert_eq!(
            serde_json::to_value(WebhookEndpointRotateSecretInput::with_overlap_hours(0)).unwrap(),
            json!({"overlap_hours": 0})
        );
    }

    #[test]
    fn sample_payload_reads_both_signature_header_lines() {
        let response: WebhookSamplePayloadResponse = serde_json::from_value(json!({
            "samples": {},
            "usage": "Use ?event_type=<event_type> to fetch a single sample delivery.",
            "signature_header": "X-Tango-Webhook-Signature: t=<unix_seconds>,v1=<hmac_sha256_hex>",
            "legacy_signature_header": "X-Tango-Signature: sha256=<hmac_sha256_hex>",
            "note": "Verify X-Tango-Webhook-Signature."
        }))
        .expect("decode");
        assert_eq!(
            response.legacy_signature_header.as_deref(),
            Some("X-Tango-Signature: sha256=<hmac_sha256_hex>")
        );
        assert!(response.extra.is_empty());
    }

    #[test]
    fn an_unparseable_endpoint_timestamp_fails_the_decode() {
        let sent = json!({"id": "x", "created_at": "yesterday"});
        assert!(serde_json::from_value::<WebhookEndpoint>(sent).is_err());
    }

    #[test]
    fn sample_delivery_reads_its_id_and_timestamp() {
        let delivery: WebhookSampleDelivery = serde_json::from_value(json!({
            "timestamp": "2026-12-09T12:34:56.789012",
            "delivery_id": "0b7e3c1a-2f4d-4e6b-9a8c-1d2e3f4a5b6c",
            "events": [{"event_type": "alerts.contract.match"}]
        }))
        .expect("decode");
        assert_eq!(delivery.timestamp, utc("2026-12-09T12:34:56.789012Z"));
        assert_eq!(
            delivery.delivery_id.as_deref(),
            Some("0b7e3c1a-2f4d-4e6b-9a8c-1d2e3f4a5b6c")
        );
        assert!(delivery.extra.is_empty());
    }
}
