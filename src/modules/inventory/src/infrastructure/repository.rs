//! PostgreSQL Repository Implementation

use chrono::{DateTime, Utc};
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, QueryOrder};
use uuid::Uuid;

use super::db::Entity;
use crate::domain::{InventoryItem, Quantity, RepositoryError, Sku};

// Postgres Repository
#[derive(Clone)]
pub struct PostgresInventoryRepository {
    db: DatabaseConnection,
}

impl PostgresInventoryRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<InventoryItem>, RepositoryError> {
        let result = Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(result.map(|m| model_to_domain(m)))
    }

    pub async fn save(&self, item: &InventoryItem) -> Result<(), RepositoryError> {
        let active_model = domain_to_active(item);
        active_model
            .insert(&self.db)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }

    pub async fn update(&self, item: &InventoryItem) -> Result<(), RepositoryError> {
        let active_model = domain_to_active(item);
        active_model
            .update(&self.db)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }

    pub async fn list(&self) -> Result<Vec<InventoryItem>, RepositoryError> {
        let results = Entity::find()
            .order_by_asc(super::db::entity::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(results.into_iter().map(model_to_domain).collect())
    }
}

// Helper: Convert SeaORM Model to Domain Entity
fn model_to_domain(model: super::db::Model) -> InventoryItem {
    let sku = Sku::new(&model.sku).unwrap_or_else(|_| Sku::new("UNKNOWN").unwrap());
    let quantity = Quantity::new(model.quantity).unwrap_or_else(|_| Quantity::zero());

    // Convert NaiveDateTime to DateTime<Utc>
    let to_utc = |dt: chrono::NaiveDateTime| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc);

    InventoryItem::restore(
        model.id,
        sku,
        model.name,
        model.description,
        quantity,
        model.location,
        model.warehouse_id,
        to_utc(model.created_at),
        to_utc(model.updated_at),
    )
    .unwrap_or_else(|_| {
        InventoryItem::new(
            Sku::new("UNKNOWN").unwrap(),
            "Unknown".to_string(),
            None,
            Quantity::zero(),
            "Unknown".to_string(),
            model.warehouse_id,
        )
        .unwrap()
    })
}

// Helper: Convert Domain Entity to SeaORM ActiveModel
fn domain_to_active(item: &InventoryItem) -> super::db::ActiveModel {
    use sea_orm::ActiveValue::Set;

    // Convert DateTime<Utc> to NaiveDateTime
    let to_naive = |dt: DateTime<Utc>| dt.naive_utc();

    super::db::ActiveModel {
        id: Set(item.id),
        sku: Set(item.sku.value().to_string()),
        name: Set(item.name.clone()),
        description: Set(item.description.clone()),
        quantity: Set(item.quantity.value()),
        location: Set(item.location.clone()),
        warehouse_id: Set(item.warehouse_id),
        created_at: Set(to_naive(item.created_at)),
        updated_at: Set(to_naive(item.updated_at)),
    }
}
