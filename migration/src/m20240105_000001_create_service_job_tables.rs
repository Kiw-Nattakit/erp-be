//! Service Job Order v2 — Group → Vessel → Project → Job (+ Plan + Suspension).
//!
//! Shape of the real business (see `docs/LEGACY_SUPPORT_PROCESS.md` §9–11):
//!
//! ```text
//! service_groups (customer / fleet owner)
//!   └── vessels (+ vessel_contacts, survey_required)
//!         ├── projects   Project Code — 1 code = 1 vessel (UNIQUE), agreement window
//!         │     └── service_jobs   plan_no (PL…) → job_no (YY+4) เมื่อเลื่อนเป็นใบจริง
//!         │           ├── service_job_products     CCTV / TVRO / VOIP / VSAT
//!         │           ├── service_job_equipment    อุปกรณ์/ซีเรียลในใบงาน
//!         │           ├── service_job_assignments  ช่าง/ทีม (ผูก employees)
//!         │           ├── service_job_documents    quote_no / po_no / con_no
//!         │           ├── service_job_attachments  ไฟล์/รูป (บังคับก่อนปิดงาน)
//!         │           ├── service_job_waivers      ผ่อนผันกติกา (survey gate)
//!         │           └── service_job_history      ทุก transition + ตีกลับ
//!         └── vessel_suspensions ── vessel_suspension_events   (ระงับที่ระดับเรือ)
//! ```
//!
//! สถานะที่เคาะแล้ว: `planned → created → verify → approve → wait → completed`
//! (`fixed`/`done` รวมเป็น `completed` เดียว) + `cancel`
//!
//! The legacy `job_orders` table is **left untouched**; the old module keeps
//! working until the new one replaces it.

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240105_000001_create_service_job_tables"
    }
}

