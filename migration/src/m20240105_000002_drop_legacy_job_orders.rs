//! ถอดตาราง `job_orders` รุ่นแรกออก
//!
//! โมดูล `job_order` เดิม (title/description/assignee/due_date) ถูกแทนที่ด้วย
//! `service_job` (Group → Vessel → Project → Job ตาม `docs/LEGACY_SUPPORT_PROCESS.md`)
//! แล้ว จึงเก็บกวาดตารางเก่า (ข้อมูลเป็นข้อมูล demo เท่านั้น ยังไม่มีการใช้งานจริง)

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240105_000002_drop_legacy_job_orders"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS job_orders CASCADE;")
            .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // ไม่กู้คืนตารางเดิม (schema ถูกแทนที่แล้ว) — ย้อนกลับได้ด้วย migration
        // m20240101_000002_create_job_order_table ในสภาพแวดล้อมใหม่เท่านั้น
        Ok(())
    }
}
