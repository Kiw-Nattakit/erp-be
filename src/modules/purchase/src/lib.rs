//! Purchase Module

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

pub use application::PurchaseService;
pub use domain::{DomainError as PurchaseDomainError, PurchaseRepository};
pub use infrastructure::PostgresPurchaseRepository;
pub use presentation::create_router;
