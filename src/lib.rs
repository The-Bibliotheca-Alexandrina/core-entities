// Domain submodules declaration
pub mod account;
pub mod errors;
pub mod master_work;
pub mod ports;
pub mod product;
pub mod profile;
pub mod session;

// Re-exports for convenience across microservices
pub use account::{Account, AccountStatus, UserRole};
pub use errors::DomainError;
pub use master_work::{MasterWork, WorkType};
pub use ports::{AccountRepository, ProductRepository, SessionRepository, UserProfileRepository};
pub use product::Product;
pub use profile::UserProfile;
pub use session::Session;
