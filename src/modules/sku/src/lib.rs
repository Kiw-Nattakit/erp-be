//! SKU Module

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

pub use application::{
    CreateSkuCommand, DeleteSkuCommand, GetSkuByCodeQuery, GetSkuQuery, ListSkusQuery,
    PaginatedSkuResponse, SkuResponse, SkuService, UpdateSkuCommand,
};
pub use domain::{DomainError as SkuDomainError, Quantity, Sku, SkuCode, SkuRepository};
pub use infrastructure::PostgresSkuRepository;
pub use presentation::create_router;
