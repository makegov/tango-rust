//! Meta endpoints — `/api/version/` and `/api/api-keys/`.
//!
//! These are top-level utility endpoints that don't fit under any one
//! resource family.

use crate::client::Client;
use crate::error::Result;
use crate::internal::Query;
use crate::models::{ApiKey, VersionInfo};

impl Client {
    /// `GET /api/version/` — the API's contract version and the date of the deployed build.
    pub async fn get_version(&self) -> Result<VersionInfo> {
        self.get_json::<VersionInfo>("/api/version/", &Query::default())
            .await
    }

    /// `GET /api/api-keys/` — the authenticated caller's API keys.
    ///
    /// The API returns a bare JSON array (no `count` / `results` envelope) and reads no query params.
    pub async fn list_api_keys(&self) -> Result<Vec<ApiKey>> {
        self.get_json::<Vec<ApiKey>>("/api/api-keys/", &Query::default())
            .await
    }
}
