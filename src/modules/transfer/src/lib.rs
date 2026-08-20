//! Transfer Module
//! 
//! DDD module for warehouse transfers

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use domain::{DomainError as TransferDomainError, WarehouseTransfer, TransferRepository};
pub use application::{
    TransferService,
    CreateTransferCommand, ApproveTransferCommand, CompleteTransferCommand, CancelTransferCommand,
    ListTransfersQuery,
    TransferResponse, PaginatedTransferResponse,
};
pub use infrastructure::PostgresTransferRepository;
pub use presentation::create_router;
