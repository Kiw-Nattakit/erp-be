//! Foreign keys / indexes that were missing on the stock tables.
//!
//! `inventory_levels` referenced `skus` / `warehouses` by convention only, so a
//! deleted SKU or warehouse left orphaned stock rows behind (and the balance
//! endpoints then showed rows that could never be joined back).

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240103_000003_inventory_level_foreign_keys"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                -- ลบแถวที่อ้างถึง SKU/คลังที่ถูกลบไปแล้ว (กัน FK สร้างไม่ผ่าน)
                DELETE FROM inventory_levels levels
                WHERE NOT EXISTS (SELECT 1 FROM skus sku WHERE sku.id = levels.sku_id)
                   OR NOT EXISTS (SELECT 1 FROM warehouses wh WHERE wh.id = levels.warehouse_id);

                DO $$
                BEGIN
                    IF NOT EXISTS (
                        SELECT 1 FROM pg_constraint WHERE conname = 'fk_inventory_levels_sku'
                    ) THEN
                        ALTER TABLE inventory_levels
                            ADD CONSTRAINT fk_inventory_levels_sku
                            FOREIGN KEY (sku_id) REFERENCES skus (id) ON DELETE RESTRICT;
                    END IF;

                    IF NOT EXISTS (
                        SELECT 1 FROM pg_constraint WHERE conname = 'fk_inventory_levels_warehouse'
                    ) THEN
                        ALTER TABLE inventory_levels
                            ADD CONSTRAINT fk_inventory_levels_warehouse
                            FOREIGN KEY (warehouse_id) REFERENCES warehouses (id) ON DELETE RESTRICT;
                    END IF;
                END
                $$;

                CREATE INDEX IF NOT EXISTS idx_inventory_levels_warehouse
                    ON inventory_levels (warehouse_id);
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
                DROP INDEX IF EXISTS idx_inventory_levels_warehouse;
                ALTER TABLE inventory_levels DROP CONSTRAINT IF EXISTS fk_inventory_levels_warehouse;
                ALTER TABLE inventory_levels DROP CONSTRAINT IF EXISTS fk_inventory_levels_sku;
                "#,
            )
            .await?;

        Ok(())
    }
}
