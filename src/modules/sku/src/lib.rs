//! SKU Module

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

pub use domain::{DomainError as SkuDomainError, Quantity, Sku, SkuCode, SkuRepository};
pub use application::{
    SkuService,
    CreateSkuCommand, UpdateSkuCommand, DeleteSkuCommand,
    GetSkuQuery, GetSkuByCodeQuery, ListSkusQuery,
    SkuResponse, PaginatedSkuResponse,
};
pub use infrastructure::PostgresSkuRepository;
pub use presentation::create_router;