const UP: &str = r#"
-- ============================================================ groups / vessels
CREATE TABLE IF NOT EXISTS service_groups (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    code        varchar(50)  NOT NULL UNIQUE,
    name        varchar(200) NOT NULL,
    kind        varchar(20)  NOT NULL DEFAULT 'customer',   -- customer | fleet
    tax_id      varchar(30),
    address     varchar(300),
    tel         varchar(50),
    email       varchar(100),
    is_active   boolean NOT NULL DEFAULT TRUE,
    created_at  timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS vessels (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    group_id        uuid NOT NULL REFERENCES service_groups(id) ON DELETE CASCADE,
    code            varchar(50)  NOT NULL,
    name            varchar(100) NOT NULL,
    ves_type        varchar(100),          -- Offshore Supply Ship / Passenger Ship …
    callsign        varchar(50),
    imo             varchar(50),
    mmsi            varchar(50),
    year_built      varchar(10),
    flag            varchar(50),
    gross_tonnage   varchar(20),
    home_port       varchar(100),
    -- กติกา: เรือลำนี้ต้อง Survey ก่อนติดตั้งหรือไม่ (override ได้ที่ project)
    survey_required boolean NOT NULL DEFAULT TRUE,
    is_active       boolean NOT NULL DEFAULT TRUE,
    created_at      timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (group_id, code)
);

CREATE TABLE IF NOT EXISTS vessel_contacts (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    vessel_id  uuid NOT NULL REFERENCES vessels(id) ON DELETE CASCADE,
    name       varchar(100) NOT NULL,
    tel        varchar(50),
    email      varchar(100),
    is_primary boolean NOT NULL DEFAULT FALSE,
    created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- ==================================================================== projects
-- Project Code 1 ต่อ 1 เรือ (code UNIQUE ทั้งระบบ, vessel_id NOT NULL)
CREATE TABLE IF NOT EXISTS projects (
    id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    vessel_id        uuid NOT NULL REFERENCES vessels(id) ON DELETE CASCADE,
    code             varchar(50) UNIQUE NOT NULL,
    agreement_start  date,
    agreement_end    date,
    survey_required  boolean,                            -- NULL = ใช้ค่าจากเรือ
    status           varchar(20) NOT NULL DEFAULT 'active',  -- active | expired | cancelled
    note             varchar(500),
    created_at       timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at       timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- ================================================================= service job
-- ใช้ตารางเดียวทั้ง "แผนงาน" (status = planned, มี plan_no) และ "ใบงานจริง"
-- (ได้ job_no ตอน submit) — แทนการมี tbl_plan_work ที่ copy 20 กว่าคอลัมน์ของ tbl_service
CREATE TABLE IF NOT EXISTS service_jobs (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    plan_no        varchar(20) UNIQUE,                 -- PL + running (แผนงาน)
    job_no         varchar(20) UNIQUE,                 -- YY + running 4 หลัก (240079)
    project_id     uuid NOT NULL REFERENCES projects(id) ON DELETE RESTRICT,
    vessel_id      uuid NOT NULL REFERENCES vessels(id) ON DELETE RESTRICT,
    group_id       uuid NOT NULL REFERENCES service_groups(id) ON DELETE RESTRICT,
    work_type      varchar(30) NOT NULL,               -- survey|installation|uninstall|preventive_maintenance|corrective_maintenance
    status         varchar(30) NOT NULL DEFAULT 'planned',
    priority       smallint    NOT NULL DEFAULT 1,     -- 0 low .. 3 critical
    description    text,
    remark         text,
    due_date       date,                               -- เริ่ม (ใช้เป็นวันแสดงบน calendar)
    end_date       date,                               -- สิ้นสุด
    eta            timestamp,                          -- เรือเข้าท่า
    etd            timestamp,                          -- เรือออกท่า
    submitted_by   varchar(100),
    submitted_at   timestamp,
    verified_by    varchar(100),
    verified_at    timestamp,
    approved_by    varchar(100),
    approved_at    timestamp,
    completed_by   varchar(100),
    completed_at   timestamp,
    return_count   integer NOT NULL DEFAULT 0,         -- จำนวนครั้งที่ถูกตีกลับ
    created_by     varchar(100) NOT NULL,
    created_at     timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at     timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT chk_service_jobs_status CHECK (status IN
        ('planned','created','verify','approve','wait','completed','cancel')),
    CONSTRAINT chk_service_jobs_work_type CHECK (work_type IN
        ('survey','installation','uninstall','preventive_maintenance','corrective_maintenance')),
    CONSTRAINT chk_service_jobs_dates CHECK (end_date IS NULL OR due_date IS NULL OR end_date >= due_date),
    CONSTRAINT chk_service_jobs_plan_has_no_job_no CHECK (job_no IS NOT NULL OR status = 'planned')
);

CREATE INDEX IF NOT EXISTS idx_service_jobs_status  ON service_jobs (status);
CREATE INDEX IF NOT EXISTS idx_service_jobs_vessel  ON service_jobs (vessel_id, status);
CREATE INDEX IF NOT EXISTS idx_service_jobs_project ON service_jobs (project_id);
CREATE INDEX IF NOT EXISTS idx_service_jobs_dates   ON service_jobs (due_date, end_date);
CREATE INDEX IF NOT EXISTS idx_service_jobs_plan    ON service_jobs (plan_no);

CREATE TABLE IF NOT EXISTS service_job_products (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id       uuid NOT NULL REFERENCES service_jobs(id) ON DELETE CASCADE,
    product_code varchar(100) NOT NULL,                -- CCTV / TVRO / VOIP / VSAT …
    UNIQUE (job_id, product_code)
);

CREATE TABLE IF NOT EXISTS service_job_equipment (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id        uuid NOT NULL REFERENCES service_jobs(id) ON DELETE CASCADE,
    sku_id        uuid REFERENCES skus(id) ON DELETE SET NULL,   -- ผูกกับสต็อกได้ถ้ามี
    code          varchar(100),
    name          varchar(200) NOT NULL,
    serial_number varchar(100),
    quantity      numeric(18,4) NOT NULL DEFAULT 1,
    action        varchar(20) NOT NULL DEFAULT 'install',         -- install|remove|replace|check
    note          varchar(500),
    created_at    timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS service_job_assignments (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id      uuid NOT NULL REFERENCES service_jobs(id) ON DELETE CASCADE,
    employee_id uuid REFERENCES employees(id) ON DELETE SET NULL,
    member_name varchar(100),                          -- เผื่อช่างที่ยังไม่มีในระบบ
    role        varchar(30) NOT NULL DEFAULT 'technician', -- lead|technician|inspector
    detail      varchar(1000),
    created_at  timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS service_job_documents (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id     uuid NOT NULL REFERENCES service_jobs(id) ON DELETE CASCADE,
    kind       varchar(20) NOT NULL,                   -- quotation | po | contract
    number     varchar(100) NOT NULL,
    created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- ไฟล์/รูปแนบ — บังคับอย่างน้อย 1 ไฟล์ก่อนเปลี่ยน wait -> completed
CREATE TABLE IF NOT EXISTS service_job_attachments (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id      uuid NOT NULL REFERENCES service_jobs(id) ON DELETE CASCADE,
    kind        varchar(20) NOT NULL DEFAULT 'photo',  -- photo|report|signature|other
    file_name   varchar(255) NOT NULL,                 -- ชื่อเดิมที่ผู้ใช้อัปโหลด
    file_path   varchar(500) NOT NULL,                 -- path ภายใน storage
    mime_type   varchar(100),
    size_bytes  bigint,
    uploaded_by varchar(100) NOT NULL,
    created_at  timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_service_job_attachments_job ON service_job_attachments (job_id);

CREATE TABLE IF NOT EXISTS service_job_waivers (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id      uuid NOT NULL REFERENCES service_jobs(id) ON DELETE CASCADE,
    rule        varchar(50) NOT NULL,                  -- installation_requires_survey
    reason      varchar(500) NOT NULL,
    approved_by varchar(100) NOT NULL,
    approved_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS service_job_history (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id      uuid NOT NULL REFERENCES service_jobs(id) ON DELETE CASCADE,
    from_status varchar(30),
    to_status   varchar(30),
    action      varchar(30) NOT NULL,                  -- submit|verify|approve|start|complete|cancel|return|reschedule|waive
    by_user     varchar(100) NOT NULL,
    reason      varchar(500),
    created_at  timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_service_job_history_job ON service_job_history (job_id, created_at DESC);

-- ================================================================== suspensions
-- การระงับบริการของ "เรือ" (ไม่ใช่ของใบงาน) — to_date NULL = ระงับแบบเปิดค้าง
CREATE TABLE IF NOT EXISTS vessel_suspensions (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    vessel_id  uuid NOT NULL REFERENCES vessels(id) ON DELETE CASCADE,
    from_date  date NOT NULL,
    to_date    date,                                   -- NULL = ยังไม่กำหนดวันสิ้นสุด
    reason     varchar(500) NOT NULL,
    status     varchar(20) NOT NULL DEFAULT 'scheduled', -- scheduled|active|ended|cancelled
    created_by varchar(100) NOT NULL,
    created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    ended_by   varchar(100),
    ended_at   timestamp,
    CONSTRAINT chk_vessel_suspensions_status CHECK (status IN
        ('scheduled','active','ended','cancelled')),
    CONSTRAINT chk_vessel_suspensions_dates CHECK (to_date IS NULL OR to_date >= from_date)
);

CREATE INDEX IF NOT EXISTS idx_vessel_suspensions_vessel ON vessel_suspensions (vessel_id, status);
CREATE INDEX IF NOT EXISTS idx_vessel_suspensions_dates  ON vessel_suspensions (from_date, to_date);

-- audit ของการเปลี่ยนสถานะระงับ (scheduler เขียนที่นี่)
CREATE TABLE IF NOT EXISTS vessel_suspension_events (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    suspension_id uuid NOT NULL REFERENCES vessel_suspensions(id) ON DELETE CASCADE,
    event         varchar(30) NOT NULL,                -- started|ended|cancelled
    by_user       varchar(100) NOT NULL DEFAULT 'scheduler',
    created_at    timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);
"#;

const DOWN: &str = r#"
DROP TABLE IF EXISTS vessel_suspension_events;
DROP TABLE IF EXISTS vessel_suspensions;
DROP TABLE IF EXISTS service_job_history;
DROP TABLE IF EXISTS service_job_waivers;
DROP TABLE IF EXISTS service_job_attachments;
DROP TABLE IF EXISTS service_job_documents;
DROP TABLE IF EXISTS service_job_assignments;
DROP TABLE IF EXISTS service_job_equipment;
DROP TABLE IF EXISTS service_job_products;
DROP TABLE IF EXISTS service_jobs;
DROP TABLE IF EXISTS projects;
DROP TABLE IF EXISTS vessel_contacts;
DROP TABLE IF EXISTS vessels;
DROP TABLE IF EXISTS service_groups;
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
