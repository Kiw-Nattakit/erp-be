//! Purchase Module

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

pub use domain::{DomainError as PurchaseDomainError, PurchaseRepository};
pub use application::PurchaseService;
pub use infrastructure::PostgresPurchaseRepository;
pub use presentation::create_router;
