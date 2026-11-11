//! Users Domain Module
//!
//! Pure domain logic — ไม่มี dependency ของ axum / sea-orm ใน entity

pub mod entity;
pub mod error;
pub mod repository;

pub use entity::{User, ADMIN_ROLE, KNOWN_MODULES, KNOWN_ROLES, READONLY_ROLE};
pub use error::{DomainError, RepositoryError};
pub use repository::UserRepository;
