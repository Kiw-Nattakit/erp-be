//! Supplier Commands

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
pub struct CreateSupplierCommand {
    pub supplier_code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub payment_terms: Option<String>,
}

impl CreateSupplierCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.supplier_code.trim().is_empty() {
            return Err("Supplier code is required".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("Supplier name is required".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSupplierCommand {
    pub name: Option<String>,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub payment_terms: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeleteSupplierCommand {
    pub id: Uuid,
    pub force: bool,
}
