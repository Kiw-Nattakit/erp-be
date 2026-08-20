//! SKU Database Repository Implementation

pub mod entity;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, DatabaseConnection, 
    EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
};
use uuid::Uuid;

use crate::domain::{DomainError, Quantity, Sku, SkuCode, SkuRepository};

pub use entity::{ActiveModel, Column, Entity};

/// Convert database model to domain entity
fn model_to_domain(model: entity::Model) -> Sku {
    let sku_code = SkuCode::new(&model.sku_code)
        .expect("Valid SKU code from database");
    let reorder_point = Quantity::new(model.reorder_point)
        .expect("Non-negative quantity from database");
    let safety_stock = Quantity::new(model.safety_stock)
        .expect("Non-negative quantity from database");
    
    let created_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.created_at, Utc);
    let updated_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.updated_at, Utc);
    
    Sku::restore(
        model.id,
        sku_code,
        model.name,
        model.description,
        model.unit,
        model.category,
        reorder_point,
        safety_stock,
        model.is_active,
        created_at,
        updated_at,
    ).expect("Valid SKU data from database")
}

/// Convert domain entity to active model
fn domain_to_active(sku: &Sku) -> ActiveModel {
    ActiveModel {
        id: ActiveValue::Set(sku.id),
        sku_code: ActiveValue::Set(sku.sku_code.value().to_string()),
        name: ActiveValue::Set(sku.name.clone()),
        description: ActiveValue::Set(sku.description.clone()),
        unit: ActiveValue::Set(sku.unit.clone()),
        category: ActiveValue::Set(sku.category.clone()),
        reorder_point: ActiveValue::Set(sku.reorder_point.value()),
        safety_stock: ActiveValue::Set(sku.safety_stock.value()),
        is_active: ActiveValue::Set(sku.is_active),
        created_at: ActiveValue::Set(sku.created_at.naive_utc()),
        updated_at: ActiveValue::Set(sku.updated_at.naive_utc()),
    }
}

/// PostgreSQL implementation of SkuRepository
#[derive(Clone)]
pub struct PostgresSkuRepository {
    db: DatabaseConnection,
}

impl PostgresSkuRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl SkuRepository for PostgresSkuRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Sku>, crate::domain::RepositoryError> {
        let result = Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(result.map(model_to_domain))
    }
    
    async fn find_by_code(&self, code: &SkuCode) -> Result<Option<Sku>, crate::domain::RepositoryError> {
        let result = Entity::find()
            .filter(Column::SkuCode.eq(code.value()))
            .one(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(result.map(model_to_domain))
    }
    
    async fn find_all(&self) -> Result<Vec<Sku>, crate::domain::RepositoryError> {
        let results = Entity::find()
            .order_by_asc(Column::SkuCode)
            .all(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(results.into_iter().map(model_to_domain).collect())
    }
    
    async fn find_all_active(&self) -> Result<Vec<Sku>, crate::domain::RepositoryError> {
        let results = Entity::find()
            .filter(Column::IsActive.eq(true))
            .order_by_asc(Column::SkuCode)
            .all(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(results.into_iter().map(model_to_domain).collect())
    }
    
    async fn find_by_category(&self, category: &str) -> Result<Vec<Sku>, crate::domain::RepositoryError> {
        let results = Entity::find()
            .filter(Column::Category.eq(category))
            .filter(Column::IsActive.eq(true))
            .order_by_asc(Column::SkuCode)
            .all(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(results.into_iter().map(model_to_domain).collect())
    }
    
    async fn save(&self, sku: &Sku) -> Result<(), crate::domain::RepositoryError> {
        let active_model = domain_to_active(sku);
        active_model.insert(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        Ok(())
    }
    
    async fn update(&self, sku: &Sku) -> Result<(), crate::domain::RepositoryError> {
        let active_model = domain_to_active(sku);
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
    
    async fn exists_by_code(&self, code: &SkuCode) -> Result<bool, crate::domain::RepositoryError> {
        let count = Entity::find()
            .filter(Column::SkuCode.eq(code.value()))
            .count(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        
        Ok(count > 0)
    }
}
