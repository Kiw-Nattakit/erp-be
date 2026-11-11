//! F4 + ต้นทุนวัสดุ (§13.1 ข้อ 1, 3–5)
//!
//! 1) **ต้นทุนวัสดุ** — snapshot ราคา ณ วันเคลื่อนไหว
//!    `skus.standard_cost` (ราคามาตรฐานที่ตั้งไว้) → `inventory_transactions.unit_cost`
//!    ⇒ ต้นทุนย้อนหลังไม่เปลี่ยนเมื่อแก้ราคา SKU ทีหลัง
//! 2) **Recurrence (PM รายเดือน/รายปี)** — `recurrence_rule` + `recurrence_until`
//!    + `recurrence_parent_id` (ใบที่เกิดจากรอบก่อน) → ระบบสร้าง planned ใบถัดไปให้เมื่อปิดงาน
//! 3) **ทะเบียนอุปกรณ์บนเรือ** (`vessel_equipment`) แทน `old_equipment`
//!    — auto-register จากอุปกรณ์ในใบงานตอนปิดงาน (install/replace/remove)
//! 4) **ATP** — เพิ่ม template 2 ชุดใน report engine (`atp_survey`, `atp_installation`)
//!    ไม่ต้องมีตารางใหม่ (answers jsonb)

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240107_000001_f4_costs_recurrence_registry"
    }
}

const UP: &str = r#"
-- ============================================================ 1) ต้นทุนวัสดุ
ALTER TABLE skus
    ADD COLUMN IF NOT EXISTS standard_cost numeric(14,2) NOT NULL DEFAULT 0;

ALTER TABLE inventory_transactions
    ADD COLUMN IF NOT EXISTS unit_cost numeric(14,2);

COMMENT ON COLUMN inventory_transactions.unit_cost IS
    'ราคาต่อหน่วยที่ snapshot ตอนเกิดรายการ (จาก skus.standard_cost)';

-- ======================================================== 2) recurrence (PM)
ALTER TABLE service_jobs
    ADD COLUMN IF NOT EXISTS recurrence_rule  varchar(20),
    ADD COLUMN IF NOT EXISTS recurrence_until date,
    ADD COLUMN IF NOT EXISTS recurrence_parent_id uuid REFERENCES service_jobs(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_service_jobs_recurrence_parent
    ON service_jobs (recurrence_parent_id);

COMMENT ON COLUMN service_jobs.recurrence_rule IS
    'monthly | quarterly | semiannual | annual — ปิดงานแล้วสร้าง planned ใบถัดไป';

-- ==================================================== 3) ทะเบียนอุปกรณ์บนเรือ
CREATE TABLE IF NOT EXISTS vessel_equipment (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    vessel_id     uuid NOT NULL REFERENCES vessels(id) ON DELETE CASCADE,
    job_id        uuid REFERENCES service_jobs(id) ON DELETE SET NULL,
    code          varchar(100),
    name          varchar(200) NOT NULL,
    serial_number varchar(100),
    quantity      numeric(18,4) NOT NULL DEFAULT 1,
    status        varchar(20) NOT NULL DEFAULT 'installed',
    installed_at  date,
    removed_at    date,
    note          varchar(500),
    created_at    timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at    timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT chk_vessel_equipment_status CHECK (status IN ('installed', 'removed'))
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_vessel_equipment_serial
    ON vessel_equipment (vessel_id, serial_number)
    WHERE serial_number IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_vessel_equipment_vessel
    ON vessel_equipment (vessel_id, status);

-- ==================================================================== 4) ATP
INSERT INTO service_report_templates (key, name, product, header_fields, sections) VALUES
('atp_survey', 'ATP — Survey', 'ATP', $hdr$[
  {"code":"po_no","label":"Purchase Order No","kind":"text"},
  {"code":"mmsi","label":"MMSI","kind":"text"},
  {"code":"ves_location","label":"Vessel location","kind":"text"}
]$hdr$::jsonb, $sec$[
  {"code":"1","title":"Customer propose details","items":[
    {"code":"1.1","label":"Service package ที่เสนอ","kind":"text"},
    {"code":"1.2","label":"Satellite ที่ใช้","kind":"text"},
    {"code":"1.3","label":"Network diagram/ผังระบบ","kind":"text"},
    {"code":"1.4","label":"ตำแหน่งติดตั้งที่สำรวจ (antenna/rack)","kind":"text"}
  ]},
  {"code":"2","title":"Network & devices","items":[
    {"code":"2.1","label":"General communication devices พร้อม","kind":"pass_fail"},
    {"code":"2.2","label":"Voice (VoIP) พร้อม","kind":"pass_fail"},
    {"code":"2.3","label":"พื้นที่เดินสาย/เจาะผนังได้","kind":"checked"}
  ]}
]$sec$::jsonb)
ON CONFLICT (key) DO NOTHING;

INSERT INTO service_report_templates (key, name, product, header_fields, sections) VALUES
('atp_installation', 'ATP — Installation / Final Acceptance', 'ATP', $hdr$[
  {"code":"po_no","label":"Purchase Order No","kind":"text"},
  {"code":"mmsi","label":"MMSI","kind":"text"},
  {"code":"ves_location","label":"Vessel location","kind":"text"}
]$hdr$::jsonb, $sec$[
  {"code":"1","title":"Service description","items":[
    {"code":"1.1","label":"Service package","kind":"text"},
    {"code":"1.2","label":"Satellite","kind":"text"},
    {"code":"1.3","label":"Network diagram","kind":"text"}
  ]},
  {"code":"3","title":"System functional test","items":[
    {"code":"3.1","label":"Satellite acquisition test","kind":"pass_fail"},
    {"code":"3.2","label":"Satellite communication system test","kind":"pass_fail"},
    {"code":"3.3","label":"Internet access via WIFI access point test","kind":"pass_fail"},
    {"code":"3.4","label":"Service monitoring / captive portal","kind":"pass_fail"},
    {"code":"3.5","label":"Physical installation of equipment (Appendix A)","kind":"checked"}
  ]},
  {"code":"4","title":"Additional information","items":[
    {"code":"4.1","label":"หมายเหตุเพิ่มเติม / ข้อจำกัดหน้างาน","kind":"text"}
  ]}
]$sec$::jsonb)
ON CONFLICT (key) DO NOTHING;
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
                DROP TABLE IF EXISTS vessel_equipment;
                ALTER TABLE service_jobs
                    DROP COLUMN IF EXISTS recurrence_rule,
                    DROP COLUMN IF EXISTS recurrence_until,
                    DROP COLUMN IF EXISTS recurrence_parent_id;
                ALTER TABLE inventory_transactions DROP COLUMN IF EXISTS unit_cost;
                ALTER TABLE skus DROP COLUMN IF EXISTS standard_cost;
                DELETE FROM service_report_templates WHERE key IN ('atp_survey','atp_installation');
                "#,
            )
            .await?;
        Ok(())
    }
}
