//! SeaORM entities for the multi-warehouse stock model.
//!
//! These tables (`inventory_levels`, `inventory_transactions`) are created by
//! migrations `m20240101_000003_create_inventory_level_table` and
//! `m20240101_000006_create_goods_receipt_and_transaction_tables`, and back the
//! `/api/v1/inventory*` endpoints.
//!
//! `inventory_items` (see `entity.rs`) is the legacy flat item table and is
//! unrelated to these entities.

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

/// `inventory_levels` - stock on hand per (sku, warehouse).
pub mod levels {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "inventory_levels")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub sku_id: Uuid,
        pub warehouse_id: Uuid,
        pub quantity: Decimal,
        pub reserved_quantity: Decimal,
        pub reorder_point: Decimal,
        pub version: i64,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `inventory_transactions` - append-only stock movement ledger.
pub mod transactions {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "inventory_transactions")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub transaction_number: String,
        pub transaction_type: String,
        pub sku_id: Uuid,
        pub warehouse_id: Uuid,
        pub quantity: Decimal,
        pub reference_type: Option<String>,
        pub reference_id: Option<Uuid>,
        pub reference_number: Option<String>,
        pub notes: Option<String>,
        pub created_by: String,
        pub created_at: NaiveDateTime,
        pub idempotency_key: Option<String>,
        pub related_transaction_id: Option<Uuid>,
        /// ราคาต่อหน่วยที่ snapshot ตอนเกิดรายการ (null = ยังไม่ตั้งราคา)
        pub unit_cost: Option<Decimal>,
        /// ปลายทางของ movement: WAREHOUSE | VESSEL | SCRAP | EXPIRED
        pub location_type: Option<String>,
        pub location_id: Option<Uuid>,
        /// expired | damaged | scrap | lost — เฉพาะรายการตัดจำหน่าย
        pub write_off_reason: Option<String>,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// Read-only projection of `skus` (only the columns the balance view needs).
pub mod skus {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "skus")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub sku_code: String,
        pub name: String,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// Read-only projection of `warehouses`.
pub mod warehouses {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "warehouses")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub code: String,
        pub name: String,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}
