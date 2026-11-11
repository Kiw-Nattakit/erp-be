//! Align `skus.reorder_point` / `skus.safety_stock` with the Rust entity.
//!
//! The SKU table was created with `.decimal()` (SQL `numeric`) for both
//! threshold columns, but `sku::infrastructure::db::entity::Model` maps them to
//! `i64`. On a freshly migrated database SeaORM therefore failed to decode the
//! row:
//!
//! ```text
//! 400 {"error":"Database error: Query Error: error occurred while decoding
//!      column \"reorder_point\": mismatched types ..."}
//! ```
//!
//! which broke `GET /api/v1/skus` (and every endpoint that lists SKUs) for
//! everybody. The domain type is an integer `Quantity(i64)`, so the columns are
//! converted to `bigint`; fractional leftovers are rounded.

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240104_000001_align_sku_quantity_types"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                ALTER TABLE skus
                    ALTER COLUMN reorder_point TYPE bigint USING round(reorder_point)::bigint,
                    ALTER COLUMN safety_stock  TYPE bigint USING round(safety_stock)::bigint;
                "#,
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                ALTER TABLE skus
                    ALTER COLUMN reorder_point TYPE numeric USING reorder_point::numeric,
                    ALTER COLUMN safety_stock  TYPE numeric USING safety_stock::numeric;
                "#,
            )
            .await?;

        Ok(())
    }
}
