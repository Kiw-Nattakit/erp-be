//! Group → Company → Vessel (เพิ่มชั้น "บริษัท" ใต้ Group)
//!
//! เดิม: `service_groups → vessels` ทำให้ตั้งเรือได้แค่ใต้ Group และ 1 Group
//! มีได้ชุดเรือเดียว แต่ธุรกิจจริง: Group หนึ่งชื่อมีได้หลายบริษัท และแต่ละ
//! บริษัทมีเรือของตัวเอง (คนละชุด)
//!
//! รอบนี้:
//! 1) สร้างตาราง `service_companies` (FK → `service_groups`, code unique ต่อ group)
//! 2) เพิ่ม `vessels.company_id` (FK → `service_companies`)
//! 3) backfill: ทุก Group ที่มีอยู่ได้บริษัทเริ่มต้น 1 บริษัท (คัดลอกจากข้อมูล Group)
//!    แล้วย้ายเรือเดิมทั้งหมดไปอยู่บริษัทนั้น → ไม่มีข้อมูลหาย
//! 4) บังคับ NOT NULL หลัง backfill
//!
//! เก็บ `vessels.group_id` ไว้เป็น denormalized column (ใช้ query เดิม + tree)
//! และบังคับความสอดคล้อง company.group_id = vessel.group_id ที่ชั้น service

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240108_000001_create_service_companies"
    }
}

const UP: &str = r#"
-- ================================================================ companies
CREATE TABLE IF NOT EXISTS service_companies (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    group_id   uuid NOT NULL REFERENCES service_groups(id) ON DELETE CASCADE,
    code       varchar(50)  NOT NULL,
    name       varchar(200) NOT NULL,
    tax_id     varchar(30),
    address    varchar(300),
    tel        varchar(50),
    email      varchar(100),
    is_active  boolean NOT NULL DEFAULT TRUE,
    created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (group_id, code)
);

CREATE INDEX IF NOT EXISTS idx_service_companies_group
    ON service_companies (group_id);

COMMENT ON TABLE service_companies IS
    'บริษัทในเครือ/นิติบุคคลใต้ Group — เรือผูกกับบริษัท ไม่ใช่ Group โดยตรง';

-- ================================================= vessels.company_id (nullable ก่อน)
ALTER TABLE vessels
    ADD COLUMN IF NOT EXISTS company_id uuid REFERENCES service_companies(id) ON DELETE CASCADE;

-- ---------------------------------------------------------- backfill (idempotent)
-- ทุก Group ได้บริษัทเริ่มต้น 1 บริษัท (คัดลอก code/name/ที่อยู่ออกบิลมาจาก Group)
INSERT INTO service_companies (group_id, code, name, tax_id, address, tel, email)
SELECT g.id, g.code, g.name, g.tax_id, g.address, g.tel, g.email
FROM service_groups g
WHERE NOT EXISTS (
    SELECT 1 FROM service_companies c
    WHERE c.group_id = g.id AND c.code = g.code
);

-- ย้ายเรือเดิมไปบริษัทเริ่มต้นของ Group ตัวเอง
UPDATE vessels v
SET company_id = c.id
FROM service_companies c
WHERE v.company_id IS NULL
  AND c.group_id = v.group_id
  AND c.code = (SELECT code FROM service_groups WHERE id = v.group_id);

-- เรือที่ยังไม่มีเจ้าสังกัด (กรณีข้อมูลเพี้ยน) → บริษัทแรกของ Group
UPDATE vessels v
SET company_id = (
    SELECT c.id FROM service_companies c
    WHERE c.group_id = v.group_id
    ORDER BY c.created_at, c.code
    LIMIT 1
)
WHERE v.company_id IS NULL;

ALTER TABLE vessels ALTER COLUMN company_id SET NOT NULL;

CREATE INDEX IF NOT EXISTS idx_vessels_company
    ON vessels (company_id, code);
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
                ALTER TABLE vessels DROP COLUMN IF EXISTS company_id;
                DROP TABLE IF EXISTS service_companies;
                "#,
            )
            .await?;
        Ok(())
    }
}
