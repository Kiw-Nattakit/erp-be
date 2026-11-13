//! Service master data — ท่าเรือ/จังหวัด, ผลิตภัณฑ์, ทะเบียน SN (sync กับ SKU/คลัง)
//!
//! ข้อมูลที่กรอกซ้ำทุกใบงาน (ของเดิมอยู่ใน `tbl_port` / `tbl_product` แบบ hard-code
//! และพิมพ์เองในฟอร์ม) ย้ายมาเป็น master data ที่แก้ไขได้จากหน้า Config:
//!
//! 1) `service_provinces` — จังหวัด (ใช้เลือกในท่าเรือ)
//! 2) `service_ports`     — ท่าเรือ + จังหวัด (seed จาก `tbl_port` 48 แถว)
//! 3) `service_products`  — ผลิตภัณฑ์/ระบบ (seed จาก `tbl_product` 31 แถว + ชุดที่ใช้จริง)
//! 4) `sku_serials`       — ทะเบียน Serial Number ผูก SKU/คลัง/เรือ/ใบงาน
//!    + `vessel_equipment.sku_id` เพื่อให้อุปกรณ์บนเรืออ้างถึงสินค้าในคลังเดียวกัน
//!
//! กติกา serial: 1 (sku, serial) มีได้แถวเดียว — สถานะ
//! `in_stock → issued → installed → returned` (หรือ `damaged`)

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240109_000001_service_master_data"
    }
}

