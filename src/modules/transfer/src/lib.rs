//! Transfer Module
//!
//! DDD module for warehouse transfers

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use application::{
    ApproveTransferCommand, CancelTransferCommand, CompleteTransferCommand, CreateTransferCommand,
    ListTransfersQuery, PaginatedTransferResponse, TransferResponse, TransferService,
};
pub use domain::{DomainError as TransferDomainError, TransferRepository, WarehouseTransfer};
pub use infrastructure::PostgresTransferRepository;
pub use presentation::create_router;
