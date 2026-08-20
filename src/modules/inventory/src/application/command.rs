//! Command Handlers

use uuid::Uuid;

use crate::domain::{DomainError, InventoryItem, Quantity, Sku};
use super::dto::{CreateItemDto, UpdateItemDto};

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("Validation: {0}")]
    Validation(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

impl From<DomainError> for CommandError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::ItemNotFound(id) => CommandError::NotFound(id),
            other => CommandError::Validation(other.to_string()),
        }
    }
}

pub struct CreateItemCommand {
    pub dto: CreateItemDto,
}

impl CreateItemCommand {
    pub fn new(dto: CreateItemDto) -> Self {
        Self { dto }
    }

    pub fn execute(&self) -> Result<InventoryItem, CommandError> {
        let sku = Sku::new(&self.dto.sku)
            .map_err(|e| CommandError::Validation(e.to_string()))?;
        
        let quantity = Quantity::new(self.dto.quantity)
            .map_err(|e| CommandError::Validation(e.to_string()))?;
        
        InventoryItem::new(
            sku,
            self.dto.name.clone(),
            self.dto.description.clone(),
            quantity,
            self.dto.location.clone(),
            self.dto.warehouse_id,
        )
        .map_err(CommandError::from)
    }
}

pub struct UpdateItemCommand {
    pub dto: UpdateItemDto,
}

impl UpdateItemCommand {
    pub fn new(dto: UpdateItemDto) -> Self {
        Self { dto }
    }

    pub fn execute(&self) -> Result<(), CommandError> {
        // Validation is done in entity
        Ok(())
    }
}
