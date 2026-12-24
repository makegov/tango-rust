# Webhooks

This guide covers everything `tango-rust` provides for **building, testing, and operating webhook integrations against the Tango API**: signing, signature verification, and the client-side CRUD methods for managing endpoints and alerts.

There are two distinct crates for webhooks:

| Concern | Crate | Imports |
| ------- | ----- | ------- |
| Sign / verify deliveries | `tango-webhooks` | `hmac`, `sha2`, `subtle`, `hex` (no transport deps) |
| Create / list / update / delete endpoints + alerts (CRUD over the API) | `tango` (`Client` methods) | full SDK |

A webhook receiver service that only needs to verify deliveries can depend on `tango-webhooks` alone — it doesn't pull `reqwest`, the retry loop, or any resource methods. The two crates are wire-compatible: `tango_webhooks::generate_signature_header` produces the same header Tango sends.

For the API-level contract (signing scheme, event taxonomy, retry behavior), see the [Tango Webhooks Partner Guide](https://docs.makegov.com/webhooks-user-guide/).

## Concepts

Tango webhooks have three pieces of state:

| Concept | What it is | Type |
| ------- | ---------- | ---- |
| **Endpoint** | A URL Tango POSTs to, plus a generated signing secret | `WebhookEndpoint` |
| **Alert** | A saved query-filter that fires deliveries when matching records appear | `WebhookAlert` |
| **Delivery** | A single signed POST Tango makes when a matching event fires | (the request itself) |

A typical setup:

1. **Create an endpoint** with the public URL of your handler. The create response carries the endpoint's `secret`; save it, because no later read returns it.
2. **Create one or more alerts** describing the records your handler cares about (e.g. new IT-services contracts).
3. **Tango POSTs to your endpoint** when matching records appear. The body is JSON; the `X-Tango-Webhook-Signature` header signs a timestamp plus the raw body bytes with your endpoint's secret.
4. **Your handler verifies the signature**, parses the body, and acts on it.

## Receiving deliveries with the `makegov-tango-webhooks` crate

```toml
[dependencies]
makegov-tango-webhooks = "3.2"
```

The crate publishes as `makegov-tango-webhooks` on crates.io and imports as `use tango_webhooks::...` thanks to a `[lib] name` shim.

Public surface:

| Symbol | Purpose |
| ------ | ------- |
| `TIMESTAMPED_SIGNATURE_HEADER` (const) | `"X-Tango-Webhook-Signature"`, the header to verify. |
| `LEGACY_SIGNATURE_HEADER` (const) | `"X-Tango-Signature"`, deprecated, sent until API v6.1.0. |
| `DEFAULT_TOLERANCE_SECS` (const) | `300`: how far a delivery's timestamp may sit from your clock. |
| `Verifier` | The receiver-side check: one or more secrets, a tolerance, and an opt-in legacy fallback. `verify(body, signature_header, legacy_header)` returns which `SignatureScheme` verified, or a `VerifyError`. `verify_at` takes the clock as an argument for tests. |
| `verify_signature(body, header, secrets, options) -> Result<(), VerifyError>` | The low-level check of one `X-Tango-Webhook-Signature` value; `VerifyOptions` sets the tolerance and the clock. |
| `VerifyError` | Why verification failed: `MissingHeader`, `InvalidTimestamp`, `MissingSignature`, `TimestampOutOfTolerance`, `SignatureMismatch`, `InvalidTolerance`, or `NoSecrets`. |
| `compute_signature(body, secret, t)` / `generate_signature_header(body, secrets, t)` | Produce one `v1` digest, or a whole header value, the way Tango does (handy in tests). |
| `parse_signature_header(header) -> Result<TimestampedSignature, VerifyError>` | Decompose a header value into `timestamp` and `signatures`. |
| `verify_request(&http::Request<B>, secret) -> bool` / `Verifier::verify_request` | Behind the `http` feature: read the signature headers off a request and verify them against its body (`B: AsRef<[u8]>`, such as `Vec<u8>` or `Bytes`). |
| `verify`, `generate`, `parse`, `SIGNATURE_HEADER`, `SIGNATURE_PREFIX` (all deprecated), `ParsedSignature` | The legacy `X-Tango-Signature: sha256=<hex>` format. `SIGNATURE_HEADER` still names `"X-Tango-Signature"`. |

### Verifying a delivery

```rust
use tango_webhooks::{Verifier, VerifyError};

fn handle(raw_body: &[u8], signature_header: Option<&str>, secret: &str) -> Result<(), VerifyError> {
    Verifier::new(secret).verify(raw_body, signature_header, None)?;
    // raw_body is now trusted; parse it and act on it.
    Ok(())
}
```

`signature_header` is the request's `X-Tango-Webhook-Signature` value, or `None` when it has none. The check fails when the header's timestamp is more than `DEFAULT_TOLERANCE_SECS` from your clock in either direction, so keep the receiver's clock synced. `Verifier::tolerance_secs(n)` changes the window and returns `Err(VerifyError::InvalidTolerance)` for zero, so a misconfigured receiver fails at startup rather than on every delivery.

With the `http` feature on, a framework built on the `http` crate can verify the whole request in one call once its body is buffered:

```rust,ignore
// Cargo.toml: makegov-tango-webhooks = { version = "3.2", features = ["http"] }
use tango_webhooks::{Verifier, VerifyError};

fn handle(request: &http::Request<Vec<u8>>, secret: &str) -> Result<(), VerifyError> {
    Verifier::new(secret).verify_request(request)?;
    Ok(())
}
```

**Always verify against the raw request body bytes you read off the wire.** Re-serializing parsed JSON produces a different signature (different whitespace, key ordering, float formatting). Capture the body before any framework deserialization.

### Rotating a secret without dropping deliveries

`Client::rotate_webhook_endpoint_secret` issues a new secret. For `overlap_hours` (24 by default, up to 168) Tango signs every delivery with both secrets, one `v1` each, and the endpoint's `previous_secret_expires_at` says when the old one stops. Configure the receiver with both while you deploy:

```rust
use tango_webhooks::Verifier;

let verifier = Verifier::with_secrets(["new-secret", "old-secret"]);
```

Drop the old secret once `previous_secret_expires_at` has passed. The legacy `X-Tango-Signature` header has no overlap: it switches to the new secret at once.

### Migrating from `X-Tango-Signature`

Tango sends both headers on every delivery during the transition:

| Header | Status | Value |
| ------ | ------ | ----- |
| `X-Tango-Webhook-Signature` | current, verify this | `t=<unix seconds>,v1=<hex>[,v1=<hex>]` |
| `X-Tango-Signature` | deprecated, sent until API v6.1.0 | `sha256=<hex>` |

The legacy header signs the body alone, so a captured delivery verifies forever, and it is signed with the current secret only. To move a receiver over:

1. Replace `verify(body, legacy_value, secret)` with `Verifier::new(secret).verify(body, signature_value, None)`, reading `TIMESTAMPED_SIGNATURE_HEADER` instead of `SIGNATURE_HEADER`. `SIGNATURE_HEADER` still names the legacy header and is deprecated, as are `verify`, `generate`, and `parse`, so the compiler points at every call site to move.
2. If some deliveries may still arrive without the new header, pass the legacy value as the third argument and opt in with `.allow_legacy_signature(true)`. It falls back to the legacy header only when `X-Tango-Webhook-Signature` is absent, never when it is present and fails, so a stripped header can't downgrade a check.
3. Once every delivery carries the new header, drop the fallback.

`verify_request` reads `X-Tango-Webhook-Signature` now and does not fall back; use `Verifier::verify_request` with `allow_legacy_signature` for the fallback.

### Generating a signature (for tests)

```rust
use tango_webhooks::generate_signature_header;

let body = br#"{"event_type":"alerts.contract.match"}"#;
let header = generate_signature_header(body, &["your-secret"], 1_700_000_000);
// header == "t=1700000000,v1=<64-char hex>"
```

### Parsing a header

```rust
use tango_webhooks::parse_signature_header;

let parsed = parse_signature_header("t=1700000000,v1=abcd").unwrap();
assert_eq!(parsed.timestamp, 1_700_000_000);
assert_eq!(parsed.signatures, ["abcd"]);
```

Elements are matched by key, in any order, and keys other than `t` and `v1` are ignored.

### Axum and Actix middleware

The `tango-webhooks` crate doesn't ship middleware adapters, to keep the dependency surface minimal. Drop in a small middleware in your service:

#### Axum

```rust,no_run
use axum::{
    body::{Bytes, Body},
    extract::{Request, State},
    http::StatusCode,
    middleware::{from_fn_with_state, Next},
    response::IntoResponse,
    Router,
};
use tango_webhooks::{Verifier, TIMESTAMPED_SIGNATURE_HEADER};

async fn verify_signature(
    State(verifier): State<Verifier>,
    req: Request,
    next: Next,
) -> Result<axum::response::Response, StatusCode> {
    let (parts, body) = req.into_parts();
    let header = parts
        .headers
        .get(TIMESTAMPED_SIGNATURE_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    let bytes: Bytes = axum::body::to_bytes(body, usize::MAX)
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    verifier
        .verify(&bytes, header.as_deref(), None)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let req = Request::from_parts(parts, Body::from(bytes));
    Ok(next.run(req).await)
}
```

#### Actix

```rust,ignore
use actix_web::{dev::ServiceRequest, error::ErrorUnauthorized, web::BytesMut};
use tango_webhooks::{Verifier, TIMESTAMPED_SIGNATURE_HEADER};

async fn verify_signature_actix(
    req: ServiceRequest,
    verifier: &Verifier,
) -> Result<(ServiceRequest, BytesMut), actix_web::Error> {
    let header = req
        .headers()
        .get(TIMESTAMPED_SIGNATURE_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    let (req, mut payload) = req.into_parts();
    let mut buf = BytesMut::new();
    while let Some(chunk) = futures::TryStreamExt::try_next(&mut payload)
        .await
        .map_err(|_| ErrorUnauthorized("bad body"))? {
        buf.extend_from_slice(&chunk);
    }
    verifier
        .verify(&buf, header.as_deref(), None)
        .map_err(ErrorUnauthorized)?;
    Ok((req, buf))
}
```

We may ship dedicated `axum` / `actix-web` features on `tango-webhooks` in a future release; track [the roadmap](../ROADMAP.md) for status.

## Managing endpoints and alerts from the SDK

These methods live on `tango::Client`:

### Endpoints

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_webhook_event_types()` | `GET /api/webhooks/event-types/` | `WebhookEventTypesResponse` |
| `list_webhook_endpoints(opts)` / `iterate_webhook_endpoints(opts)` | `GET /api/webhooks/endpoints/` | `Page<WebhookEndpoint>` / `PageStream<WebhookEndpoint>` |
| `get_webhook_endpoint(id)` | `GET /api/webhooks/endpoints/{id}/` | `WebhookEndpoint` |
| `create_webhook_endpoint(input)` | `POST /api/webhooks/endpoints/` | `WebhookEndpoint` |
| `update_webhook_endpoint(id, input)` | `PATCH /api/webhooks/endpoints/{id}/` | `WebhookEndpoint` |
| `rotate_webhook_endpoint_secret(id, input)` | `POST /api/webhooks/endpoints/{id}/rotate-secret/` | `WebhookEndpoint` (with the new `secret`) |
| `delete_webhook_endpoint(id)` | `DELETE /api/webhooks/endpoints/{id}/` | `()` |
| `test_webhook_endpoint(endpoint_id)` | `POST /api/webhooks/endpoints/test-delivery/` | `WebhookTestDeliveryResult` |
| `get_webhook_sample_payload(event_type)` | `GET /api/webhooks/endpoints/sample-payload/[?event_type=...]` | `WebhookSamplePayloadResponse` |

Only `create_webhook_endpoint` and `rotate_webhook_endpoint_secret` return `secret`; list, get, and update leave it `None`. Every endpoint response carries `previous_secret_expires_at`, set while a rotated-out secret still signs deliveries. `rotate_webhook_endpoint_secret` takes a `WebhookEndpointRotateSecretInput`: `with_overlap_hours(n)` for 0 to 168 hours (0 retires the old secret at once), or `default()` for the server's 24.

Client-side validation rejects empty `name` or `callback_url` on `create_webhook_endpoint` (the Tango API enforces `unique(user, name)` on endpoints and rejecting locally surfaces a cleaner `Validation` error than the server's 400 on duplicate).

### Alerts

| Method | Endpoint | Returns |
| ------ | -------- | ------- |
| `list_webhook_alerts(opts)` / `iterate_webhook_alerts(opts)` | `GET /api/webhooks/alerts/` | `Page<WebhookAlert>` / `PageStream<WebhookAlert>` |
| `get_webhook_alert(id)` | `GET /api/webhooks/alerts/{id}/` | `WebhookAlert` |
| `create_webhook_alert(input)` | `POST /api/webhooks/alerts/` | `WebhookAlert` |
| `update_webhook_alert(id, input)` | `PATCH /api/webhooks/alerts/{id}/` | `WebhookAlert` |
| `delete_webhook_alert(id)` | `DELETE /api/webhooks/alerts/{id}/` | `()` |

**Important field semantics on alerts**:

- `query_type` is **singular** (`"contract"`, not `"contracts"`). Client-side validation rejects empty `query_type`.
- `filters` must be a non-empty JSON object. Client-side validation rejects `null` or `{}`.
- `endpoint` is required when the account has multiple endpoints; single-endpoint accounts can omit it (the server auto-resolves).
- `query_type` and `filters` are **read-only after creation**; `update_webhook_alert` only allows `name`, `frequency`, `cron_expression`, `is_active`.
- **`federal_register` and `ebuy_request` are query types**, emitting `alerts.federal_register.match` and `alerts.ebuy_request.match`. An `ebuy_request` alert sees only the requests your own account can read, so it needs the Pro plan and a linked GSA schedule contract (`get_ebuy_access` says whether you have both).
- **`contract_appeal` is its own query type**, emitting `alerts.contract_appeal.match`. It overlaps neither `contract` (an award) nor the protest corpus (a challenge to an award): a board decision is a dispute under a contract already awarded, so an alert on one of the three never stands in for another.
- **`award_announcement` is a query type**, emitting `alerts.award_announcement.match` (Tango API 5.14.0). Its filters are the list filters of `list_award_announcements`, so `{"source": "official_release", "amount_min": "100000000"}` alerts only on official releases of $100 million or more. Like the list, an alert skips withdrawn announcements unless its filters set `include_withdrawn`.
- **A record merely reaching its date fires nothing — except `sled_opportunity`.** An exclusion passing its termination date, or a DIBBS solicitation passing its close date, emits no event: open/closed and in-force are derived at query time, so no stored row changes. `sled_opportunity` is the one exception — a state solicitation's liveness is a stored `status` column Tango recomputes every fifteen minutes rather than deriving per request, so a deadline passing **is** a write and `alerts.sled_opportunity.match` can follow it. There is no `sled_forecast` query type (a forecast has no deadline, so nothing transitions), and SLED revisions and attachments are not separately alertable: subscribe to `sled_opportunity` and filter on `change_seen_after` or `revision_kind`.

### Example: create and test an endpoint

```rust,no_run
use tango::{Client, models::WebhookEndpointCreateInput};

# async fn run() -> tango::Result<()> {
let client = Client::from_env()?;

let endpoint = client
    .create_webhook_endpoint(WebhookEndpointCreateInput::new(
        "my-service-prod",
        "https://my-service.example.com/tango",
    ))
    .await?;

// Only create and rotate return the secret; save it now.
let secret = endpoint.secret.expect("server returns secret on create");
println!("save this somewhere safe: {secret}");

// Fire a synthetic delivery to confirm wiring.
let test = client.test_webhook_endpoint(
    endpoint.id.as_deref().unwrap(),
).await?;
println!("test status={:?} message={:?}", test.status_code, test.message);
# Ok(()) }
```

## Wire format

Every Tango delivery carries:

```text
POST /your-endpoint HTTP/1.1
Content-Type: application/json
X-Tango-Webhook-Signature: t=<unix seconds>,v1=<lowercase hex HMAC-SHA256>
X-Tango-Signature: sha256=<lowercase hex HMAC-SHA256 of raw body>
X-Tango-Event: alerts.contract.match
X-Tango-Delivery-Id: <uuid>
X-Tango-Delivery-Timestamp: <unix-seconds>

{ "event_type": "alerts.contract.match", "data": { ... } }
```

Each `v1` is the HMAC-SHA256 of `"<t>."` followed by the **raw body bytes**, keyed by the endpoint's secret used as a UTF-8 string (not hex-decoded), rendered as 64 lowercase hex characters. A retry is rebuilt at send time, with a fresh `t` and fresh signatures. Elements may come in any order; ignore any key other than `t` and `v1`. The deprecated `X-Tango-Signature` is the same HMAC over the body alone, with the current secret only.

## Troubleshooting

**Signature always fails.** Almost always you're verifying against re-serialized JSON instead of the raw bytes. Tap your framework's "raw body" hook and pass those bytes to `Verifier::verify`.

**`TimestampOutOfTolerance` on fresh deliveries.** The receiver's clock is off by more than the tolerance. Sync it (NTP) rather than widening the tolerance.

**Failures right after a rotation.** The receiver has only one of the two secrets. Configure both with `Verifier::with_secrets` until `previous_secret_expires_at` passes.

**Different signatures for the same body.** Whitespace or key ordering in the JSON changed between the server and your re-serialized copy. Use the raw bytes.

**Timing-out deliveries.** Tango retries failed deliveries with exponential backoff. To stop the retries, return `2xx` quickly (then process asynchronously); the API treats anything non-`2xx` as a failure.

**Want a quick test in dev?** Create an endpoint, then call `test_webhook_endpoint(id)`. The server fires a synthetic delivery; the response carries the destination's reply.
