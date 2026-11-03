//! SKU Application Service

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::{DomainError, Quantity, Sku, SkuCode, SkuRepository};

use super::{
    CreateSkuCommand, CreateSkuResponse, DeleteSkuResponse, ListSkusQuery, PaginatedSkuResponse,
    SkuResponse, UpdateSkuCommand, UpdateSkuResponse,
};

/// SKU application service
pub struct SkuService {
    repository: Arc<dyn SkuRepository>,
}

impl SkuService {
    pub fn new(repository: Arc<dyn SkuRepository>) -> Self {
        Self { repository }
    }

    /// Create a new SKU
    pub async fn create(
        &self,
        command: CreateSkuCommand,
    ) -> Result<CreateSkuResponse, DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        let sku_code = SkuCode::new(&command.sku_code)?;

        // Check for duplicate code
        if self
            .repository
            .exists_by_code(&sku_code)
            .await
            .map_err(DomainError::from)?
        {
            return Err(DomainError::DuplicateSkuCode(sku_code.value().to_string()));
        }

        let reorder_point = Quantity::new(command.reorder_point.unwrap_or(0))
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        let safety_stock = Quantity::new(command.safety_stock.unwrap_or(0))
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        let sku = Sku::new(
            sku_code,
            command.name,
            command.unit.unwrap_or_else(|| "PCS".to_string()),
            command.category,
            reorder_point,
            safety_stock,
        )?;

        self.repository
            .save(&sku)
            .await
            .map_err(DomainError::from)?;

        Ok(CreateSkuResponse {
            sku: SkuResponse::from(sku),
            message: "SKU created successfully".to_string(),
        })
    }

    /// Update an existing SKU
    pub async fn update(
        &self,
        id: Uuid,
        command: UpdateSkuCommand,
    ) -> Result<UpdateSkuResponse, DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        let mut sku = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::SkuNotFound(id.to_string()))?;

        // Update details if provided
        if command.name.is_some()
            || command.description.is_some()
            || command.category.is_some()
            || command.unit.is_some()
        {
            sku.update_details(
                command.name.unwrap_or_else(|| sku.name.clone()),
                command.description.or_else(|| sku.description.clone()),
                command.category.or_else(|| sku.category.clone()),
                command.unit.unwrap_or_else(|| sku.unit.clone()),
            )?;
        }

        // Update inventory settings if provided
        if command.reorder_point.is_some() || command.safety_stock.is_some() {
            let reorder_point =
                Quantity::new(command.reorder_point.unwrap_or(sku.reorder_point.value()))
                    .map_err(|e| DomainError::Validation(e.to_string()))?;

            let safety_stock =
                Quantity::new(command.safety_stock.unwrap_or(sku.safety_stock.value()))
                    .map_err(|e| DomainError::Validation(e.to_string()))?;

            sku.update_inventory_settings(reorder_point, safety_stock)?;
        }

        self.repository
            .update(&sku)
            .await
            .map_err(DomainError::from)?;

        Ok(UpdateSkuResponse {
            sku: SkuResponse::from(sku),
            message: "SKU updated successfully".to_string(),
        })
    }

    /// Delete (deactivate) a SKU
    pub async fn delete(&self, id: Uuid) -> Result<DeleteSkuResponse, DomainError> {
        let sku = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::SkuNotFound(id.to_string()))?;

        self.repository
            .delete(id)
            .await
            .map_err(DomainError::from)?;

        Ok(DeleteSkuResponse {
            id,
            message: format!("SKU '{}' deactivated successfully", sku.name),
        })
    }

    /// Get a SKU by ID
    pub async fn get_by_id(&self, id: Uuid) -> Result<SkuResponse, DomainError> {
        let sku = self
            .repository
            .find_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::SkuNotFound(id.to_string()))?;

        Ok(SkuResponse::from(sku))
    }

    /// Get a SKU by code
    pub async fn get_by_code(&self, code: &str) -> Result<SkuResponse, DomainError> {
        let sku_code = SkuCode::new(code)?;
        let sku = self
            .repository
            .find_by_code(&sku_code)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::SkuNotFound(code.to_string()))?;

        Ok(SkuResponse::from(sku))
    }

    /// List SKUs
    pub async fn list(&self, query: ListSkusQuery) -> Result<PaginatedSkuResponse, DomainError> {
        let skus = if let Some(category) = &query.category {
            self.repository
                .find_by_category(category)
                .await
                .map_err(DomainError::from)?
        } else if query.active_only.unwrap_or(true) {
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

        // Apply search filter if provided
        let skus: Vec<Sku> = if let Some(search) = &query.search {
            let search_lower = search.to_lowercase();
            skus.into_iter()
                .filter(|s| {
                    s.name.to_lowercase().contains(&search_lower)
                        || s.sku_code.value().to_lowercase().contains(&search_lower)
                })
                .collect()
        } else {
            skus
        };

        let total = skus.len() as i64;
        let page = query.page.unwrap_or(1);
        let page_size = query.page_size.unwrap_or(100);

        Ok(PaginatedSkuResponse::new(skus, total, page, page_size))
    }
}
