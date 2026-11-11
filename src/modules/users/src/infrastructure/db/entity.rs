//! Users database entity (`users` table)

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, default = "Uuid::new_v4()")]
    pub id: Uuid,

    #[sea_orm(unique)]
    pub username: String,

    pub password_hash: String,

    pub role: String,

    /// JSON array ของ module key เช่น `["inventory","hrm"]`
    pub modules: Json,

    pub employee_id: Option<Uuid>,

    #[sea_orm(default = true)]
    pub is_active: bool,

    pub last_login_at: Option<NaiveDateTime>,

    #[sea_orm(default = "Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,

    #[sea_orm(default = "Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
