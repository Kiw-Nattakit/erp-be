//! SeaORM entity + lookups for the `users` table.
//!
//! Replaces the hard-coded username/password match that used to live in
//! `main.rs`; credentials now live in PostgreSQL with PBKDF2 hashes.

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

/// `users`
pub mod entity {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "users")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub username: String,
        pub password_hash: String,
        pub role: String,
        /// JSON array of module keys, e.g. `["inventory","purchase"]`.
        pub modules: Json,
        pub employee_id: Option<Uuid>,
        pub is_active: bool,
        pub last_login_at: Option<DateTime<Utc>>,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

pub use entity::{ActiveModel, Column, Entity, Model};

/// Data needed to issue a token for a successfully authenticated user.
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub id: Uuid,
    pub username: String,
    pub role: String,
    pub modules: Vec<String>,
    pub employee_id: Option<Uuid>,
}

impl Model {
    pub fn modules_list(&self) -> Vec<String> {
        self.modules
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|value| value.as_str().map(|text| text.to_string()))
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Find an active user by username (case-insensitive).
pub async fn find_active_by_username(
    db: &DatabaseConnection,
    username: &str,
) -> Result<Option<Model>, DbError> {
    let username = username.trim().to_lowercase();

    Entity::find()
        .filter(Column::Username.eq(username))
        .filter(Column::IsActive.eq(true))
        .one(db)
        .await
}

/// Find a user by username regardless of the `is_active` flag.
pub async fn find_by_username(
    db: &DatabaseConnection,
    username: &str,
) -> Result<Option<Model>, DbError> {
    let username = username.trim().to_lowercase();

    Entity::find()
        .filter(Column::Username.eq(username))
        .one(db)
        .await
}

/// Record a successful login.
pub async fn touch_last_login(db: &DatabaseConnection, user: &Model) -> Result<(), DbError> {
    let mut active: ActiveModel = user.clone().into();
    active.last_login_at = Set(Some(Utc::now()));
    active.updated_at = Set(Utc::now());
    active.update(db).await?;
    Ok(())
}

/// Create a user with an already-hashed password (used by seeding/tests).
pub async fn create_user(
    db: &DatabaseConnection,
    username: &str,
    password_hash: &str,
    role: &str,
    modules: Vec<String>,
    employee_id: Option<Uuid>,
) -> Result<Model, DbError> {
    let now = Utc::now();
    let active = ActiveModel {
        id: Set(Uuid::new_v4()),
        username: Set(username.trim().to_lowercase()),
        password_hash: Set(password_hash.to_string()),
        role: Set(role.to_string()),
        modules: Set(Json::Array(
            modules
                .into_iter()
                .map(|module| Json::String(module))
                .collect(),
        )),
        employee_id: Set(employee_id),
        is_active: Set(true),
        last_login_at: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    };

    active.insert(db).await
}

/// Shorthand for the error type used by the callers above.
pub type DbError = sea_orm::DbErr;
