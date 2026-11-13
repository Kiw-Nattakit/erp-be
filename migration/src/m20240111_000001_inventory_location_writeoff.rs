//! Inventory movement metadata — Location + write-off reason + SN expiry
//!
//! 1) `inventory_transactions.location_type/location_id`
//!    - Job Order เบิกของออกจากคลังไป **Location = เรือ** (`VESSEL` + vessel_id)
//!    - คืนของกลับเข้าคลัง (`WAREHOUSE` + warehouse_id)
//!    → ดูยอดคงเหลือบนเรือได้จาก ledger (`GET /api/v1/inventory/on-vessel`)
//!
//! 2) `inventory_transactions.write_off_reason` — `expired | damaged | scrap | lost`
//!    ใช้ตอนตัดจำหน่ายของหมดอายุ/ของเสีย (`POST /api/v1/inventory/write-off`)
//!
//! 3) `sku_serials.expires_at` + สถานะ `expired`
//!    SN ที่หมดอายุสามารถตีเป็น `expired`/`damaged` ได้จากหน้าทะเบียน SN

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240111_000001_inventory_location_writeoff"
    }
}

const UP: &str = r#"
-- ================================================= locations + write-off
ALTER TABLE inventory_transactions
    ADD COLUMN IF NOT EXISTS location_type    varchar(20),
    ADD COLUMN IF NOT EXISTS location_id      uuid,
    ADD COLUMN IF NOT EXISTS write_off_reason varchar(30);

CREATE INDEX IF NOT EXISTS idx_inventory_transactions_location
    ON inventory_transactions (location_type, location_id);

COMMENT ON COLUMN inventory_transactions.location_type IS
    'WAREHOUSE | VESSEL | SCRAP | EXPIRED — ปลายทางของ movement';
COMMENT ON COLUMN inventory_transactions.location_id IS
    'uuid ของ warehouse หรือ vessel ตาม location_type';
COMMENT ON COLUMN inventory_transactions.write_off_reason IS
    'expired | damaged | scrap | lost (เฉพาะรายการตัดจำหน่าย)';

-- ==================================================== SN expiry + status
ALTER TABLE sku_serials
    ADD COLUMN IF NOT EXISTS expires_at date;

ALTER TABLE sku_serials DROP CONSTRAINT IF EXISTS chk_sku_serials_status;
ALTER TABLE sku_serials
    ADD CONSTRAINT chk_sku_serials_status CHECK
        (status IN ('in_stock', 'issued', 'installed', 'returned', 'damaged', 'expired'));

CREATE INDEX IF NOT EXISTS idx_sku_serials_expiry
    ON sku_serials (expires_at)
    WHERE status IN ('in_stock', 'returned');
"#;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared(UP).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                DROP INDEX IF EXISTS idx_sku_serials_expiry;
                ALTER TABLE sku_serials DROP COLUMN IF EXISTS expires_at;
                ALTER TABLE sku_serials DROP CONSTRAINT IF EXISTS chk_sku_serials_status;
                ALTER TABLE sku_serials
                    ADD CONSTRAINT chk_sku_serials_status CHECK
                        (status IN ('in_stock', 'issued', 'installed', 'returned', 'damaged'));
                DROP INDEX IF EXISTS idx_inventory_transactions_location;
                ALTER TABLE inventory_transactions
                    DROP COLUMN IF EXISTS location_type,
                    DROP COLUMN IF EXISTS location_id,
                    DROP COLUMN IF EXISTS write_off_reason;
                "#,
            )
            .await?;
        Ok(())
    }
}
