//! F2 — Report engine: checklist ต่อระบบ + ไฟล์แนบ (ตาม `docs/LEGACY_SUPPORT_PROCESS.md` §3, §4 P1, §11.4)
//!
//! ของเดิมมี 5 ตาราง (`tbl_report_{pms,cctv,tvro,voip,vsat}`) รวม ~140 คอลัมน์
//! (`cctv1_1`, `vsat2_9`, …) → เพิ่มข้อตรวจใหม่ต้อง ALTER TABLE
//!
//! ของใหม่: **template + jsonb**
//!
//! ```text
//! service_report_templates(key, name, product, header_fields jsonb, sections jsonb)
//!     └── service_job_reports(job_id UNIQUE, template_key, header jsonb, answers jsonb,
//!                             customer_remark/comment, status draft|submitted,
//!                             signed_by, submitted_by/at)
//! ```
//!
//! - เพิ่ม checklist ใหม่ = `INSERT` แถวใหม่ใน `service_report_templates` (ไม่ต้อง migration)
//! - label/ชนิดข้อตรวจ (`pass_fail`, `green_red`, `checked`, `score_1_5`, `date`, `text`)
//!   และรหัสคอลัมน์เดิม (`legacy`) ถูกคัดลอกมาจาก view ของ CI3 (`views/pages/reports/*_report.php`,
//!   `views/print/Store.php`) เพื่อให้ย้อนดู/พิมพ์แบบเดิมได้
//! - `answers` เก็บเป็น map `{ code: value }` — ตรวจความถูกต้องของค่าที่ application layer

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240106_000001_create_job_reports"
    }
}

const UP: &str = r#"
-- =========================================================== template registry
CREATE TABLE IF NOT EXISTS service_report_templates (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    key           varchar(40)  NOT NULL UNIQUE,
    name          varchar(150) NOT NULL,
    product       varchar(40),
    header_fields jsonb        NOT NULL DEFAULT '[]'::jsonb,
    sections      jsonb        NOT NULL DEFAULT '[]'::jsonb,
    is_active     boolean      NOT NULL DEFAULT TRUE,
    created_at    timestamp    NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at    timestamp    NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- =========================================================== report per job
CREATE TABLE IF NOT EXISTS service_job_reports (
    id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id           uuid NOT NULL UNIQUE REFERENCES service_jobs(id) ON DELETE CASCADE,
    template_key     varchar(40) NOT NULL,
    header           jsonb       NOT NULL DEFAULT '{}'::jsonb,
    answers          jsonb       NOT NULL DEFAULT '{}'::jsonb,
    customer_remark  text,
    customer_comment text,
    status           varchar(20) NOT NULL DEFAULT 'draft',
    signed_by        varchar(150),
    submitted_by     varchar(150),
    submitted_at     timestamp,
    created_by       varchar(150) NOT NULL DEFAULT 'system',
    created_at       timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at       timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT chk_service_job_reports_status CHECK (status IN ('draft', 'submitted'))
);

CREATE INDEX IF NOT EXISTS idx_service_job_reports_template
    ON service_job_reports (template_key);
CREATE INDEX IF NOT EXISTS idx_service_job_reports_status
    ON service_job_reports (status);

-- =========================================================== seed 5 templates
-- 1) CCTV — ของเดิม `tbl_report_cctv` (26 คอลัมน์)
INSERT INTO service_report_templates (key, name, product, header_fields, sections) VALUES
('cctv', 'CCTV Preventive Maintenance', 'CCTV', $hdr$[
  {"code":"ves_location","label":"Vessel location","kind":"text"},
  {"code":"nvr_ip","label":"NVR IP","kind":"text"},
  {"code":"nvr_mac","label":"NVR MAC Address","kind":"text"}
]$hdr$::jsonb, $sec$[
  {"code":"1.1","title":"CCTV Online Equipment","items":[
    {"code":"1.1.1","label":"Camera (Monkey Island)","kind":"pass_fail","legacy":"cctv1_1"},
    {"code":"1.1.2","label":"Camera (Bridge Deck)","kind":"pass_fail","legacy":"cctv1_2"},
    {"code":"1.1.3","label":"NVR Status","kind":"green_red","legacy":"cctv1_3"},
    {"code":"1.1.4","label":"Rack Physical Check","kind":"checked","legacy":"cctv1_4"},
    {"code":"1.1.5","label":"UPS","kind":"pass_fail","legacy":"cctv1_5"}
  ]}
]$sec$::jsonb)
ON CONFLICT (key) DO NOTHING;

-- 2) TVRO — ของเดิม `tbl_report_tvro`
INSERT INTO service_report_templates (key, name, product, header_fields, sections) VALUES
('tvro', 'TVRO Preventive Maintenance', 'TVRO', $hdr$[
  {"code":"ves_location","label":"Vessel location","kind":"text"},
  {"code":"nvr_mac","label":"NVR MAC Address","kind":"text"}
]$hdr$::jsonb, $sec$[
  {"code":"1.1","title":"TVRO Equipment","items":[
    {"code":"1.1.1","label":"Antenna (Monkey Island)","kind":"pass_fail","legacy":"tvro1_1"},
    {"code":"1.1.2","label":"ACU","kind":"pass_fail","legacy":"tvro1_2"},
    {"code":"1.1.3","label":"NVR Status","kind":"green_red","legacy":"tvro1_3"},
    {"code":"1.1.4","label":"TV Splitter 2-8 Ways","kind":"checked","legacy":"tvro1_4"},
    {"code":"1.1.5","label":"Signal test by per receiver box","kind":"pass_fail","legacy":"tvro1_5"}
  ]}
]$sec$::jsonb)
ON CONFLICT (key) DO NOTHING;

