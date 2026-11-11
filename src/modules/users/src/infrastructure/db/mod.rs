//! PostgreSQL implementation ของ `UserRepository`
//!
//! รวม helper ที่ `main.rs` ใช้ตอน login (`find_active_by_username`,
//! `touch_last_login`) ไว้ที่นี่ เพื่อให้ entity ของตาราง `users` อยู่ที่เดียว

pub mod entity;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, QuerySelect, Set,
};
use uuid::Uuid;

use crate::domain::{RepositoryError, User, UserRepository};

pub use entity::{ActiveModel, Column, Entity};

fn model_to_domain(model: entity::Model) -> User {
    let last_login_at = model
        .last_login_at
        .map(|value| DateTime::from_naive_utc_and_offset(value, Utc));

    User::restore(
        model.id,
        model.username,
        model.password_hash,
        model.role,
        JsonModules::to_vec(model.modules),
        model.employee_id,
        model.is_active,
        last_login_at,
        DateTime::from_naive_utc_and_offset(model.created_at, Utc),
        DateTime::from_naive_utc_and_offset(model.updated_at, Utc),
    )
}

/// แปลง `Json` (array ของ string) เป็น `Vec<String>` แบบไม่ panic
struct JsonModules;

impl JsonModules {
    fn to_vec(value: sea_orm::JsonValue) -> Vec<String> {
        value
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(|text| text.to_string()))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn from_slice(modules: &[String]) -> sea_orm::JsonValue {
        sea_orm::JsonValue::Array(
            modules
                .iter()
                .map(|module| sea_orm::JsonValue::String(module.clone()))
                .collect(),
        )
    }
}

fn domain_to_active(user: &User) -> ActiveModel {
    ActiveModel {
        id: Set(user.id),
        username: Set(user.username.clone()),
        password_hash: Set(user.password_hash.clone()),
        role: Set(user.role.clone()),
        modules: Set(JsonModules::from_slice(&user.modules)),
        employee_id: Set(user.employee_id),
        is_active: Set(user.is_active),
        last_login_at: Set(user.last_login_at.map(|value| value.naive_utc())),
        created_at: Set(user.created_at.naive_utc()),
        updated_at: Set(user.updated_at.naive_utc()),
    }
}

/// PostgreSQL implementation
#[derive(Clone)]
pub struct PostgresUserRepository {
    db: DatabaseConnection,
}

impl PostgresUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, RepositoryError> {
        Ok(Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(RepositoryError::Database)?
            .map(model_to_domain))
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, RepositoryError> {
        Ok(Entity::find()
            .filter(Column::Username.eq(username.trim().to_lowercase()))
            .one(&self.db)
            .await
            .map_err(RepositoryError::Database)?
            .map(model_to_domain))
    }

    async fn list(
        &self,
        search: Option<&str>,
        active_only: bool,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<User>, i64), RepositoryError> {
        let mut query = Entity::find();

        if let Some(term) = search {
            query = query.filter(Column::Username.contains(term));
        }
        if active_only {
            query = query.filter(Column::IsActive.eq(true));
        }

        let total = query
            .clone()
            .count(&self.db)
            .await
            .map_err(RepositoryError::Database)? as i64;

        let rows = query
            .order_by_asc(Column::Username)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok((rows.into_iter().map(model_to_domain).collect(), total))
    }

    async fn save(&self, user: &User) -> Result<(), RepositoryError> {
        domain_to_active(user)
            .insert(&self.db)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }

    async fn update(&self, user: &User) -> Result<(), RepositoryError> {
        domain_to_active(user)
            .update(&self.db)
            .await
            .map_err(RepositoryError::Database)?;
        Ok(())
    }

    async fn count_active_admins(&self, excluding: Option<Uuid>) -> Result<i64, RepositoryError> {
        let mut query = Entity::find()
            .filter(Column::Role.eq(crate::domain::ADMIN_ROLE))
            .filter(Column::IsActive.eq(true));

        if let Some(id) = excluding {
            query = query.filter(Column::Id.ne(id));
        }

        let count = query
            .count(&self.db)
            .await
            .map_err(RepositoryError::Database)?;

        Ok(count as i64)
    }
}

/// Login: หา user ที่ยัง active จาก username (ใช้ใน `main.rs`)
pub async fn find_active_by_username(
    db: &DatabaseConnection,
    username: &str,
) -> Result<Option<User>, sea_orm::DbErr> {
    Ok(Entity::find()
        .filter(Column::Username.eq(username.trim().to_lowercase()))
        .filter(Column::IsActive.eq(true))
        .one(db)
        .await?
        .map(model_to_domain))
}

/// Login: อัปเดต `last_login_at` (ใช้ใน `main.rs`)
pub async fn touch_last_login(db: &DatabaseConnection, user: &User) -> Result<(), sea_orm::DbErr> {
    let now = Utc::now();

    let mut active = domain_to_active(user);
    active.last_login_at = Set(Some(now.naive_utc()));
    active.updated_at = Set(now.naive_utc());
    active.update(db).await?;
    Ok(())
}
