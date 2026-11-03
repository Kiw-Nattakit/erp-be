//! Postgres Repository Implementation

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::domain::entity::{Employee, EmployeeStatus};
use crate::domain::repository::EmployeeRepository;
use crate::domain::RepositoryError;
use crate::infrastructure::db::entity::{ActiveModel, Column, Entity as EmployeeEntity};

#[derive(Clone)]
pub struct PostgresEmployeeRepository {
    db: DatabaseConnection,
}

impl PostgresEmployeeRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Alias for find_all() - list all employees
    pub async fn list(&self) -> Result<Vec<Employee>, RepositoryError> {
        self.find_all().await
    }

    fn model_to_entity(model: crate::infrastructure::db::entity::Model) -> Employee {
        let status = match model.status.as_str() {
            "Active" => EmployeeStatus::Active,
            "Inactive" => EmployeeStatus::Inactive,
            "OnLeave" => EmployeeStatus::OnLeave,
            "Terminated" => EmployeeStatus::Terminated,
            _ => EmployeeStatus::Active,
        };

        // Convert NaiveDateTime to DateTime<Utc>
        let to_utc = |dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc);

        Employee {
            id: model.id,
            employee_number: model.employee_number,
            first_name: model.first_name,
            last_name: model.last_name,
            email: model.email,
            department: model.department,
            position: model.position,
            status,
            hire_date: to_utc(model.hire_date),
            created_at: to_utc(model.created_at),
            updated_at: to_utc(model.updated_at),
        }
    }
}

#[async_trait]
impl EmployeeRepository for PostgresEmployeeRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Employee>, RepositoryError> {
        let result = EmployeeEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(result.map(Self::model_to_entity))
    }

    async fn find_by_employee_number(
        &self,
        employee_number: &str,
    ) -> Result<Option<Employee>, RepositoryError> {
        let result = EmployeeEntity::find()
            .filter(Column::EmployeeNumber.eq(employee_number))
            .one(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(result.map(Self::model_to_entity))
    }

    async fn find_all(&self) -> Result<Vec<Employee>, RepositoryError> {
        let results = EmployeeEntity::find()
            .all(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(results.into_iter().map(Self::model_to_entity).collect())
    }

    async fn find_active(&self) -> Result<Vec<Employee>, RepositoryError> {
        let results = EmployeeEntity::find()
            .filter(Column::Status.eq("Active"))
            .all(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(results.into_iter().map(Self::model_to_entity).collect())
    }

    async fn find_by_department(
        &self,
        _department_id: Uuid,
    ) -> Result<Vec<Employee>, RepositoryError> {
        // For now, just return all employees
        // In a real implementation, you'd have a department field
        let results = EmployeeEntity::find()
            .all(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(results.into_iter().map(Self::model_to_entity).collect())
    }

    async fn find_by_manager(&self, _manager_id: Uuid) -> Result<Vec<Employee>, RepositoryError> {
        // For now, return all employees
        let results = EmployeeEntity::find()
            .all(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(results.into_iter().map(Self::model_to_entity).collect())
    }

    async fn save(&self, employee: &Employee) -> Result<(), RepositoryError> {
        let status_str = match employee.status {
            EmployeeStatus::Active => "Active",
            EmployeeStatus::Inactive => "Inactive",
            EmployeeStatus::OnLeave => "OnLeave",
            EmployeeStatus::Terminated => "Terminated",
        };

        // Convert DateTime<Utc> to NaiveDateTime
        let to_naive = |dt: DateTime<Utc>| dt.naive_utc();

        let active_model = ActiveModel {
            id: sea_orm::Set(employee.id),
            employee_number: sea_orm::Set(employee.employee_number.clone()),
            first_name: sea_orm::Set(employee.first_name.clone()),
            last_name: sea_orm::Set(employee.last_name.clone()),
            email: sea_orm::Set(employee.email.clone()),
            department: sea_orm::Set(employee.department.clone()),
            position: sea_orm::Set(employee.position.clone()),
            status: sea_orm::Set(status_str.to_string()),
            hire_date: sea_orm::Set(to_naive(employee.hire_date)),
            created_at: sea_orm::Set(to_naive(employee.created_at)),
            updated_at: sea_orm::Set(to_naive(employee.updated_at)),
        };

        EmployeeEntity::insert(active_model)
            .exec(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn update(&self, employee: &Employee) -> Result<(), RepositoryError> {
        let status_str = match employee.status {
            EmployeeStatus::Active => "Active",
            EmployeeStatus::Inactive => "Inactive",
            EmployeeStatus::OnLeave => "OnLeave",
            EmployeeStatus::Terminated => "Terminated",
        };

        let to_naive = |dt: DateTime<Utc>| dt.naive_utc();

        let active_model = ActiveModel {
            id: sea_orm::Set(employee.id),
            employee_number: sea_orm::Set(employee.employee_number.clone()),
            first_name: sea_orm::Set(employee.first_name.clone()),
            last_name: sea_orm::Set(employee.last_name.clone()),
            email: sea_orm::Set(employee.email.clone()),
            department: sea_orm::Set(employee.department.clone()),
            position: sea_orm::Set(employee.position.clone()),
            status: sea_orm::Set(status_str.to_string()),
            hire_date: sea_orm::Set(to_naive(employee.hire_date)),
            created_at: sea_orm::Set(to_naive(employee.created_at)),
            updated_at: sea_orm::Set(to_naive(Utc::now())),
        };

        EmployeeEntity::update(active_model)
            .exec(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        EmployeeEntity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }
}
