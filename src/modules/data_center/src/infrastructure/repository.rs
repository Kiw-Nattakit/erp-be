//! PostgreSQL Repository Implementation

use sea_orm::{
    ActiveModelTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryOrder, QuerySelect,
};
use uuid::Uuid;

use super::db::Entity;
use crate::domain::{error::RepositoryError, DataCenter};

#[derive(Clone)]
pub struct PostgresDataCenterRepository {
    db: DatabaseConnection,
}

impl PostgresDataCenterRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<DataCenter>, RepositoryError> {
        let result = Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(result.map(model_to_domain))
    }

    pub async fn save(&self, dc: &DataCenter) -> Result<(), RepositoryError> {
        let active_model = domain_to_active(dc);
        active_model
            .insert(&self.db)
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

    pub async fn list(
        &self,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<DataCenter>, i64), RepositoryError> {
        let total = Entity::find()
            .count(&self.db)
            .await
            .map_err(RepositoryError::Database)? as i64;

        let results = Entity::find()
            .order_by_asc(super::db::entity::Column::Name)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok((results.into_iter().map(model_to_domain).collect(), total))
    }
}

fn model_to_domain(model: super::db::Model) -> DataCenter {
    DataCenter {
        id: model.id,
        name: model.name,
        location: model.location,
        capacity: model.capacity,
        current_usage: model.current_usage,
        created_at: model.created_at,
        updated_at: model.updated_at,
    }
}

fn domain_to_active(dc: &DataCenter) -> super::db::ActiveModel {
    use sea_orm::ActiveValue::Set;

    super::db::ActiveModel {
        id: Set(dc.id),
        name: Set(dc.name.clone()),
        location: Set(dc.location.clone()),
        capacity: Set(dc.capacity),
        current_usage: Set(dc.current_usage),
        created_at: Set(dc.created_at),
        updated_at: Set(dc.updated_at),
    }
}
