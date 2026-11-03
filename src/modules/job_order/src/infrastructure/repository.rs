//! PostgreSQL Repository Implementation

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, QueryOrder};
use uuid::Uuid;

use super::db::Entity;
use crate::domain::{
    entity::{JobOrder, JobOrderStatus, Priority},
    error::RepositoryError,
};

#[derive(Clone)]
pub struct PostgresJobOrderRepository {
    db: DatabaseConnection,
}

impl PostgresJobOrderRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<JobOrder>, RepositoryError> {
        let result = Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(result.map(model_to_domain))
    }

    pub async fn save(&self, order: &JobOrder) -> Result<(), RepositoryError> {
        let active_model = domain_to_active(order);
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

    pub async fn list(&self) -> Result<Vec<JobOrder>, RepositoryError> {
        let results = Entity::find()
            .order_by_asc(super::db::entity::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(results.into_iter().map(model_to_domain).collect())
    }
}

fn model_to_domain(model: super::db::Model) -> JobOrder {
    JobOrder {
        id: model.id,
        order_number: model.order_number,
        title: model.title,
        description: model.description,
        status: match model.status.as_str() {
            "pending" => JobOrderStatus::Pending,
            "in_progress" => JobOrderStatus::InProgress,
            "completed" => JobOrderStatus::Completed,
            "cancelled" => JobOrderStatus::Cancelled,
            _ => JobOrderStatus::Pending,
        },
        priority: match model.priority {
            0 => Priority::Low,
            1 => Priority::Normal,
            2 => Priority::High,
            _ => Priority::Critical,
        },
        created_at: model.created_at,
        updated_at: model.updated_at,
    }
}

fn domain_to_active(order: &JobOrder) -> super::db::ActiveModel {
    use sea_orm::ActiveValue::Set;

    super::db::ActiveModel {
        id: Set(order.id),
        order_number: Set(order.order_number.clone()),
        title: Set(order.title.clone()),
        description: Set(order.description.clone()),
        status: Set(order.status.as_str().to_string()),
        priority: Set(order.priority as i32),
        created_at: Set(order.created_at),
        updated_at: Set(order.updated_at),
    }
}