-- 3) VoIP — ของเดิม `tbl_report_voip`
INSERT INTO service_report_templates (key, name, product, header_fields, sections) VALUES
('voip', 'VoIP Preventive Maintenance', 'VOIP', $hdr$[
  {"code":"ves_location","label":"Vessel location","kind":"text"}
]$hdr$::jsonb, $sec$[
  {"code":"1.1","title":"VoIP Equipment","items":[
    {"code":"1.1.1","label":"VoIP Physical (Bridge Deck)","kind":"pass_fail","legacy":"voip1_1"},
    {"code":"1.1.2","label":"VOIP Status (Bridge Deck)","kind":"green_red","legacy":"voip1_2"}
  ]}
]$sec$::jsonb)
ON CONFLICT (key) DO NOTHING;

-- 4) VSAT — ของเดิม `tbl_report_vsat` (39 คอลัมน์)
INSERT INTO service_report_templates (key, name, product, header_fields, sections) VALUES
('vsat', 'VSAT Preventive Maintenance', 'VSAT', $hdr$[
  {"code":"ves_location","label":"Vessel location","kind":"text"}
]$hdr$::jsonb, $sec$[
  {"code":"1.1","title":"VSAT Equipment","items":[
    {"code":"1.1.1","label":"Antenna (Monkey Island)","kind":"pass_fail","legacy":"vsat1_1"},
    {"code":"1.1.2","label":"Modem (iDirect X7)","kind":"pass_fail","legacy":"vsat1_2"},
    {"code":"1.1.3","label":"ACU","kind":"pass_fail","legacy":"vsat1_3"},
    {"code":"1.1.4","label":"Gateway & Switch Hub","kind":"pass_fail","legacy":"vsat1_4"},
    {"code":"1.1.5","label":"Rack Physical Check","kind":"checked","legacy":"vsat1_5"},
    {"code":"1.1.6","label":"Access Point","kind":"pass_fail","legacy":"vsat1_6"},
    {"code":"1.1.7","label":"UPS","kind":"pass_fail","legacy":"vsat1_7"},
    {"code":"1.1.8","label":"Blockage Verification","kind":"pass_fail","legacy":"vsat1_8"}
  ]}
]$sec$::jsonb)
ON CONFLICT (key) DO NOTHING;

-- 5) PMS (PC/Server) — ของเดิม `tbl_report_pms` (ให้คะแนน 1–5 ต่อข้อ)
INSERT INTO service_report_templates (key, name, product, header_fields, sections) VALUES
('pms', 'PMS (PC / Server) Checklist', 'PMS', $hdr$[
  {"code":"pc_location","label":"PC Location","kind":"text"},
  {"code":"pc_name","label":"PC Name","kind":"text"},
  {"code":"pc_ip","label":"PC IP","kind":"text"},
  {"code":"user","label":"User","kind":"text"},
  {"code":"workgroup","label":"Workgroup","kind":"text"}
]$hdr$::jsonb, $sec$[
  {"code":"1","title":"Housekeeping","items":[
    {"code":"pms1","label":"Re-Arrange Wire & Cable","kind":"score_1_5","legacy":"pms1"},
    {"code":"pms2_1","label":"Clean-Up — Case (RAM / Cable / SW)","kind":"score_1_5","legacy":"pms2_1"},
    {"code":"pms2_2","label":"Clean-Up — Monitor","kind":"score_1_5","legacy":"pms2_2"},
    {"code":"pms2_3","label":"Clean-Up — Mouse","kind":"score_1_5","legacy":"pms2_3"},
    {"code":"pms2_4","label":"Clean-Up — Keyboard","kind":"score_1_5","legacy":"pms2_4"},
    {"code":"pms2_5","label":"Clean-Up — Environment","kind":"score_1_5","legacy":"pms2_5"}
  ]},
  {"code":"2","title":"Software / Network","items":[
    {"code":"pms3_1","label":"Network — Switch","kind":"score_1_5","legacy":"pms3_1"},
    {"code":"pms3_2","label":"Network — Plug & Network Card","kind":"score_1_5","legacy":"pms3_2"},
    {"code":"pms3_3","label":"Network — File Sharing","kind":"score_1_5","legacy":"pms3_3"},
    {"code":"pms4","label":"Update Antivirus Definition (วันที่)","kind":"date","legacy":"pms4"},
    {"code":"pms5_1","label":"Undo Card — วันที่ส่งซ่อม","kind":"date","legacy":"pms5_1"},
    {"code":"pms5_2","label":"Undo Card — Password / Markup new point","kind":"text","legacy":"pms5_2"},
    {"code":"pms6","label":"Benchmark System Performance","kind":"score_1_5","legacy":"pms6"}
  ]}
]$sec$::jsonb)
ON CONFLICT (key) DO NOTHING;
"#;

const DOWN: &str = r#"
DROP TABLE IF EXISTS service_job_reports;
DROP TABLE IF EXISTS service_report_templates;
"#;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared(UP).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared(DOWN).await?;
        Ok(())
    }
}
