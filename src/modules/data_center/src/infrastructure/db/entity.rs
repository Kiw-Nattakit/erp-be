//! SeaORM Entity for data_centers table

use sea_orm::entity::prelude::*;
use chrono::DateTime;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "data_centers")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    #[sea_orm(column = "name")]
    pub name: String,
    #[sea_orm(column = "location")]
    pub location: String,
    #[sea_orm(column = "capacity")]
    pub capacity: i32,
    #[sea_orm(column = "current_usage")]
    pub current_usage: i32,
    #[sea_orm(column = "created_at")]
    pub created_at: DateTimeUtc,
    #[sea_orm(column = "updated_at")]
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
