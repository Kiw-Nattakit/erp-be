//! REST API module

pub mod handler;
pub mod stock_handler;

pub use handler::create_router;
pub use stock_handler::create_v1_router;
