//! Purchase Module

// ค่า enum ของโดเมนมี `from_str(&str) -> Self` แบบ lenient (ไม่คืน Result)
// ซึ่งตั้งใจให้ต่างจาก `std::str::FromStr` → ปิด lint นี้ทั้ง crate
#![allow(clippy::should_implement_trait)]
pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

pub use application::PurchaseService;
pub use domain::{DomainError as PurchaseDomainError, PurchaseRepository};
pub use infrastructure::PostgresPurchaseRepository;
pub use presentation::create_router;
