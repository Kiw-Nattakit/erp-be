//! SKU tracking mode · หน่วยนับแบบกล่อง (UOM) · lot/วันหมดอายุ · warranty · เครื่องมือช่าง
//!
//! ที่มา: ของที่ขาย/ติดตั้งเกือบทั้งหมดมี Serial Number ของตัวเอง (≈100+ SKU)
//! ยกเว้นของใช้สิ้นเปลือง (RJ45, cable tie, น็อต, สายเป็นเมตร) ที่ตามจำนวน
//! และ "กล่อง" เป็นแค่หน่วยนับที่ใช้ตอนเบิก ไม่ใช่ identity ของของ
//!
//! สิ่งที่เพิ่ม (ทั้งหมด additive — ค่า default ทำให้ของเดิมทำงานเหมือนเดิม)
//!
//! 1) `skus.tracking_mode`  quantity | serial | lot   — ระดับการตามรอย
//!    `skus.usage_class`    sellable | tool | consumable
//!    `skus.warranty_months` ค่าเริ่มต้นประกัน (เดือน) ของ SKU นั้น
//! 2) `sku_uoms`             หน่วยนับซ้อน (PCS / BOX 100 / ROLL 50 …)
//! 3) `sku_lots`             lot + วันหมดอายุ (สำหรับ tracking_mode = lot หรือของที่มี expiry)
//! 4) `sku_serials` +lot_id / supplier_id / warranty_start / warranty_end / holder_user_id
//!    - `holder_user_id` = เครื่องมือช่างที่เบิกไปกับช่าง (status=issued, vessel_id NULL)
//! 5) `sku_serial_events`    ประวัติต่อชิ้น (จาก→ไป, คลัง/เรือ/ใบงาน, เอกสารอ้างอิง)
//!    เพราะ `sku_serials.job_id` เก็บได้แค่ "งานล่าสุด" — ของชิ้นหนึ่งย้ายข้ามงานได้ตลอดอายุ
//!
//! ยังไม่บังคับพฤติกรรมในรอบนี้ (ดู docs/SERIAL_TRACKING_DESIGN.md §5):
//!   - ยังไม่บล็อกการเบิกของ SKU ที่ tracking_mode = 'serial' โดยไม่ระบุ SN
//!   - ยังไม่แปลงจำนวนที่เบิกเป็นหน่วยกล่อง
//!   - `job_id` ยังเป็น field เดี่ยว (denormalized "ล่าสุด") — ของจริงอ่านจาก events

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240112_000001_sku_tracking_warranty"
    }
}

const UP: &str = r#"
-- ============================================================ skus: mode
ALTER TABLE skus
    ADD COLUMN IF NOT EXISTS tracking_mode   varchar(10) NOT NULL DEFAULT 'quantity',
    ADD COLUMN IF NOT EXISTS usage_class     varchar(12) NOT NULL DEFAULT 'sellable',
    ADD COLUMN IF NOT EXISTS warranty_months integer;

ALTER TABLE skus DROP CONSTRAINT IF EXISTS chk_skus_tracking_mode;
ALTER TABLE skus
    ADD CONSTRAINT chk_skus_tracking_mode
    CHECK (tracking_mode IN ('quantity', 'serial', 'lot'));

ALTER TABLE skus DROP CONSTRAINT IF EXISTS chk_skus_usage_class;
ALTER TABLE skus
    ADD CONSTRAINT chk_skus_usage_class
    CHECK (usage_class IN ('sellable', 'tool', 'consumable'));

ALTER TABLE skus DROP CONSTRAINT IF EXISTS chk_skus_warranty_months;
ALTER TABLE skus
    ADD CONSTRAINT chk_skus_warranty_months
    CHECK (warranty_months IS NULL OR warranty_months >= 0);

COMMENT ON COLUMN skus.tracking_mode IS
    'quantity = ตามจำนวนอย่างเดียว | serial = 1 หน่วยจริง 1 SN | lot = ตามล็อต/วันหมดอายุ';
