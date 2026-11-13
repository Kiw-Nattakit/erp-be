//! SeaORM entities for the purchase flow.
//!
//! Tables are created by migrations
//! `m20240101_000005_create_purchase_tables` (PR + PO) and
//! `m20240101_000006_create_goods_receipt_and_transaction_tables` (GR).
//!
//! Quantities/prices are stored as `numeric(…)` in PostgreSQL, hence `Decimal`.

use chrono::{NaiveDate, NaiveDateTime};
use sea_orm::entity::prelude::*;

/// `purchase_requisition` - purchase requisition header.
pub mod prs {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "purchase_requisition")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub pr_number: String,
        pub requester_id: String,
        pub requester_name: String,
        pub department: Option<String>,
        pub status: String,
        pub requested_at: NaiveDateTime,
        pub approved_at: Option<NaiveDateTime>,
        pub approved_by: Option<String>,
        pub notes: Option<String>,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `pr_line_item` - purchase requisition line items.
pub mod pr_line_items {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "pr_line_item")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub pr_id: Uuid,
        pub sku_id: Uuid,
        pub warehouse_id: Uuid,
        pub requested_quantity: Decimal,
        pub unit: String,
        pub notes: Option<String>,
        pub created_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `purchase_order` - purchase order header.
pub mod pos {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "purchase_order")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub po_number: String,
        pub pr_id: Option<Uuid>,
        pub supplier_id: Option<Uuid>,
        pub supplier_name: String,
        pub supplier_contact: Option<String>,
        pub warehouse_id: Uuid,
        pub status: String,
        pub order_date: NaiveDate,
        pub expected_delivery_date: Option<NaiveDate>,
        pub received_at: Option<NaiveDateTime>,
        pub total_amount: Decimal,
        pub notes: Option<String>,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `po_line_item` - purchase order line items.
pub mod po_line_items {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "po_line_item")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub po_id: Uuid,
        pub sku_id: Uuid,
        pub ordered_quantity: Decimal,
        pub received_quantity: Decimal,
        pub unit_price: Decimal,
        pub unit: String,
        pub created_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `goods_receipt` - goods receipt header.
pub mod grs {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "goods_receipt")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub gr_number: String,
        pub po_id: Option<Uuid>,
        pub warehouse_id: Uuid,
        pub received_by: String,
        pub received_at: NaiveDateTime,
        pub status: String,
        pub notes: Option<String>,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `gr_line_item` - goods receipt line items.
pub mod gr_line_items {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "gr_line_item")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub gr_id: Uuid,
        pub sku_id: Uuid,
        pub received_quantity: Decimal,
        pub unit: String,
        pub condition_notes: Option<String>,
        pub serial_numbers: Json,
        pub created_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}
