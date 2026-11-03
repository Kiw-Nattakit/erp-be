//! Supplier Database Repository Implementation

pub mod entity;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder,
};
use uuid::Uuid;

use crate::domain::{Supplier, SupplierCode, SupplierRepository};

pub use entity::{ActiveModel, Column, Entity};

/// Convert database model to domain entity
fn model_to_domain(model: entity::Model) -> Supplier {
    let supplier_code =
        SupplierCode::new(&model.supplier_code).expect("Valid supplier code from database");

    let created_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.created_at, Utc);
    let updated_at: DateTime<Utc> = DateTime::from_naive_utc_and_offset(model.updated_at, Utc);

    Supplier::restore(
        model.id,
        supplier_code,
        model.name,
        model.contact_person,
        model.email,
        model.phone,
        model.address,
        model.tax_id,
        model.payment_terms,
        model.is_active,
        created_at,
        updated_at,
    )
    .expect("Valid supplier data from database")
}

/// Convert domain entity to active model
fn domain_to_active(supplier: &Supplier) -> ActiveModel {
    ActiveModel {
        id: ActiveValue::Set(supplier.id),
        supplier_code: ActiveValue::Set(supplier.supplier_code.value().to_string()),
        name: ActiveValue::Set(supplier.name.clone()),
        contact_person: ActiveValue::Set(supplier.contact_person.clone()),
        email: ActiveValue::Set(supplier.email.clone()),
        phone: ActiveValue::Set(supplier.phone.clone()),
        address: ActiveValue::Set(supplier.address.clone()),
        tax_id: ActiveValue::Set(supplier.tax_id.clone()),
        payment_terms: ActiveValue::Set(supplier.payment_terms.clone()),
        is_active: ActiveValue::Set(supplier.is_active),
        created_at: ActiveValue::Set(supplier.created_at.naive_utc()),
        updated_at: ActiveValue::Set(supplier.updated_at.naive_utc()),
    }
}

/// PostgreSQL implementation of SupplierRepository
#[derive(Clone)]
pub struct PostgresSupplierRepository {
    db: DatabaseConnection,
}

impl PostgresSupplierRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl SupplierRepository for PostgresSupplierRepository {
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<Supplier>, crate::domain::RepositoryError> {
        let result = Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;

        Ok(result.map(model_to_domain))
    }

    async fn find_by_code(
        &self,
        code: &SupplierCode,
    ) -> Result<Option<Supplier>, crate::domain::RepositoryError> {
        let result = Entity::find()
            .filter(Column::SupplierCode.eq(code.value()))
            .one(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;

        Ok(result.map(model_to_domain))
    }

    async fn find_all(&self) -> Result<Vec<Supplier>, crate::domain::RepositoryError> {
        let results = Entity::find()
            .order_by_asc(Column::Name)
            .all(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;

        Ok(results.into_iter().map(model_to_domain).collect())
    }

    async fn find_all_active(&self) -> Result<Vec<Supplier>, crate::domain::RepositoryError> {
        let results = Entity::find()
            .filter(Column::IsActive.eq(true))
            .order_by_asc(Column::Name)
            .all(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;

        Ok(results.into_iter().map(model_to_domain).collect())
    }

    async fn save(&self, supplier: &Supplier) -> Result<(), crate::domain::RepositoryError> {
        let active_model = domain_to_active(supplier);
        active_model
            .insert(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;
        Ok(())
    }

    async fn update(&self, supplier: &Supplier) -> Result<(), crate::domain::RepositoryError> {
        let active_model = domain_to_active(supplier);
        active_model
            .update(&self.db)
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

    async fn exists_by_code(
        &self,
        code: &SupplierCode,
    ) -> Result<bool, crate::domain::RepositoryError> {
        let count = Entity::find()
            .filter(Column::SupplierCode.eq(code.value()))
            .count(&self.db)
            .await
            .map_err(|e| crate::domain::RepositoryError::Database(e))?;

        Ok(count > 0)
    }
}
