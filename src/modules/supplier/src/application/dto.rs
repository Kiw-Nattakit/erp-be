//! Supplier DTOs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::domain::Supplier;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplierResponse {
    pub id: Uuid,
    pub supplier_code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub payment_terms: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Supplier> for SupplierResponse {
    fn from(supplier: Supplier) -> Self {
        Self {
            id: supplier.id,
            supplier_code: supplier.supplier_code.value().to_string(),
            name: supplier.name,
            contact_person: supplier.contact_person,
            email: supplier.email,
            phone: supplier.phone,
            address: supplier.address,
            tax_id: supplier.tax_id,
            payment_terms: supplier.payment_terms,
            is_active: supplier.is_active,
            created_at: supplier.created_at,
            updated_at: supplier.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedSupplierResponse {
    pub data: Vec<SupplierResponse>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

impl PaginatedSupplierResponse {
    pub fn new(data: Vec<Supplier>, total: i64, page: u32, page_size: u32) -> Self {
        let total_pages = if page_size > 0 {
            ((total as f64) / (page_size as f64)).ceil() as u32
        } else {
            0
        };
        
        Self {
            data: data.into_iter().map(SupplierResponse::from).collect(),
            total,
            page,
            page_size,
            total_pages,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSupplierResponse {
    pub supplier: SupplierResponse,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSupplierResponse {
    pub supplier: SupplierResponse,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteSupplierResponse {
    pub id: Uuid,
    pub message: String,
}
