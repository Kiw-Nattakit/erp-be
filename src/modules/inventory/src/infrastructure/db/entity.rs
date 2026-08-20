//! SeaORM Entity for inventory_items table

use sea_orm::entity::prelude::*;
use chrono::Utc;

/// SeaORM Entity Model
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "inventory_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    #[sea_orm(unique)]
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub quantity: i32,
    pub location: String,
    pub warehouse_id: Uuid,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

/// Relation enum (empty for now)
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

/// ActiveModel behavior
impl ActiveModelBehavior for ActiveModel {}
