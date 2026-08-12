use crate::account::Account;
use crate::master_work::MasterWork;
use crate::organization::{LoyaltyCard, Organization, StockItem, Store};
use crate::product::{Product, SlugRedirect};
use crate::profile::UserProfile;
use crate::session::Session;
use uuid::Uuid;

/// Repository trait (Port) defining persistence operations for Organizations and Stores.
pub trait OrganizationRepository: Send + Sync {
    fn save_organization(&self, org: &Organization) -> Result<(), String>;
    fn find_organization_by_id(&self, id: Uuid) -> Result<Option<Organization>, String>;
}

/// Repository trait (Port) defining persistence operations for Stores/Locations.
pub trait StoreRepository: Send + Sync {
    fn save_store(&self, store: &Store) -> Result<(), String>;
    fn find_store_by_id(&self, id: Uuid) -> Result<Option<Store>, String>;
    fn find_stores_by_org_id(&self, org_id: Uuid) -> Result<Vec<Store>, String>;
}

/// Repository trait (Port) defining persistence operations for Inventory Stock.
pub trait StockRepository: Send + Sync {
    fn save_stock_item(&self, item: &StockItem) -> Result<(), String>;
    fn find_stock_item(&self, store_id: Uuid, product_slug: &str) -> Result<Option<StockItem>, String>;
}

/// Repository trait (Port) defining persistence operations for Loyalty Cards.
pub trait LoyaltyCardRepository: Send + Sync {
    fn save_card(&self, card: &LoyaltyCard) -> Result<(), String>;
    fn find_card_by_number(&self, card_number: &str) -> Result<Option<LoyaltyCard>, String>;
}

/// Repository trait (Port) defining persistence operations for MasterWorks.
pub trait MasterWorkRepository: Send + Sync {
    fn save_master_work(&self, master_work: &MasterWork) -> Result<(), String>;
    fn find_master_work_by_id(&self, id: Uuid) -> Result<Option<MasterWork>, String>;
}

/// Repository trait (Port) defining persistence operations for Products.
pub trait ProductRepository: Send + Sync {
    fn save_product(&self, product: &Product) -> Result<(), String>;
    fn find_product_by_slug(&self, slug: &str) -> Result<Option<Product>, String>;
    fn find_product_by_isbn(&self, isbn: &str) -> Result<Option<Product>, String>;
    fn update_lock_status(&self, slug: &str, is_locked: bool) -> Result<bool, String>;
}


/// Repository trait (Port) defining persistence operations for SlugRedirects.
pub trait SlugRedirectRepository: Send + Sync {
    fn save_redirect(&self, redirect: &SlugRedirect) -> Result<(), String>;
    fn find_redirect_by_old_slug(&self, old_slug: &str) -> Result<Option<SlugRedirect>, String>;
}

/// Repository trait (Port) defining persistence operations for User Accounts in `identity_db`.
pub trait AccountRepository: Send + Sync {
    fn save_account(&self, account: &Account) -> Result<(), String>;
    fn find_account_by_email(&self, email: &str) -> Result<Option<Account>, String>;
    fn find_account_by_id(&self, id: Uuid) -> Result<Option<Account>, String>;
}

/// Repository trait (Port) defining persistence operations for User Profiles.
pub trait UserProfileRepository: Send + Sync {
    fn save_profile(&self, profile: &UserProfile) -> Result<(), String>;
    fn find_profile_by_account_id(&self, account_id: Uuid) -> Result<Option<UserProfile>, String>;
}

/// Repository trait (Port) defining persistence operations for active Sessions.
pub trait SessionRepository: Send + Sync {
    fn save_session(&self, session: &Session) -> Result<(), String>;
    fn find_session_by_token_hash(&self, token_hash: &str) -> Result<Option<Session>, String>;
    fn delete_session(&self, token_hash: &str) -> Result<(), String>;
}


