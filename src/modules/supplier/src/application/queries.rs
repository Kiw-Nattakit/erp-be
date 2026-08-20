//! Supplier Queries

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
pub struct GetSupplierQuery {
    pub id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GetSupplierByCodeQuery {
    pub code: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListSuppliersQuery {
    pub active_only: Option<bool>,
    pub search: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

impl Default for ListSuppliersQuery {
    fn default() -> Self {
        Self {
            active_only: Some(true),
            search: None,
            page: Some(1),
            page_size: Some(100),
        }
    }
}
