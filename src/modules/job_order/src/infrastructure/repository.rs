//! PostgreSQL Repository Implementation

use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, QuerySelect,
};
use std::collections::HashMap;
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

    pub async fn find_by_order_number(
        &self,
        order_number: &str,
    ) -> Result<Option<JobOrder>, RepositoryError> {
        let result = Entity::find()
            .filter(super::db::entity::Column::OrderNumber.eq(order_number))
            .one(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(result.map(model_to_domain))
    }

    /// ชื่อ-นามสกุลของผู้รับผิดชอบ (สำหรับแสดงใน response)
    pub async fn employee_names(
        &self,
        ids: Vec<Uuid>,
    ) -> Result<HashMap<Uuid, String>, RepositoryError> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }

        let rows = super::db::employee::Entity::find()
            .filter(super::db::employee::Column::Id.is_in(ids))
            .all(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(rows
            .into_iter()
            .map(|employee| (employee.id, employee.full_name()))
            .collect())
    }

    /// รายชื่อพนักงานที่มอบหมายงานได้ (active เท่านั้น)
    pub async fn assignable_employees(
        &self,
    ) -> Result<Vec<(Uuid, String, String)>, RepositoryError> {
        let rows = super::db::employee::Entity::find()
            .filter(super::db::employee::Column::Status.eq("Active"))
            .order_by_asc(super::db::employee::Column::EmployeeNumber)
            .all(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(rows
            .into_iter()
            .map(|employee| {
                (
                    employee.id,
                    employee.employee_number.clone(),
                    employee.full_name(),
                )
            })
            .collect())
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

    pub async fn update(&self, order: &JobOrder) -> Result<(), RepositoryError> {
        domain_to_active(order)
            .update(&self.db)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }

    pub async fn list(
        &self,
        status: Option<JobOrderStatus>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<JobOrder>, i64), RepositoryError> {
        let mut query = Entity::find();
        if let Some(status) = status {
            query = query.filter(super::db::entity::Column::Status.eq(status.as_str()));
        }

        let total = query
            .clone()
            .count(&self.db)
            .await
            .map_err(RepositoryError::Database)? as i64;

        let results = query
            .order_by_desc(super::db::entity::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok((results.into_iter().map(model_to_domain).collect(), total))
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
        priority: Priority::from_i32(model.priority),
        assignee_id: model.assignee_id,
        due_date: model.due_date,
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
        priority: Set(order.priority.as_i32()),
        assignee_id: Set(order.assignee_id),
        due_date: Set(order.due_date),
        created_at: Set(order.created_at),
        updated_at: Set(order.updated_at),
    }
}
