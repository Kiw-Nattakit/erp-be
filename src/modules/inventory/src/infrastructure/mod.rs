//! Infrastructure Layer - Database implementations

pub mod db;
pub mod repository;

pub use repository::PostgresInventoryRepository;
