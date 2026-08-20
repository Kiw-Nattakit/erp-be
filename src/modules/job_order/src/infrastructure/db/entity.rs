//! SeaORM Entity for job_orders table

use sea_orm::entity::prelude::*;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "job_orders")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    #[sea_orm(unique)]
    pub order_number: String,
    #[sea_orm(column = "title")]
    pub title: String,
    #[sea_orm(column = "description")]
    pub description: Option<String>,
    #[sea_orm(column = "status")]
    pub status: String,
    #[sea_orm(column = "priority")]
    pub priority: i32,
    #[sea_orm(column = "created_at")]
    pub created_at: DateTimeUtc,
    #[sea_orm(column = "updated_at")]
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
