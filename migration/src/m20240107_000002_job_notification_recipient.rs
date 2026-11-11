//! ปลายทางของ notification สำหรับงาน Service Job (F4 §13.1 ข้อ 6)
//!
//! ปัญหา: `notifications` ถูกสร้างให้ HRM ใช้และมี FK `recipient_id → employees(id)`
//! แต่การแจ้งเตือนของใบงานต้องส่งถึง **user ที่มีสิทธิ์โมดูล job_order** ซึ่งไม่จำเป็น
//! ต้องผูกกับพนักงาน HRM (เช่น admin) → insert เดิมล้มด้วย FK แล้วถูกกลืนเงียบ ๆ
//!
//! ทางแก้: เพิ่มคอลัมน์ `recipient_user_id → users(id)` สำหรับแจ้งเตือนระดับระบบ
//! และปล่อย `recipient_id` เป็น nullable (HRM ยังกรอกเสมอเหมือนเดิม)
//! — ตารางเดียวมีสองผู้รับตามชนิดข้อความ ไม่ต้องมี inbox ที่สอง

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240107_000002_job_notification_recipient"
    }
}

const UP: &str = r#"
ALTER TABLE notifications
    ALTER COLUMN recipient_id DROP NOT NULL;

ALTER TABLE notifications
    ADD COLUMN IF NOT EXISTS recipient_user_id uuid REFERENCES users(id) ON DELETE CASCADE;

COMMENT ON COLUMN notifications.recipient_user_id IS
    'ผู้รับระดับระบบ (users.id) — ใช้กับแจ้งเตือนใบงาน; HRM ใช้ recipient_id (employees.id)';

CREATE INDEX IF NOT EXISTS idx_notifications_recipient_user
    ON notifications (recipient_user_id, is_read, created_at DESC);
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
                DELETE FROM notifications WHERE recipient_id IS NULL;
                DROP INDEX IF EXISTS idx_notifications_recipient_user;
                ALTER TABLE notifications DROP COLUMN IF EXISTS recipient_user_id;
                ALTER TABLE notifications ALTER COLUMN recipient_id SET NOT NULL;
                "#,
            )
            .await?;
        Ok(())
    }
}
