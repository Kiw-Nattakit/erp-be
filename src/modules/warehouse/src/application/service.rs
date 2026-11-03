//! Warehouse Application Service
//!
//! Implements use cases for warehouse operations

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::{DomainError, Warehouse, WarehouseRepository};

use super::{
    CreateWarehouseCommand, CreateWarehouseResponse, DeleteWarehouseResponse, ListWarehousesQuery,
    PaginatedWarehouseResponse, UpdateWarehouseCommand, UpdateWarehouseResponse, WarehouseResponse,
};

/// Warehouse application service
pub struct WarehouseService {
    repository: Arc<dyn WarehouseRepository>,
}

impl WarehouseService {
    pub fn new(repository: Arc<dyn WarehouseRepository>) -> Self {
        Self { repository }
    }

    /// Create a new warehouse
    pub async fn create(
        &self,
        command: CreateWarehouseCommand,
    ) -> Result<CreateWarehouseResponse, DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        // Check for duplicate code
        if self
            .repository
            .exists_by_code(&command.code.to_uppercase())
            .await
            .map_err(DomainError::from)?
        {
            return Err(DomainError::DuplicateWarehouseCode(command.code.clone()));
        }

        let warehouse = Warehouse::new(command.code, command.name, command.address)?;

        self.repository
            .save(&warehouse)
            .await
            .map_err(DomainError::from)?;

        Ok(CreateWarehouseResponse {
            warehouse: WarehouseResponse::from(warehouse),
            message: "Warehouse created successfully".to_string(),
        })
    }

    /// Update an existing warehouse
    pub async fn update(
        &self,
        id: Uuid,
        command: UpdateWarehouseCommand,
    ) -> Result<UpdateWarehouseResponse, DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        let mut warehouse = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::WarehouseNotFound(id.to_string()))?;

        warehouse.update(command.name, command.address)?;

        self.repository
            .update(&warehouse)
            .await
            .map_err(DomainError::from)?;

        Ok(UpdateWarehouseResponse {
            warehouse: WarehouseResponse::from(warehouse),
            message: "Warehouse updated successfully".to_string(),
        })
    }

    /// Delete (deactivate) a warehouse
    pub async fn delete(&self, id: Uuid) -> Result<DeleteWarehouseResponse, DomainError> {
        let warehouse = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::WarehouseNotFound(id.to_string()))?;

        // Note: In a real system, we would check for inventory here
        // For now, we just deactivate
        self.repository
            .delete(id)
            .await
            .map_err(DomainError::from)?;

        Ok(DeleteWarehouseResponse {
            id,
            message: format!("Warehouse '{}' deactivated successfully", warehouse.name),
        })
    }

    /// Get a warehouse by ID
    pub async fn get_by_id(&self, id: Uuid) -> Result<WarehouseResponse, DomainError> {
        let warehouse = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::WarehouseNotFound(id.to_string()))?;

        Ok(WarehouseResponse::from(warehouse))
    }

    /// Get a warehouse by code
    pub async fn get_by_code(&self, code: &str) -> Result<WarehouseResponse, DomainError> {
        let warehouse = self
            .repository
            .find_by_code(code)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::WarehouseNotFound(code.to_string()))?;

        Ok(WarehouseResponse::from(warehouse))
    }

    /// List all warehouses
    pub async fn list(
        &self,
        query: ListWarehousesQuery,
    ) -> Result<PaginatedWarehouseResponse, DomainError> {
        let warehouses = if query.active_only.unwrap_or(true) {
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

        let total = warehouses.len() as i64;
        let page = query.page.unwrap_or(1);
        let page_size = query.page_size.unwrap_or(100);

        Ok(PaginatedWarehouseResponse::new(
            warehouses, total, page, page_size,
        ))
    }
}