const UP: &str = r#"
-- ================================================================= provinces
CREATE TABLE IF NOT EXISTS service_provinces (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    code       varchar(10)  NOT NULL UNIQUE,
    name       varchar(100) NOT NULL UNIQUE,
    region     varchar(50),
    is_active  boolean NOT NULL DEFAULT TRUE,
    created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

INSERT INTO service_provinces (code, name, region) VALUES
('TH-10','Bangkok','Central'),
('TH-37','Amnat Charoen','Northeast'),
('TH-15','Ang Thong','Central'),
('TH-38','Bueng Kan','Northeast'),
('TH-31','Buriram','Northeast'),
('TH-24','Chachoengsao','East'),
('TH-18','Chai Nat','Central'),
('TH-36','Chaiyaphum','Northeast'),
('TH-22','Chanthaburi','East'),
('TH-50','Chiang Mai','North'),
('TH-57','Chiang Rai','North'),
('TH-20','Chonburi','East'),
('TH-86','Chumphon','South'),
('TH-46','Kalasin','Northeast'),
('TH-62','Kamphaeng Phet','North'),
('TH-71','Kanchanaburi','Central'),
('TH-40','Khon Kaen','Northeast'),
('TH-81','Krabi','South'),
('TH-52','Lampang','North'),
('TH-51','Lamphun','North'),
('TH-42','Loei','Northeast'),
('TH-16','Lopburi','Central'),
('TH-58','Mae Hong Son','North'),
('TH-44','Maha Sarakham','Northeast'),
('TH-49','Mukdahan','Northeast'),
('TH-26','Nakhon Nayok','Central'),
('TH-73','Nakhon Pathom','Central'),
('TH-48','Nakhon Phanom','Northeast'),
('TH-30','Nakhon Ratchasima','Northeast'),
('TH-60','Nakhon Sawan','North'),
('TH-80','Nakhon Si Thammarat','South'),
('TH-55','Nan','North'),
('TH-96','Narathiwat','South'),
('TH-39','Nong Bua Lamphu','Northeast'),
('TH-43','Nong Khai','Northeast'),
('TH-12','Nonthaburi','Central'),
('TH-13','Pathum Thani','Central'),
('TH-94','Pattani','South'),
('TH-82','Phang Nga','South'),
('TH-93','Phatthalung','South'),
('TH-56','Phayao','North'),
('TH-67','Phetchabun','North'),
('TH-76','Phetchaburi','Central'),
('TH-66','Phichit','North'),
('TH-65','Phitsanulok','North'),
('TH-14','Phra Nakhon Si Ayutthaya','Central'),
('TH-54','Phrae','North'),
('TH-83','Phuket','South'),
('TH-25','Prachinburi','East'),
('TH-77','Prachuap Khiri Khan','Central'),
('TH-85','Ranong','South'),
('TH-70','Ratchaburi','Central'),
('TH-21','Rayong','East'),
('TH-45','Roi Et','Northeast'),
('TH-27','Sa Kaeo','East'),
('TH-47','Sakon Nakhon','Northeast'),
('TH-11','Samut Prakan','Central'),
('TH-74','Samut Sakhon','Central'),
('TH-75','Samut Songkhram','Central'),
('TH-19','Saraburi','Central'),
('TH-91','Satun','South'),
('TH-17','Sing Buri','Central'),
('TH-33','Sisaket','Northeast'),
('TH-90','Songkhla','South'),
('TH-64','Sukhothai','North'),
('TH-72','Suphan Buri','Central'),
('TH-84','Surat Thani','South'),
('TH-32','Surin','Northeast'),
('TH-63','Tak','North'),
('TH-92','Trang','South'),
('TH-23','Trat','East'),
('TH-34','Ubon Ratchathani','Northeast'),
('TH-41','Udon Thani','Northeast'),
('TH-61','Uthai Thani','North'),
('TH-53','Uttaradit','North'),
('TH-95','Yala','South'),
('TH-35','Yasothon','Northeast')
ON CONFLICT (code) DO NOTHING;

-- ===================================================================== ports
CREATE TABLE IF NOT EXISTS service_ports (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    code       varchar(30)  NOT NULL UNIQUE,
    name       varchar(100) NOT NULL,
    province   varchar(100),
    country    varchar(100) NOT NULL DEFAULT 'Thailand',
    note       varchar(500),
    is_active  boolean NOT NULL DEFAULT TRUE,
    created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_service_ports_province ON service_ports (province);

-- seed จาก tbl_port ของระบบเดิม (ชื่อจังหวัดคงเป็นภาษาอังกฤษตามข้อมูลจริง)
INSERT INTO service_ports (code, name, province, country)
SELECT 'P' || lpad((row_number() OVER (ORDER BY ord))::text, 3, '0'),
       name,
       province,
       CASE WHEN province IN ('Korea', 'Singapore') THEN province ELSE 'Thailand' END
FROM (VALUES
    (1,  'Ashima', 'Samut Prakan'),
    (2,  'Southern Jetty', 'Songkhla'),
    (3,  'PSB Jetty', 'Songkhla'),
    (4,  'Marsun', 'Samut Prakan'),
    (5,  'Prateep', 'Songkhla'),
    (6,  'Chuksamet Port', 'Chonburi'),
    (7,  'Ao Udom Port', 'Chonburi'),
    (8,  'N/A', 'N/A'),
    (9,  'Sirichol', 'Songkhla'),
    (10, 'SC Office', 'Songkhla'),
    (11, 'Republic of Korea', 'Korea'),
    (12, 'ESST Shipyard', 'Chonburi'),
    (13, 'Thung Prong', 'Chonburi'),
    (14, 'Unithai', 'Chonburi'),
    (16, 'Uniwise Office', 'Songkhla'),
    (17, 'Uniwise Office', 'Chonburi'),
    (18, 'Truth Office', 'Songkhla'),
    (19, 'Truth Office', 'Bangkok'),
    (20, 'Ranong', 'Ranong'),
    (21, 'Seamanship Office', 'Bangkok'),
    (22, 'Harin', 'Samut Sakhon'),
    (23, 'Unithai', 'Songkhla'),
    (24, 'Big Sea Office', 'Bangkok'),
    (25, 'Trang Port', 'Trang'),
    (26, 'Thai Ban', 'Samut Prakan'),
    (27, 'Kerry Siam Seaport', 'Chonburi'),
    (28, 'EEST Energy Shipyard', 'Songkhla'),
    (29, 'EEST Energy Shipyard', 'Chonburi'),
    (30, 'Synthai Office', 'Bangkok'),
    (31, 'Rig', 'Songkhla'),
    (32, 'PSB Jetty', 'Ranong'),
    (33, 'MPP', 'Songkhla'),
    (34, 'SC Office', 'Bangkok'),
    (35, 'SC Office', 'Chonburi'),
    (36, 'Chevron Office', 'Bangkok'),
    (37, 'Khonkaen Temple', 'Khon Kaen'),
    (38, 'Strategic Marine', 'Singapore'),
    (39, 'Sawat Jetty', 'Songkhla'),
    (40, 'WANGCHAO SHIPYARD', 'Bangkok'),
    (41, 'Chocharoen Office', 'Samut Prakan'),
    (42, 'Bang Saphan', 'Prachuap Khiri Khan'),
    (43, 'Navy Base', 'Chonburi'),
    (44, 'WGO (SC Corporation)', 'Chachoengsao'),
    (45, 'SC Yard', 'Chonburi'),
    (46, 'Shipexpert Office', 'Bangkok'),
    (47, 'Saphan Lek', 'Songkhla'),
    (48, 'Amarit Yard', 'Songkhla')
) AS v(ord, name, province)
ON CONFLICT (code) DO NOTHING;

-- ================================================================== products
CREATE TABLE IF NOT EXISTS service_products (
    code       varchar(100) PRIMARY KEY,
    name       varchar(150) NOT NULL,
    category   varchar(50),
    is_active  boolean NOT NULL DEFAULT TRUE,
    created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- seed จาก tbl_product (31 รายการ) + ชุดที่หน้าใบงานเดิมใช้
INSERT INTO service_products (code, name, category) VALUES
('KU Band Thaicom', 'KU Band Thaicom', 'Satellite'),
('KU Band IO3', 'KU Band IO3', 'Satellite'),
('KA Band Thaicom', 'KA Band Thaicom', 'Satellite'),
('KA Band IO3', 'KA Band IO3', 'Satellite'),
('Fleet One', 'Fleet One', 'Satellite'),
('FBB(L Band)', 'FBB (L Band)', 'Satellite'),
('V Mail', 'V Mail', 'Satellite'),
('CCTV', 'CCTV', 'Security'),
('TVRO', 'TVRO', 'Satellite'),
('VOIP', 'VOIP', 'Voice'),
('Thuraya', 'Thuraya', 'Satellite'),
('Data VSAT', 'Data VSAT', 'Satellite'),
('Ship Tracking', 'Ship Tracking', 'Tracking'),
('AirTime Global Star', 'AirTime Global Star', 'Satellite'),
('Ship Stability', 'Ship Stability', 'Software'),
('ERP-Ship Expert', 'ERP - Ship Expert', 'Software'),
('Enterprise (S.E.E.)', 'Enterprise (S.E.E.)', 'Software'),
('F-R-I-D-A-Y', 'F-R-I-D-A-Y', 'Software'),
('Installation', 'Installation', 'Service'),
('Dismantle', 'Dismantle', 'Service'),
('Speed Monitoring', 'Speed Monitoring', 'Tracking'),
('Star Link PSU Project', 'Star Link PSU Project', 'Satellite'),
('ISAT Phone', 'ISAT Phone', 'Voice'),
('4G Antenna', '4G Antenna', 'Network'),
('X-pert LOC', 'X-pert LOC', 'Software'),
('Stellar Express', 'Stellar Express', 'Satellite'),
('LeSat Phone', 'LeSat Phone', 'Voice'),
('OneWeb', 'OneWeb', 'Satellite'),
('KU Band Asiasat', 'KU Band Asiasat', 'Satellite'),
('KU Band Station Satcom', 'KU Band Station Satcom', 'Satellite'),
('Order To Sell', 'Order To Sell', 'Service'),
('VSAT', 'VSAT', 'Satellite'),
('PMS', 'PMS (Preventive Maintenance)', 'Service'),
('PC', 'PC / Computer', 'IT'),
('OTHER', 'อื่น ๆ', 'Other')
ON CONFLICT (code) DO NOTHING;

-- =========================================================== serial registry
CREATE TABLE IF NOT EXISTS sku_serials (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    sku_id        uuid NOT NULL REFERENCES skus(id) ON DELETE RESTRICT,
    serial_number varchar(100) NOT NULL,
    warehouse_id  uuid REFERENCES warehouses(id) ON DELETE SET NULL,
    vessel_id     uuid REFERENCES vessels(id) ON DELETE SET NULL,
    job_id        uuid REFERENCES service_jobs(id) ON DELETE SET NULL,
    status        varchar(20) NOT NULL DEFAULT 'in_stock',
    installed_at  date,
    returned_at   date,
    note          varchar(500),
    created_at    timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at    timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT chk_sku_serials_status CHECK
        (status IN ('in_stock', 'issued', 'installed', 'returned', 'damaged')),
    UNIQUE (sku_id, serial_number)
);

CREATE INDEX IF NOT EXISTS idx_sku_serials_sku ON sku_serials (sku_id, status);
CREATE INDEX IF NOT EXISTS idx_sku_serials_vessel ON sku_serials (vessel_id, status);
CREATE INDEX IF NOT EXISTS idx_sku_serials_job ON sku_serials (job_id);

COMMENT ON TABLE sku_serials IS
    'ทะเบียน SN ต่อ SKU — in_stock → issued (เบิกไปใบงาน) → installed (ติดตั้งบนเรือ) → returned/damaged';

-- อุปกรณ์บนเรืออ้างสินค้าในคลังเดียวกันได้
ALTER TABLE vessel_equipment
    ADD COLUMN IF NOT EXISTS sku_id uuid REFERENCES skus(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_vessel_equipment_sku ON vessel_equipment (sku_id);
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
                ALTER TABLE vessel_equipment DROP COLUMN IF EXISTS sku_id;
                DROP TABLE IF EXISTS sku_serials;
                DROP TABLE IF EXISTS service_products;
                DROP TABLE IF EXISTS service_ports;
                DROP TABLE IF EXISTS service_provinces;
                "#,
            )
            .await?;
        Ok(())
    }
}
