//! Transfer database entity

use sea_orm::entity::prelude::*;
use chrono::{NaiveDateTime, Utc};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "warehouse_transfers")]
pub struct Model {
    #[sea_orm(primary_key, default = "Uuid::new_v4()")]
    pub id: Uuid,
    
    #[sea_orm(unique)]
    pub transfer_number: String,
    
    pub from_warehouse_id: Uuid,
    
    pub to_warehouse_id: Uuid,
    
    #[sea_orm(default = "PENDING")]
    pub status: String,
    
    pub initiated_by: String,
    
    pub approved_by: Option<String>,
    
    #[sea_orm(default = "Utc::now().naive_utc()")]
    pub initiated_at: NaiveDateTime,
    
    pub approved_at: Option<NaiveDateTime>,
    
    pub completed_at: Option<NaiveDateTime>,
    
    pub notes: Option<String>,
    
    #[sea_orm(default = "Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    
    #[sea_orm(default = "Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
    
    // Optimistic locking version
    #[sea_orm(default = 0)]
    pub version: i64,
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
