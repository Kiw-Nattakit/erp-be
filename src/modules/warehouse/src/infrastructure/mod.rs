//! Warehouse Infrastructure Module
//! 
//! Database implementation using SeaORM

pub mod db;

pub use db::Entity;
pub use db::PostgresWarehouseRepository;
