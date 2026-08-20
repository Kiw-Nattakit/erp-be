//! Supplier database entity

use sea_orm::entity::prelude::*;
use chrono::{NaiveDateTime, Utc};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "suppliers")]
pub struct Model {
    #[sea_orm(primary_key, default = "Uuid::new_v4()")]
    pub id: Uuid,
    
    #[sea_orm(unique)]
    pub supplier_code: String,
    
    pub name: String,
    
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub payment_terms: Option<String>,
    
    #[sea_orm(default = true)]
    pub is_active: bool,
    
    #[sea_orm(default = "Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    
    #[sea_orm(default = "Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
