//! Supplier Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainError;

/// Value object for Supplier Code
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SupplierCode(String);

impl SupplierCode {
    pub fn new(code: impl Into<String>) -> Result<Self, DomainError> {
        let code = code.into().to_uppercase();

        if code.len() < 2 {
            return Err(DomainError::InvalidSupplierCode(
                "Supplier code must be at least 2 characters".to_string(),
            ));
        }

        if code.len() > 50 {
            return Err(DomainError::InvalidSupplierCode(
                "Supplier code must not exceed 50 characters".to_string(),
            ));
        }

        if !code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(DomainError::InvalidSupplierCode(
                "Supplier code must contain only letters, numbers, and dashes".to_string(),
            ));
        }

        Ok(Self(code))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SupplierCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Supplier Entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Supplier {
    pub id: Uuid,
    pub supplier_code: SupplierCode,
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

impl Supplier {
    pub fn new(
        supplier_code: SupplierCode,
        name: String,
        contact_person: Option<String>,
        email: Option<String>,
        phone: Option<String>,
        address: Option<String>,
        tax_id: Option<String>,
        payment_terms: Option<String>,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidSupplierName(
                "Supplier name cannot be empty".to_string(),
            ));
        }

        // Validate email if provided
        if let Some(ref email) = email {
            if !email.contains('@') {
                return Err(DomainError::InvalidSupplierEmail(
                    "Invalid email format".to_string(),
                ));
            }
        }

        // Validate tax_id if provided (13 digits for Thailand)
        if let Some(ref tax_id) = tax_id {
            if !tax_id.chars().all(|c| c.is_ascii_digit()) || tax_id.len() != 13 {
                return Err(DomainError::InvalidTaxId(
                    "Tax ID must be exactly 13 digits".to_string(),
                ));
            }
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            supplier_code,
            name: name.trim().to_string(),
            contact_person: contact_person
                .map(|c| c.trim().to_string())
                .filter(|c| !c.is_empty()),
            email,
            phone: phone
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty()),
            address: address
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty()),
            tax_id: tax_id.filter(|t| !t.is_empty()),
            payment_terms: payment_terms
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty()),
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        supplier_code: SupplierCode,
        name: String,
        contact_person: Option<String>,
        email: Option<String>,
        phone: Option<String>,
        address: Option<String>,
        tax_id: Option<String>,
        payment_terms: Option<String>,
        is_active: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidSupplierName(
                "Supplier name cannot be empty".to_string(),
            ));
        }

        Ok(Self {
            id,
            supplier_code,
            name: name.trim().to_string(),
            contact_person,
            email,
            phone,
            address,
            tax_id,
            payment_terms,
            is_active,
            created_at,
            updated_at,
        })
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Utc::now();
    }

    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Utc::now();
    }

    pub fn update(
        &mut self,
        name: String,
        contact_person: Option<String>,
        email: Option<String>,
        phone: Option<String>,
        address: Option<String>,
        tax_id: Option<String>,
        payment_terms: Option<String>,
    ) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidSupplierName(
                "Supplier name cannot be empty".to_string(),
            ));
        }

        if let Some(ref email) = email {
            if !email.contains('@') {
                return Err(DomainError::InvalidSupplierEmail(
                    "Invalid email format".to_string(),
                ));
            }
        }

        if let Some(ref tax_id) = tax_id {
            if !tax_id.chars().all(|c| c.is_ascii_digit()) || tax_id.len() != 13 {
                return Err(DomainError::InvalidTaxId(
                    "Tax ID must be exactly 13 digits".to_string(),
                ));
            }
        }

        self.name = name.trim().to_string();
        self.contact_person = contact_person
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty());
        self.email = email.filter(|e| !e.is_empty());
        self.phone = phone
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty());
        self.address = address
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty());
        self.tax_id = tax_id.filter(|t| !t.is_empty());
        self.payment_terms = payment_terms
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty());
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_supplier() {
        let supplier = Supplier::new(
            SupplierCode::new("SUP001").unwrap(),
            "Test Supplier".to_string(),
            Some("John Doe".to_string()),
            Some("john@example.com".to_string()),
            Some("0812345678".to_string()),
            Some("123 Main St".to_string()),
            Some("1234567890123".to_string()),
            Some("NET 30".to_string()),
        )
        .unwrap();

        assert_eq!(supplier.name, "Test Supplier");
        assert!(supplier.is_active);
    }

    #[test]
    fn test_invalid_email() {
        let result = Supplier::new(
            SupplierCode::new("SUP001").unwrap(),
            "Test Supplier".to_string(),
            None,
            Some("invalid-email".to_string()),
            None,
            None,
            None,
            None,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_tax_id() {
        let result = Supplier::new(
            SupplierCode::new("SUP001").unwrap(),
            "Test Supplier".to_string(),
            None,
            None,
            None,
            None,
            Some("12345".to_string()), // Invalid: not 13 digits
            None,
        );

        assert!(result.is_err());
    }
}
