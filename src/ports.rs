use crate::account::Account;
use crate::product::Product;
use crate::profile::UserProfile;
use crate::session::Session;
use uuid::Uuid;

/// Repository trait (Port) defining persistence operations for Products.
pub trait ProductRepository: Send + Sync {
    /// Saves a product to the database.
    fn save(&self, product: &Product) -> Result<(), String>;

    /// Retrieves a product by its unique canonical slug.
    fn find_by_slug(&self, slug: &str) -> Result<Option<Product>, String>;
}

/// Repository trait (Port) defining persistence operations for User Accounts in `identity_db`.
pub trait AccountRepository: Send + Sync {
    /// Saves a new account or updates an existing account.
    fn save_account(&self, account: &Account) -> Result<(), String>;

    /// Finds an account by its unique email address.
    fn find_account_by_email(&self, email: &str) -> Result<Option<Account>, String>;

    /// Finds an account by its primary UUID v7.
    fn find_account_by_id(&self, id: Uuid) -> Result<Option<Account>, String>;
}

/// Repository trait (Port) defining persistence operations for User Profiles.
pub trait UserProfileRepository: Send + Sync {
    /// Saves or updates a user profile.
    fn save_profile(&self, profile: &UserProfile) -> Result<(), String>;

    /// Retrieves a user profile by the associated account ID.
    fn find_profile_by_account_id(&self, account_id: Uuid) -> Result<Option<UserProfile>, String>;
}

/// Repository trait (Port) defining persistence operations for active Sessions.
pub trait SessionRepository: Send + Sync {
    /// Saves a new active session.
    fn save_session(&self, session: &Session) -> Result<(), String>;

    /// Finds an active session by its unique SHA-256 token hash.
    fn find_session_by_token_hash(&self, token_hash: &str) -> Result<Option<Session>, String>;

    /// Deletes or revokes a session by its token hash.
    fn delete_session(&self, token_hash: &str) -> Result<(), String>;
}
