### Added

- **`makegov-tango-webhooks`:** **Timestamped signature verification** for the `X-Tango-Webhook-Signature: t=<unix>,v1=<hex>` header (Tango API 5.22.0, makegov/tango#4490). `Verifier` checks a delivery against one or more secrets, rejects a `t` more than `DEFAULT_TOLERANCE_SECS` (300) from the clock (a zero tolerance is an `InvalidTolerance` error when it's set), accepts any matching `v1` so a receiver keeps verifying across a secret rotation, and reports a distinct `VerifyError` for each failure. Also `verify_signature`, `VerifyOptions`, `compute_signature`, `generate_signature_header`, `parse_signature_header`, `SignatureScheme`, and the `TIMESTAMPED_SIGNATURE_HEADER` and `LEGACY_SIGNATURE_HEADER` constants.
- **`makegov-tango`:** **`rotate_webhook_endpoint_secret`** calls `POST /api/webhooks/endpoints/{id}/rotate-secret/` with a `WebhookEndpointRotateSecretInput` (`overlap_hours`, 0 to 168, server default 24) and returns the endpoint with its new `secret`.
- **`makegov-tango`:** **`WebhookEndpoint::previous_secret_expires_at`**, set while a rotated-out secret still signs deliveries, and **`WebhookSamplePayloadResponse::legacy_signature_header`**.

### Breaking

- **All crates:** **The version jumps from 0.5.1 to 3.0.0**, skipping 1.x and 2.x so the major version matches the other Tango SDKs. A dependent pinned to `"0.5"` won't pick it up; change the requirement to `"3"`. From 3.0.0 on, a breaking change bumps the major version.
- **`makegov-tango-webhooks`:** **`verify_request` requires `X-Tango-Webhook-Signature`** and no longer reads `X-Tango-Signature`, so a receiver upgraded before Tango sends the new header rejects every delivery. `Verifier::verify_request` with `allow_legacy_signature(true)` falls back to the legacy header, only when the new one is absent.

### Deprecated

- **`makegov-tango-webhooks`:** **`verify`, `generate`, `parse`, `SIGNATURE_HEADER`, and `SIGNATURE_PREFIX`**, which cover the body-only `X-Tango-Signature` header: it has no timestamp, so a captured delivery verifies forever, and no overlap window after a rotation. `SIGNATURE_HEADER` still names `"X-Tango-Signature"`; verify `TIMESTAMPED_SIGNATURE_HEADER` with `Verifier` instead. Tango stops sending the header in API v6.1.0 (January 2027).

### Changed

- **`makegov-tango`:** **`WebhookEndpoint::secret` is `None` on list, get, and update**, since the API returns it only from create and rotate.
