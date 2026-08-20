//! Warehouse Database Repository Implementation

pub mod entity;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, DatabaseConnection, 
    EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
};
use uuid::Uuid;

use crate::domain::{DomainError, Warehouse, WarehouseRepository};

pub use entity::{ActiveModel, Column, Entity};

/// Convert database model to domain entity
fn model_to_domain(model: entity::Model) -> Warehouse {
    let created_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.created_at, Utc);
    let updated_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.updated_at, Utc);
    
    Warehouse::restore(
        model.id,
        model.code,
        model.name,
        model.address,
        model.is_active,
        created_at,
        updated_at,
    ).expect("Valid warehouse data from database")
}

/// Convert domain entity to active model
fn domain_to_active(warehouse: &Warehouse) -> ActiveModel {
    ActiveModel {
        id: ActiveValue::Set(warehouse.id),
        code: ActiveValue::Set(warehouse.code.clone()),
        name: ActiveValue::Set(warehouse.name.clone()),
        address: ActiveValue::Set(warehouse.address.clone()),
        is_active: ActiveValue::Set(warehouse.is_active),
        created_at: ActiveValue::Set(warehouse.created_at.naive_utc()),
        updated_at: ActiveValue::Set(warehouse.updated_at.naive_utc()),
    }
}

/// PostgreSQL implementation of WarehouseRepository
#[derive(Clone)]
pub struct PostgresWarehouseRepository {
    db: DatabaseConnection,
}

impl PostgresWarehouseRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl WarehouseRepository for PostgresWarehouseRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, crate::domain::RepositoryError> {
        let result = Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(result.map(model_to_domain))
    }
    
    async fn find_by_code(&self, code: &str) -> Result<Option<Warehouse>, crate::domain::RepositoryError> {
        let result = Entity::find()
            .filter(Column::Code.eq(code.to_uppercase()))
            .one(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(result.map(model_to_domain))
    }
    
    async fn find_all(&self) -> Result<Vec<Warehouse>, crate::domain::RepositoryError> {
        let results = Entity::find()
            .order_by_asc(Column::Code)
            .all(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(results.into_iter().map(model_to_domain).collect())
    }
    
    async fn find_all_active(&self) -> Result<Vec<Warehouse>, crate::domain::RepositoryError> {
        let results = Entity::find()
            .filter(Column::IsActive.eq(true))
            .order_by_asc(Column::Code)
            .all(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(results.into_iter().map(model_to_domain).collect())
    }
    
    async fn save(&self, warehouse: &Warehouse) -> Result<(), crate::domain::RepositoryError> {
        let active_model = domain_to_active(warehouse);
        active_model.insert(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        Ok(())
    }
    
    async fn update(&self, warehouse: &Warehouse) -> Result<(), crate::domain::RepositoryError> {
        let active_model = domain_to_active(warehouse);
        active_model.update(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        Ok(())
    }
    
    async fn delete(&self, id: Uuid) -> Result<(), crate::domain::RepositoryError> {
        // Hard delete for now - soft delete requires proper ActiveModel handling
        Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        Ok(())
    }
    
    async fn exists_by_code(&self, code: &str) -> Result<bool, crate::domain::RepositoryError> {
        let count = Entity::find()
            .filter(Column::Code.eq(code.to_uppercase()))
            .count(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(count > 0)
    }
}
