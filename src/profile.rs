use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Domain entity representing user profile details and preferences.
/// Maps to the `profiles.users` table in the `identity_db` database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserProfile {
    /// Related account ID (Foreign Key pointing to `auth.accounts.id`)
    pub account_id: Uuid,
    /// User's first name (optional)
    pub first_name: Option<String>,
    /// User's last name (optional)
    pub last_name: Option<String>,
    /// Profile picture URL stored in Minio S3 object storage
    pub avatar_url: Option<String>,
    /// ISO language code for user preferences (e.g. "it", "en", "ja")
    pub language_code: String,
    /// Preferred timezone (e.g. "Europe/Rome", "UTC")
    pub timezone: String,
}

impl UserProfile {
    /// Constructor for creating a new user profile associated with an `Account`
    pub fn new(
        account_id: Uuid,
        first_name: Option<String>,
        last_name: Option<String>,
    ) -> Self {
        Self {
            account_id,
            first_name,
            last_name,
            avatar_url: None,
            language_code: "it".to_string(), // Default Italian language preference for AUC
            timezone: "Europe/Rome".to_string(), // Default Italian timezone
        }
    }

    /// Returns the full display name of the user if available
    pub fn full_name(&self) -> String {
        match (&self.first_name, &self.last_name) {
            (Some(fname), Some(lname)) => format!("{} {}", fname, lname),
            (Some(fname), None) => fname.clone(),
            (None, Some(lname)) => lname.clone(),
            (None, None) => "AUC User".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_creation_and_fullname() {
        let fake_account_id = Uuid::now_v7();
        let profile = UserProfile::new(
            fake_account_id,
            Some("Mario".to_string()),
            Some("Rossi".to_string()),
        );

        assert_eq!(profile.account_id, fake_account_id);
        assert_eq!(profile.full_name(), "Mario Rossi");
        assert_eq!(profile.language_code, "it");
    }
}
