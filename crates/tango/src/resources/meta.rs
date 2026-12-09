//! Meta endpoints — `/api/version/` and `/api/api-keys/`.
//!
//! These are top-level utility endpoints that don't fit under any one
//! resource family.

use crate::client::Client;
use crate::error::Result;
use crate::internal::Query;
use crate::Record;

impl Client {
    /// `GET /api/version/` — return the API server's version metadata
    /// (build commit, deployed-at, etc.).
    ///
    /// Single-value endpoint: the server returns a JSON object, not a
    /// paginated envelope, so this returns a [`Record`] directly.
    pub async fn get_version(&self) -> Result<Record> {
        self.get_json::<Record>("/api/version/", &Query::default())
            .await
    }

    /// `GET /api/api-keys/` — the authenticated caller's API keys.
    ///
    /// The API returns a bare JSON array (no `count` / `results` envelope) and reads no query params. Each record carries `name`, `key`, `created`, and `is_active`.
    pub async fn list_api_keys(&self) -> Result<Vec<Record>> {
        self.get_json::<Vec<Record>>("/api/api-keys/", &Query::default())
            .await
    }
}
