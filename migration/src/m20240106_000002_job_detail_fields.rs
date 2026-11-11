//! ฟิลด์รายละเอียดใบงานที่ระบบเดิมกรอกจริงทุกใบ แต่ v2 ยังไม่มีที่เก็บ
//!
//! ที่มาจาก dump `admin_support.sql` (`tbl_service` 69 ใบงาน):
//!
//! | ของเดิม | fill rate | ที่เก็บใหม่ |
//! |---|---|---|
//! | `port_name` / `port_province` (ท่าเรือที่นัด) | 69/69 | `service_jobs.port_name/port_province` |
//! | `con_name` / `con_tel` / `con_email` (ผู้ติดต่อบนเรือ) | 69/69 | `vessel_contacts` (มีตารางแล้ว) + `service_jobs.contact_id` |
//! | `voip_no` (เบอร์ VoIP ของเรือ) | 69/69 | `vessels.voip_no` |
//! | `remark_create` | 69/69 | `service_jobs.remark` (มีแล้ว — เปิดให้ส่งตอนสร้างใน API) |
//!
//! ส่วนอุปกรณ์ต่อใบ (`service_job_equipment` = `tbl_service_detail` 390 แถว) และ
//! เอกสารอ้างอิง (`service_job_documents` = `tbl_service_docs` 3 แถว) มีตารางอยู่แล้ว
//! รอบนี้แค่เปิด API ให้เขียนได้ (ไม่ต้องแก้ schema)

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240106_000002_job_detail_fields"
    }
}

const UP: &str = r#"
-- ท่าเรือที่นัด (ของเดิมเก็บเป็นข้อความต่อใบ ไม่ใช่ master)
ALTER TABLE service_jobs
    ADD COLUMN IF NOT EXISTS port_name     varchar(100),
    ADD COLUMN IF NOT EXISTS port_province varchar(100);

-- ผู้ติดต่อบนเรือที่ใช้ในใบงานนี้ (master อยู่ที่ vessel_contacts)
ALTER TABLE service_jobs
    ADD COLUMN IF NOT EXISTS contact_id uuid REFERENCES vessel_contacts(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_service_jobs_contact ON service_jobs (contact_id);

-- เบอร์ VoIP ของเรือ (ของเดิม copy ลงทุกใบ)
ALTER TABLE vessels
    ADD COLUMN IF NOT EXISTS voip_no varchar(30);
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
                ALTER TABLE service_jobs
                    DROP COLUMN IF EXISTS port_name,
                    DROP COLUMN IF EXISTS port_province,
                    DROP COLUMN IF EXISTS contact_id;
                ALTER TABLE vessels DROP COLUMN IF EXISTS voip_no;
                "#,
            )
            .await?;
        Ok(())
    }
}
