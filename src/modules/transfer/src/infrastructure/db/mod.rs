//! Transfer Database Repository Implementation

pub mod entity;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, DatabaseConnection, 
    EntityTrait, QueryFilter, QueryOrder,
};
use uuid::Uuid;

use crate::domain::{error::RepositoryError, TransferRepository, TransferStatus, WarehouseTransfer, TransferLineItem};
pub use entity::{ActiveModel, Column, Entity};

fn model_to_domain(model: entity::Model) -> WarehouseTransfer {
    let created_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.created_at, Utc);
    let updated_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.updated_at, Utc);
    let initiated_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.initiated_at, Utc);
    
    let status = match model.status.as_str() {
        "IN_TRANSIT" => TransferStatus::InTransit,
        "COMPLETED" => TransferStatus::Completed,
        "CANCELLED" => TransferStatus::Cancelled,
        _ => TransferStatus::Pending,
    };
    
    let approved_at = model.approved_at.map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc));
    let completed_at = model.completed_at.map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc));
    
    WarehouseTransfer {
        id: model.id,
        transfer_number: model.transfer_number,
        from_warehouse_id: model.from_warehouse_id,
        to_warehouse_id: model.to_warehouse_id,
        status,
        line_items: vec![], // Simplified - load separately in production
        initiated_by: model.initiated_by,
        approved_by: model.approved_by,
        initiated_at,
        approved_at,
        completed_at,
        notes: model.notes,
        created_at,
        updated_at,
    }
}

/// PostgreSQL implementation of TransferRepository
#[derive(Clone)]
pub struct PostgresTransferRepository {
    db: DatabaseConnection,
}

impl PostgresTransferRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl TransferRepository for PostgresTransferRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<WarehouseTransfer>, RepositoryError> {
        let result = Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e))?;
        
        Ok(result.map(model_to_domain))
    }
    
    async fn find_by_number(&self, number: &str) -> Result<Option<WarehouseTransfer>, RepositoryError> {
        let result = Entity::find()
            .filter(Column::TransferNumber.eq(number))
            .one(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e))?;
        
        Ok(result.map(model_to_domain))
    }
    
    async fn find_all(&self) -> Result<Vec<WarehouseTransfer>, RepositoryError> {
        let results = Entity::find()
            .order_by_desc(Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e))?;
        
        Ok(results.into_iter().map(model_to_domain).collect())
    }
    
    async fn find_by_status(&self, status: &str) -> Result<Vec<WarehouseTransfer>, RepositoryError> {
        let results = Entity::find()
            .filter(Column::Status.eq(status))
            .order_by_desc(Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e))?;
        
        Ok(results.into_iter().map(model_to_domain).collect())
    }
    
    async fn save(&self, transfer: &WarehouseTransfer) -> Result<(), RepositoryError> {
        let active_model = ActiveModel {
            id: ActiveValue::Set(transfer.id),
            transfer_number: ActiveValue::Set(transfer.transfer_number.clone()),
            from_warehouse_id: ActiveValue::Set(transfer.from_warehouse_id),
            to_warehouse_id: ActiveValue::Set(transfer.to_warehouse_id),
            status: ActiveValue::Set(transfer.status.as_str().to_string()),
            initiated_by: ActiveValue::Set(transfer.initiated_by.clone()),
            approved_by: ActiveValue::Set(transfer.approved_by.clone()),
            initiated_at: ActiveValue::Set(transfer.initiated_at.naive_utc()),
            approved_at: ActiveValue::Set(transfer.approved_at.map(|dt| dt.naive_utc())),
            completed_at: ActiveValue::Set(transfer.completed_at.map(|dt| dt.naive_utc())),
            notes: ActiveValue::Set(transfer.notes.clone()),
            created_at: ActiveValue::Set(transfer.created_at.naive_utc()),
            updated_at: ActiveValue::Set(transfer.updated_at.naive_utc()),
            version: ActiveValue::Set(0),
        };
        
        active_model.insert(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e))?;
        
        Ok(())
    }
    
    async fn update(&self, transfer: &WarehouseTransfer) -> Result<(), RepositoryError> {
        let active_model = ActiveModel {
            id: ActiveValue::Set(transfer.id),
            transfer_number: ActiveValue::Set(transfer.transfer_number.clone()),
            from_warehouse_id: ActiveValue::Set(transfer.from_warehouse_id),
            to_warehouse_id: ActiveValue::Set(transfer.to_warehouse_id),
            status: ActiveValue::Set(transfer.status.as_str().to_string()),
            initiated_by: ActiveValue::Set(transfer.initiated_by.clone()),
            approved_by: ActiveValue::Set(transfer.approved_by.clone()),
            initiated_at: ActiveValue::Set(transfer.initiated_at.naive_utc()),
            approved_at: ActiveValue::Set(transfer.approved_at.map(|dt| dt.naive_utc())),
            completed_at: ActiveValue::Set(transfer.completed_at.map(|dt| dt.naive_utc())),
            notes: ActiveValue::Set(transfer.notes.clone()),
            created_at: ActiveValue::Set(transfer.created_at.naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
            version: ActiveValue::Set(0),
        };
        
        active_model.update(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e))?;
        
        Ok(())
    }
    
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e))?;
        Ok(())
    }
}
