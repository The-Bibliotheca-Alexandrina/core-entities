// Domain submodules declaration
pub mod account;
pub mod errors;
pub mod isbn;
pub mod master_work;
pub mod organization;
pub mod ports;
pub mod product;
pub mod profile;
pub mod session;

// Re-exports for convenience across microservices
pub use account::{Account, AccountStatus, UserRole};
pub use errors::DomainError;
pub use isbn::IsbnNormalizer;
pub use master_work::{MasterWork, WorkType};
pub use organization::{LoyaltyCard, Organization, StockItem, Store};
pub use ports::{
    AccountRepository, LoyaltyCardRepository, MasterWorkRepository, OrganizationRepository,
    ProductRepository, SessionRepository, SlugRedirectRepository, StockRepository,
    StoreRepository, UserProfileRepository,
};
pub use product::{Product, SlugRedirect};
pub use profile::UserProfile;
pub use session::Session;



