//! Goods Receipt line — Serial Numbers ที่รับเข้าคลัง
//!
//! SN ถูกบันทึกตอน **รับของเข้า (GR)** เพราะเป็นจุดที่ของเข้าคลังจริง
//! แล้ว `purchase::create_gr` จะลงทะเบียน SN เหล่านั้นใน `sku_serials`
//! ด้วยสถานะ `in_stock` + คลังของใบรับนั้น
//!
//! เก็บเป็น jsonb ต่อบรรทัด (`["SN001","SN002"]`) เพื่อให้เปิดใบรับย้อนหลัง
//! แล้วเห็น SN ที่กรอกไว้ครบ

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240110_000001_gr_line_serials"
    }
}

const UP: &str = r#"
ALTER TABLE gr_line_item
    ADD COLUMN IF NOT EXISTS serial_numbers jsonb NOT NULL DEFAULT '[]'::jsonb;

COMMENT ON COLUMN gr_line_item.serial_numbers IS
    'SN ที่รับเข้าคลังในบรรทัดนี้ — purchase::create_gr ลงทะเบียนลง sku_serials (status=in_stock)';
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
            .execute_unprepared("ALTER TABLE gr_line_item DROP COLUMN IF EXISTS serial_numbers;")
            .await?;
        Ok(())
    }
}