COMMENT ON COLUMN skus.usage_class IS
    'sellable = ขาย/ติดตั้งให้ลูกค้า | tool = เครื่องมือช่าง (ไม่ทิ้งไว้ที่หน้างาน) | consumable = ของใช้สิ้นเปลือง';
COMMENT ON COLUMN skus.warranty_months IS
    'ประกันเริ่มต้น (เดือน) — ใช้คำนวณ warranty_end ตอนรับเข้า/ขายออก';

-- backfill: SKU ที่มี SN อยู่แล้ว = ต้องตามด้วย SN
UPDATE skus s
SET tracking_mode = 'serial'
WHERE s.tracking_mode <> 'serial'
  AND EXISTS (SELECT 1 FROM sku_serials x WHERE x.sku_id = s.id);

-- ของใช้สิ้นเปลืองที่รู้จัก (ไม่บังคับ — ตั้งไว้ให้เห็นตัวอย่าง)
UPDATE skus
SET usage_class = 'consumable'
WHERE tracking_mode = 'quantity'
  AND usage_class = 'sellable'
  AND (lower(category) IN ('consumable', 'consumable material', 'fastener')
       OR lower(name) LIKE '%cable tie%'
       OR lower(name) LIKE '%rj45%');

-- ============================================================ sku_uoms
CREATE TABLE IF NOT EXISTS sku_uoms (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    sku_id         uuid NOT NULL REFERENCES skus(id) ON DELETE CASCADE,
    code           varchar(20)  NOT NULL,          -- PCS / BOX / ROLL / SET
    name           varchar(80)  NOT NULL,          -- "กล่อง (100 ชิ้น)"
    factor         numeric(18,4) NOT NULL,         -- 1 หน่วยนี้ = กี่หน่วยฐาน
    is_base        boolean NOT NULL DEFAULT FALSE, -- หน่วยฐานของ SKU (มีได้ตัวเดียว)
    is_default_issue   boolean NOT NULL DEFAULT FALSE,
    is_default_purchase boolean NOT NULL DEFAULT FALSE,
    created_at     timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at     timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT uq_sku_uoms_code UNIQUE (sku_id, code),
    CONSTRAINT chk_sku_uoms_factor CHECK (factor > 0)
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_sku_uoms_base
    ON sku_uoms (sku_id) WHERE is_base;
CREATE UNIQUE INDEX IF NOT EXISTS uq_sku_uoms_default_issue
    ON sku_uoms (sku_id) WHERE is_default_issue;
CREATE UNIQUE INDEX IF NOT EXISTS uq_sku_uoms_default_purchase
    ON sku_uoms (sku_id) WHERE is_default_purchase;

COMMENT ON TABLE sku_uoms IS
    'หน่วยนับซ้อนของ SKU: เบิก/ซื้อเป็น BOX แต่ตัดสต็อกเป็นหน่วยฐาน (factor)';

-- หน่วยฐานเริ่มต้นให้ทุก SKU (จาก skus.unit เดิม) — idempotent
INSERT INTO sku_uoms (sku_id, code, name, factor, is_base, is_default_issue, is_default_purchase)
SELECT s.id, COALESCE(NULLIF(upper(trim(s.unit)), ''), 'PCS'), s.unit, 1, TRUE, TRUE, TRUE
FROM skus s
WHERE NOT EXISTS (SELECT 1 FROM sku_uoms m WHERE m.sku_id = s.id AND m.is_base);

-- ============================================================ sku_lots
CREATE TABLE IF NOT EXISTS sku_lots (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    sku_id      uuid NOT NULL REFERENCES skus(id) ON DELETE RESTRICT,
    lot_no      varchar(80) NOT NULL,
    expires_at  date,
    supplier_id uuid REFERENCES suppliers(id) ON DELETE SET NULL,
    note        varchar(500),
    created_at  timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT uq_sku_lots_no UNIQUE (sku_id, lot_no)
);

CREATE INDEX IF NOT EXISTS idx_sku_lots_expiry
    ON sku_lots (expires_at) WHERE expires_at IS NOT NULL;

COMMENT ON TABLE sku_lots IS
    'ล็อต/วันหมดอายุ — ใช้กับ SKU tracking_mode = lot และของที่มีอายุ (กาว/แบต/สารเคมี)';

-- ==================================================== sku_serials: warranty
ALTER TABLE sku_serials
    ADD COLUMN IF NOT EXISTS lot_id          uuid REFERENCES sku_lots(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS supplier_id     uuid REFERENCES suppliers(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS warranty_start  date,
    ADD COLUMN IF NOT EXISTS warranty_end    date,
    ADD COLUMN IF NOT EXISTS holder_user_id  uuid REFERENCES users(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_sku_serials_warranty
    ON sku_serials (warranty_end)
    WHERE warranty_end IS NOT NULL AND status IN ('in_stock', 'installed');

CREATE INDEX IF NOT EXISTS idx_sku_serials_holder
    ON sku_serials (holder_user_id)
    WHERE holder_user_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_sku_serials_lot
    ON sku_serials (lot_id)
    WHERE lot_id IS NOT NULL;

ALTER TABLE sku_serials DROP CONSTRAINT IF EXISTS chk_sku_serials_warranty;
ALTER TABLE sku_serials
    ADD CONSTRAINT chk_sku_serials_warranty
    CHECK (warranty_end IS NULL
           OR warranty_start IS NULL
           OR warranty_end >= warranty_start);

COMMENT ON COLUMN sku_serials.holder_user_id IS
    'เครื่องมือช่างที่เบิกไปกับช่าง: status=issued + vessel_id IS NULL + holder_user_id NOT NULL';

-- ==================================================== sku_serial_events
CREATE TABLE IF NOT EXISTS sku_serial_events (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    serial_id    uuid NOT NULL REFERENCES sku_serials(id) ON DELETE RESTRICT,
    from_status  varchar(20),
    to_status    varchar(20) NOT NULL,
    warehouse_id uuid REFERENCES warehouses(id) ON DELETE SET NULL,
    vessel_id    uuid REFERENCES vessels(id) ON DELETE SET NULL,
    job_id       uuid REFERENCES service_jobs(id) ON DELETE SET NULL,
    holder_user_id uuid REFERENCES users(id) ON DELETE SET NULL,
    doc_type     varchar(30),           -- GR | JOB_ISSUE | JOB_RETURN | TRANSFER | WRITE_OFF | TOOL_OUT | TOOL_IN
    doc_id       uuid,
    doc_number   varchar(80),
    actor        varchar(100),
    note         varchar(500),
    occurred_at  timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_sku_serial_events_serial
    ON sku_serial_events (serial_id, occurred_at DESC);
CREATE INDEX IF NOT EXISTS idx_sku_serial_events_job
    ON sku_serial_events (job_id) WHERE job_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_sku_serial_events_vessel
    ON sku_serial_events (vessel_id) WHERE vessel_id IS NOT NULL;

COMMENT ON TABLE sku_serial_events IS
    'ประวัติต่อ SN (append-only) — ใคร/เมื่อไร/จากสถานะไหนไปไหน/เอกสารอะไรอ้างอิง';
"#;

const DOWN: &str = r#"
DROP TABLE IF EXISTS sku_serial_events;
ALTER TABLE sku_serials
    DROP CONSTRAINT IF EXISTS chk_sku_serials_warranty,
    DROP COLUMN IF EXISTS lot_id,
    DROP COLUMN IF EXISTS supplier_id,
    DROP COLUMN IF EXISTS warranty_start,
    DROP COLUMN IF EXISTS warranty_end,
    DROP COLUMN IF EXISTS holder_user_id;
DROP TABLE IF EXISTS sku_lots;
DROP TABLE IF EXISTS sku_uoms;
ALTER TABLE skus
    DROP CONSTRAINT IF EXISTS chk_skus_tracking_mode,
    DROP CONSTRAINT IF EXISTS chk_skus_usage_class,
    DROP CONSTRAINT IF EXISTS chk_skus_warranty_months,
    DROP COLUMN IF EXISTS tracking_mode,
    DROP COLUMN IF EXISTS usage_class,
    DROP COLUMN IF EXISTS warranty_months;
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
