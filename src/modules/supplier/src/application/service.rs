//! Supplier Application Service

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::{DomainError, Supplier, SupplierCode, SupplierRepository};

use super::{
    CreateSupplierCommand, CreateSupplierResponse, DeleteSupplierResponse, ListSuppliersQuery,
    PaginatedSupplierResponse, SupplierResponse, UpdateSupplierCommand, UpdateSupplierResponse,
};

pub struct SupplierService {
    repository: Arc<dyn SupplierRepository>,
}

impl SupplierService {
    pub fn new(repository: Arc<dyn SupplierRepository>) -> Self {
        Self { repository }
    }

    pub async fn create(
        &self,
        command: CreateSupplierCommand,
    ) -> Result<CreateSupplierResponse, DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        let supplier_code = SupplierCode::new(&command.supplier_code)?;

        if self
            .repository
            .exists_by_code(&supplier_code)
            .await
            .map_err(DomainError::from)?
        {
            return Err(DomainError::DuplicateSupplierCode(
                supplier_code.value().to_string(),
            ));
        }

        let supplier = Supplier::new(
            supplier_code,
            command.name,
            command.contact_person,
            command.email,
            command.phone,
            command.address,
            command.tax_id,
            command.payment_terms,
        )?;

        self.repository
            .save(&supplier)
            .await
            .map_err(DomainError::from)?;

        Ok(CreateSupplierResponse {
            supplier: SupplierResponse::from(supplier),
            message: "Supplier created successfully".to_string(),
        })
    }

    pub async fn update(
        &self,
        id: Uuid,
        command: UpdateSupplierCommand,
    ) -> Result<UpdateSupplierResponse, DomainError> {
        let mut supplier = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::SupplierNotFound(id.to_string()))?;

        supplier.update(
            command.name.unwrap_or_else(|| supplier.name.clone()),
            command
                .contact_person
                .or_else(|| supplier.contact_person.clone()),
            command.email.or_else(|| supplier.email.clone()),
            command.phone.or_else(|| supplier.phone.clone()),
            command.address.or_else(|| supplier.address.clone()),
            command.tax_id.or_else(|| supplier.tax_id.clone()),
            command
                .payment_terms
                .or_else(|| supplier.payment_terms.clone()),
        )?;

        self.repository
            .update(&supplier)
            .await
            .map_err(DomainError::from)?;

        Ok(UpdateSupplierResponse {
            supplier: SupplierResponse::from(supplier),
            message: "Supplier updated successfully".to_string(),
        })
    }

    pub async fn delete(&self, id: Uuid) -> Result<DeleteSupplierResponse, DomainError> {
        let supplier = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::SupplierNotFound(id.to_string()))?;

        self.repository
            .delete(id)
            .await
            .map_err(DomainError::from)?;

        Ok(DeleteSupplierResponse {
            id,
            message: format!("Supplier '{}' deactivated successfully", supplier.name),
        })
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<SupplierResponse, DomainError> {
        let supplier = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::SupplierNotFound(id.to_string()))?;

        Ok(SupplierResponse::from(supplier))
    }

    pub async fn get_by_code(&self, code: &str) -> Result<SupplierResponse, DomainError> {
        let supplier_code = SupplierCode::new(code)?;
        let supplier = self
            .repository
            .find_by_code(&supplier_code)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::SupplierNotFound(code.to_string()))?;

        Ok(SupplierResponse::from(supplier))
    }

    pub async fn list(
        &self,
        query: ListSuppliersQuery,
    ) -> Result<PaginatedSupplierResponse, DomainError> {
        let suppliers = if query.active_only.unwrap_or(true) {
            self.repository
                .find_all_active()
                .await
                .map_err(DomainError::from)?
        } else {
            self.repository
                .find_all()
                .await
                .map_err(DomainError::from)?
        };

        let suppliers: Vec<Supplier> = if let Some(search) = &query.search {
            let search_lower = search.to_lowercase();
            suppliers
                .into_iter()
                .filter(|s| {
                    s.name.to_lowercase().contains(&search_lower)
                        || s.supplier_code
                            .value()
                            .to_lowercase()
                            .contains(&search_lower)
                })
                .collect()
        } else {
            suppliers
        };

        let total = suppliers.len() as i64;
        let page = query.page.unwrap_or(1);
        let page_size = query.page_size.unwrap_or(100);

        Ok(PaginatedSupplierResponse::new(
            suppliers, total, page, page_size,
        ))
    }
}
