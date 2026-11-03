//! Stock integrity constraints.
//!
//! The first batch of migrations created `inventory_levels` /
//! `inventory_transactions` without any uniqueness or value guarantees, which
//! meant the same (sku, warehouse) pair could be inserted twice (breaking the
//! `SELECT … FOR UPDATE` logic in `stock_service`) and quantities could go
//! negative at the DB level.
//!
//! This migration adds:
//!   * unique (sku_id, warehouse_id) on `inventory_levels`
//!   * unique `idempotency_key` on `inventory_transactions` (NULLs allowed)
//!   * `quantity >= 0`, `reserved_quantity >= 0` checks on `inventory_levels`
//!   * `quantity <> 0` check on `inventory_transactions`

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240102_000001_stock_constraints"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE UNIQUE INDEX IF NOT EXISTS uq_inventory_levels_sku_warehouse
                    ON inventory_levels (sku_id, warehouse_id);

                CREATE UNIQUE INDEX IF NOT EXISTS uq_inventory_transactions_idempotency_key
                    ON inventory_transactions (idempotency_key)
                    WHERE idempotency_key IS NOT NULL;

                DO $$
                BEGIN
                    IF NOT EXISTS (
                        SELECT 1 FROM pg_constraint
                        WHERE conname = 'chk_inventory_levels_quantity_non_negative'
                    ) THEN
                        ALTER TABLE inventory_levels
                            ADD CONSTRAINT chk_inventory_levels_quantity_non_negative
                            CHECK (quantity >= 0);
                    END IF;

                    IF NOT EXISTS (
                        SELECT 1 FROM pg_constraint
                        WHERE conname = 'chk_inventory_levels_reserved_non_negative'
                    ) THEN
                        ALTER TABLE inventory_levels
                            ADD CONSTRAINT chk_inventory_levels_reserved_non_negative
                            CHECK (reserved_quantity >= 0);
                    END IF;

                    IF NOT EXISTS (
                        SELECT 1 FROM pg_constraint
                        WHERE conname = 'chk_inventory_transactions_quantity_nonzero'
                    ) THEN
                        ALTER TABLE inventory_transactions
                            ADD CONSTRAINT chk_inventory_transactions_quantity_nonzero
                            CHECK (quantity <> 0);
                    END IF;
                END
                $$;

                CREATE INDEX IF NOT EXISTS idx_inventory_transactions_sku_created
                    ON inventory_transactions (sku_id, created_at DESC);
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
                DROP INDEX IF EXISTS idx_inventory_transactions_sku_created;
                DROP INDEX IF EXISTS uq_inventory_transactions_idempotency_key;
                DROP INDEX IF EXISTS uq_inventory_levels_sku_warehouse;

                ALTER TABLE inventory_levels
                    DROP CONSTRAINT IF EXISTS chk_inventory_levels_quantity_non_negative,
                    DROP CONSTRAINT IF EXISTS chk_inventory_levels_reserved_non_negative;

                ALTER TABLE inventory_transactions
                    DROP CONSTRAINT IF EXISTS chk_inventory_transactions_quantity_nonzero;
                "#,
            )
            .await?;

        Ok(())
    }
}
