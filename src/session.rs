use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Domain entity representing an active user session.
/// Maps to the `auth.sessions` table in the `identity_db` database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// SHA-256 hash of the session token issued to the client (used as PK)
    pub token_hash: String,
    /// Account ID belonging to the authenticated user
    pub account_id: Uuid,
    /// Information about the client device, browser, or IP address
    pub device_info: Option<String>,
    /// UTC timestamp when the session expires
    pub expires_at: DateTime<Utc>,
    /// UTC timestamp of session creation
    pub created_at: DateTime<Utc>,
}

impl Session {
    /// Constructor for creating a new user session with a specified duration in hours.
    ///
    /// # Parameters:
    /// - `token_hash`: Unique SHA-256 token hash.
    /// - `account_id`: UUID of the authenticated account.
    /// - `device_info`: Optional client device description.
    /// - `duration_hours`: Validity duration in hours.
    pub fn new(
        token_hash: String,
        account_id: Uuid,
        device_info: Option<String>,
        duration_hours: i64,
    ) -> Self {
        let now = Utc::now();
        let expires_at = now + chrono::Duration::hours(duration_hours);
        Self {
            token_hash,
            account_id,
            device_info,
            expires_at,
            created_at: now,
        }
    }

    /// Checks whether the session has expired relative to the current UTC time
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_creation_and_expiration() {
        let fake_token_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let fake_account_id = Uuid::now_v7();

        let active_session = Session::new(
            fake_token_hash.to_string(),
            fake_account_id,
            Some("Firefox / Linux".to_string()),
            24, // 24 hours validity
        );

        assert!(!active_session.is_expired());
        assert_eq!(active_session.account_id, fake_account_id);
    }
}
