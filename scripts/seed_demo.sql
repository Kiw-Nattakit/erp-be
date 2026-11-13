-- ============================================================================
-- Demo seed data for the ERP Central API
--
-- Run AFTER migrations have been applied:
--   psql "$DATABASE_URL" -f rust-backend/scripts/seed_demo.sql
--
-- Safe to re-run: everything uses fixed UUIDs + ON CONFLICT DO NOTHING.
-- ============================================================================

BEGIN;

-- --- warehouses -------------------------------------------------------------
INSERT INTO warehouses (id, code, name, address, is_active) VALUES
  ('11111111-1111-4111-8111-111111111111', 'WH-BKK', 'คลังสินค้าหลัก กรุงเทพ', '99/1 ถ.บางนา-ตราด กรุงเทพฯ', true),
  ('11111111-1111-4111-8111-111111111112', 'WH-CMI', 'คลังสินค้าเชียงใหม่', '55 ถ.นิมมานเหมินท์ เชียงใหม่', true)
ON CONFLICT (code) DO NOTHING;

-- --- skus -------------------------------------------------------------------
INSERT INTO skus (id, sku_code, name, description, unit, category, reorder_point, safety_stock, is_active, standard_cost) VALUES
  ('22222222-2222-4222-8222-222222222201', 'SKU-CAP-100', 'Capacitor 100uF', 'ตัวเก็บประจุ 100 ไมโครฟารัด', 'PCS', 'Electronic', 200, 50, true, 6.50),
  ('22222222-2222-4222-8222-222222222202', 'SKU-RES-10K', 'Resistor 10K Ohm', 'ตัวต้านทาน 10 กิโลโอห์ม', 'PCS', 'Electronic', 500, 100, true, 1.25),
  ('22222222-2222-4222-8222-222222222203', 'SKU-CEM-50', 'ปูนซีเมนต์ 50 กก.', 'ปูนซีเมนต์ปอร์ตแลนด์ 50 กิโลกรัม', 'BAG', 'Construction', 40, 10, true, 145.00),
  ('22222222-2222-4222-8222-222222222204', 'SKU-OIL-20L', 'น้ำมันหล่อลื่น 20L', 'น้ำมันเครื่องอุตสาหกรรม 20 ลิตร', 'LITER', 'Maintenance', 15, 5, true, 1180.00),
  ('22222222-2222-4222-8222-222222222205', 'SKU-GLV-L', 'ถุงมือยาง Size L', 'ถุงมือยางสำหรับงานคลัง', 'BOX', 'Safety', 30, 10, true, 89.00)
ON CONFLICT (sku_code) DO NOTHING;

-- --- suppliers --------------------------------------------------------------
INSERT INTO suppliers (id, supplier_code, name, contact_person, email, phone, address, tax_id, payment_terms, is_active) VALUES
  ('33333333-3333-4333-8333-333333333301', 'SUP-001', 'บริษัท อิเล็กทรอนิกส์ ซัพพลาย จำกัด', 'คุณสมชาย', 'sales@electro-supply.co.th', '02-111-2222', '123 ถ.พระราม 3 กรุงเทพฯ', '0105551234567', 'credit_30', true),
  ('33333333-3333-4333-8333-333333333302', 'SUP-002', 'หจก. วัสดุก่อสร้างศรีสมบูรณ์', 'คุณสมหญิง', 'sr@srismboom.co.th', '053-222-333', '88 ถ.เชียงใหม่-ลำปาง เชียงใหม่', '0205545678912', 'credit_15', true),
  ('33333333-3333-4333-8333-333333333303', 'SUP-003', 'บริษัท เคมีภัณฑ์อุตสาหกรรม จำกัด', 'คุณวิชัย', 'contact@induschem.co.th', '038-333-444', '456 นิคมอุตสาหกรรมระยอง', '0105567891234', 'credit_45', true)
ON CONFLICT (supplier_code) DO NOTHING;

-- --- stock on hand ----------------------------------------------------------
-- (sku, warehouse) pairs so inventory pages have something to show.
INSERT INTO inventory_levels (id, sku_id, warehouse_id, quantity, reserved_quantity, reorder_point, version) VALUES
  ('44444444-4444-4444-8444-444444444401', '22222222-2222-4222-8222-222222222201', '11111111-1111-4111-8111-111111111111', 1200, 0, 200, 1),
  ('44444444-4444-4444-8444-444444444402', '22222222-2222-4222-8222-222222222202', '11111111-1111-4111-8111-111111111111', 3400, 0, 500, 1),
  ('44444444-4444-4444-8444-444444444403', '22222222-2222-4222-8222-222222222203', '11111111-1111-4111-8111-111111111111',   80, 0,  40, 1),
  ('44444444-4444-4444-8444-444444444404', '22222222-2222-4222-8222-222222222204', '11111111-1111-4111-8111-111111111112',   12, 0,  15, 1),
  ('44444444-4444-4444-8444-444444444405', '22222222-2222-4222-8222-222222222205', '11111111-1111-4111-8111-111111111112',   45, 0,  30, 1),
  ('44444444-4444-4444-8444-444444444406', '22222222-2222-4222-8222-222222222201', '11111111-1111-4111-8111-111111111112',  150, 0, 200, 1)
ON CONFLICT (sku_id, warehouse_id) DO NOTHING;

COMMIT;

-- ============================================================================
-- HRM: employees, leave types, balances and approval chains
-- (needed for /api/modules/hrm/* to be usable)
-- ============================================================================

BEGIN;

INSERT INTO employees (id, employee_number, first_name, last_name, email, department, position, status, hire_date) VALUES
  ('55555555-5555-4555-8555-555555555501', 'EMP-001', 'สมชาย', 'ใจดี', 'somchai.j@example.co.th', 'IT', 'Engineer', 'Active', NOW() - INTERVAL '2 years'),
  ('55555555-5555-4555-8555-555555555502', 'EMP-002', 'สมหญิง', 'รักงาน', 'somying.r@example.co.th', 'IT', 'IT Manager', 'Active', NOW() - INTERVAL '4 years'),
  ('55555555-5555-4555-8555-555555555503', 'EMP-003', 'วิชัย', 'มั่นคง', 'wichai.m@example.co.th', 'HR', 'HR Director', 'Active', NOW() - INTERVAL '6 years')
ON CONFLICT (employee_number) DO NOTHING;

INSERT INTO leave_types (id, code, name, description, default_days, is_paid, is_active, requires_approval, min_days_notice, max_consecutive_days, carry_forward, max_carry_forward_days, approval_levels) VALUES
  ('66666666-6666-4666-8666-666666666601', 'ANNUAL', 'ลาพักร้อน', 'วันหยุดพักผ่อนประจำปี', 10, true, true, true, 3, 10, true, 5, 2),
  ('66666666-6666-4666-8666-666666666602', 'SICK', 'ลาป่วย', 'ลาป่วยพร้อมใบรับรองแพทย์', 30, true, true, true, 0, 30, false, NULL, 1),
  ('66666666-6666-4666-8666-666666666603', 'PERSONAL', 'ลากิจ', 'ธุระส่วนตัว', 3, true, true, true, 1, 3, false, NULL, 1),
  ('66666666-6666-4666-8666-666666666604', 'UNPAID', 'ลาไม่รับค่าจ้าง', 'ลาโดยไม่ได้รับค่าจ้าง', 0, false, true, true, 7, NULL, false, NULL, 1)
ON CONFLICT (code) DO NOTHING;

-- Approval chain: EMP-001 ANNUAL = level 1 EMP-002, level 2 EMP-003
INSERT INTO approval_chains (id, employee_id, leave_type_id, level, approver_id, is_active, reason) VALUES
  ('77777777-7777-4777-8777-777777777701', '55555555-5555-4555-8555-555555555501', '66666666-6666-4666-8666-666666666601', 1, '55555555-5555-4555-8555-555555555502', true, 'หัวหน้าทีม IT'),
  ('77777777-7777-4777-8777-777777777702', '55555555-5555-4555-8555-555555555501', '66666666-6666-4666-8666-666666666601', 2, '55555555-5555-4555-8555-555555555503', true, 'ผู้อำนวยการ HR'),
  ('77777777-7777-4777-8777-777777777703', '55555555-5555-4555-8555-555555555501', '66666666-6666-4666-8666-666666666602', 1, '55555555-5555-4555-8555-555555555502', true, 'หัวหน้าทีม IT')
ON CONFLICT (id) DO NOTHING;

-- Balance for the current year so a leave request can be submitted right away
INSERT INTO leave_balances (id, employee_id, leave_type_id, year, entitled_days, used_days, pending_days, carried_forward_days, version)
SELECT
  '88888888-8888-4888-8888-888888888801',
  '55555555-5555-4555-8555-555555555501',
  '66666666-6666-4666-8666-666666666601',
  EXTRACT(YEAR FROM NOW())::int,
  10, 0, 0, 0, 1
WHERE NOT EXISTS (
  SELECT 1 FROM leave_balances
  WHERE employee_id = '55555555-5555-4555-8555-555555555501'
    AND leave_type_id = '66666666-6666-4666-8666-666666666601'
    AND year = EXTRACT(YEAR FROM NOW())::int
);

COMMIT;

-- ============================================================================
-- Application users (replaces the hard-coded accounts that used to live in
-- main.rs). Passwords are PBKDF2-HMAC-SHA256; regenerate a hash with:
--   cargo run --bin hash-password -- 'MyNewPassword'
-- ============================================================================

BEGIN;

INSERT INTO users (id, username, password_hash, role, modules, is_active) VALUES
  ('99999999-9999-4999-8999-999999999901', 'admin',
   'pbkdf2-sha256$210000$eaafd61d5ce14ecda6187183a88e3e8c$36755b90a09c81ff57d9348e90dd6e00f1ec57d26c0dc4a6432f81c531c4bd6f',
   'admin',
   '["inventory","job_order","data_center","hrm","warehouse","sku","supplier","purchase"]'::jsonb,
   true),
  ('99999999-9999-4999-8999-999999999902', 'inv_mgr',
   'pbkdf2-sha256$210000$49bbc8e622d434d84584168565620da7$91cb5b8f9b9f268f8d2248d72aab0733d20266e02bdcf66cfdc020eaaddde275',
   'manager',
   '["inventory","warehouse","sku"]'::jsonb,
   true),
  ('99999999-9999-4999-8999-999999999903', 'purchase_mgr',
   'pbkdf2-sha256$210000$6242b3c3f05edfaac32e40205b65937d$93e3352e4077a1d0a56a9def9f8f23c9733f5c94bcf9c88cefd1c5ad4ad69531',
   'manager',
   '["purchase","supplier"]'::jsonb,
   true),
  ('99999999-9999-4999-8999-999999999904', 'hrm_mgr',
   'pbkdf2-sha256$210000$d7a55afb37d00b0c6042c3de361f1013$2ed4fd4ce8ca8650ac83a69a675b26d9a01647bc307744e038f76e8f85b8de39',
   'manager',
   '["hrm","job_order"]'::jsonb,
   true),
  ('99999999-9999-4999-8999-999999999905', 'readonly',
   'pbkdf2-sha256$210000$1afe1e09f5493f74e3763005323b0867$72ecfc997689b905a1ddf68ac8c39d328dcc5c977a02c381b3e5f6a0b0bab3a9',
   'readonly',
   '[]'::jsonb,
   true)
ON CONFLICT (username) DO NOTHING;

-- hrm_mgr is pinned to employee EMP-003 (HR Director) so the leave API resolves
-- an employee straight from the token (no X-Employee-Id header needed).
UPDATE users SET employee_id = '55555555-5555-4555-8555-555555555503'
WHERE username = 'hrm_mgr' AND employee_id IS NULL;

COMMIT;

-- ============================================================================
-- Extra HRM wiring so the `hrm_mgr` demo login (pinned to EMP-003) can use the
-- leave workflow out of the box.
-- ============================================================================

BEGIN;

INSERT INTO approval_chains (id, employee_id, leave_type_id, level, approver_id, is_active, reason) VALUES
  ('77777777-7777-4777-8777-777777777711', '55555555-5555-4555-8555-555555555503', '66666666-6666-4666-8666-666666666601', 1, '55555555-5555-4555-8555-555555555502', true, 'หัวหน้าฝ่าย HR'),
  ('77777777-7777-4777-8777-777777777712', '55555555-5555-4555-8555-555555555503', '66666666-6666-4666-8666-666666666602', 1, '55555555-5555-4555-8555-555555555502', true, 'หัวหน้าฝ่าย HR')
ON CONFLICT (id) DO NOTHING;

INSERT INTO leave_balances (id, employee_id, leave_type_id, year, entitled_days, used_days, pending_days, carried_forward_days, version)
SELECT
  '88888888-8888-4888-8888-888888888803',
  '55555555-5555-4555-8555-555555555503',
  '66666666-6666-4666-8666-666666666601',
  EXTRACT(YEAR FROM NOW())::int,
  15, 0, 0, 5, 1
WHERE NOT EXISTS (
  SELECT 1 FROM leave_balances
  WHERE employee_id = '55555555-5555-4555-8555-555555555503'
    AND leave_type_id = '66666666-6666-4666-8666-666666666601'
    AND year = EXTRACT(YEAR FROM NOW())::int
);

COMMIT;

-- ============================================================================
-- Service Job Order v2 (Group → Vessel → Project → Job) + report ตัวอย่าง
-- ทุกแถวใช้ UUID ตายตัว + ON CONFLICT DO NOTHING → รันซ้ำได้
-- ============================================================================

BEGIN;

-- --- groups -----------------------------------------------------------------
INSERT INTO service_groups (id, code, name, kind, tax_id, address, tel, email) VALUES
  ('99990000-0000-4000-8000-000000000001', 'SC', 'SC GROUP', 'fleet', '0105559000111', '88/1 ถ.สุขุมวิท ชลบุรี', '038-111-222', 'ops@scgroup.co.th'),
  ('99990000-0000-4000-8000-000000000002', 'UNIWISE', 'UNIWISE OFFSHORE', 'customer', '0105559000222', '12/3 ถ.ท่าเรือ สงขลา', '074-333-444', 'fleet@uniwise.co.th')
ON CONFLICT (code) DO NOTHING;

-- --- companies (Group → Company → Vessel) -----------------------------------
-- `vessels.company_id` เป็น NOT NULL (migration m20240108) → ต้องมีบริษัทก่อนสร้างเรือ
INSERT INTO service_companies (id, group_id, code, name, tax_id, address, tel, email, is_active) VALUES
  ('99990000-0000-4000-8000-000000000101', '99990000-0000-4000-8000-000000000001', 'SC', 'SC SHIPPING CO., LTD.', '0105559000111', '88/1 ถ.สุขุมวิท ชลบุรี', '038-111-222', 'ops@scgroup.co.th', true),
  ('99990000-0000-4000-8000-000000000102', '99990000-0000-4000-8000-000000000002', 'UNIWISE', 'UNIWISE OFFSHORE CO., LTD.', '0105559000222', '12/3 ถ.ท่าเรือ สงขลา', '074-333-444', 'fleet@uniwise.co.th', true)
ON CONFLICT (id) DO NOTHING;

-- --- vessels ----------------------------------------------------------------
INSERT INTO vessels (id, group_id, company_id, code, name, ves_type, callsign, imo, mmsi, year_built, flag, gross_tonnage, home_port, survey_required, voip_no) VALUES
  ('99990000-0000-4000-8000-000000001101', '99990000-0000-4000-8000-000000000001', '99990000-0000-4000-8000-000000000101', 'SCNATA', 'SC NATA', 'Offshore Supply Ship', 'HSNT1', 'IMO 9401234', 'MMSI 567001234', '2012', 'Thailand', '2450', 'Laem Chabang', true, '02-107-1755'),
  ('99990000-0000-4000-8000-000000001102', '99990000-0000-4000-8000-000000000002', '99990000-0000-4000-8000-000000000102', 'SCGLORY', 'SC GLORY', 'Passenger Ship', 'HSGL2', 'IMO 9505678', 'MMSI 567005678', '2016', 'Thailand', '3100', 'Songkhla', false, '02-107-1820')
ON CONFLICT (id) DO NOTHING;

-- --- contacts บนเรือ (ของเดิม con_name/tel/email) -----------------------------
INSERT INTO vessel_contacts (id, vessel_id, name, tel, email, is_primary) VALUES
  ('99990000-0000-4000-8000-000000001201', '99990000-0000-4000-8000-000000001101', 'SAKSIT KHUNRUNG', '061-419-6877', 'saksit.khunrung@scgroupthai.com', true),
  ('99990000-0000-4000-8000-000000001202', '99990000-0000-4000-8000-000000001102', 'คุณกัปตันสมศักดิ์', '081-234-5678', 'master@scglory.co.th', true)
ON CONFLICT (id) DO NOTHING;

-- --- projects (1 Project Code = 1 เรือ) --------------------------------------
INSERT INTO projects (id, vessel_id, code, agreement_start, agreement_end, survey_required, status, note) VALUES
  ('99990000-0000-4000-8000-000000002201', '99990000-0000-4000-8000-000000001101', 'SET-22SNT001-1', '2023-07-01', '2026-06-30', NULL, 'active', 'สัญญาบริการ VSAT/CCTV'),
  ('99990000-0000-4000-8000-000000002202', '99990000-0000-4000-8000-000000001102', 'SET-23GLR001-1', '2024-01-01', '2027-12-31', false, 'active', 'สัญญาบริการ TVRO')
ON CONFLICT (code) DO NOTHING;

-- --- jobs (เลขรัน YY + 4 หลัก ตามระบบเดิม) -----------------------------------
INSERT INTO service_jobs
  (id, plan_no, job_no, project_id, vessel_id, group_id, work_type, status, priority,
   description, due_date, end_date, eta, etd, approved_by, approved_at,
   completed_by, completed_at, created_by) VALUES
  -- survey ที่ปิดแล้ว (เป็นใบอ้างอิงให้ installation ผ่าน survey gate)
  ('99990000-0000-4000-8000-000000003001', NULL, '240078',
   '99990000-0000-4000-8000-000000002201', '99990000-0000-4000-8000-000000001101',
   '99990000-0000-4000-8000-000000000001', 'survey', 'completed', 1,
   'สำรวจหน้างานก่อนติดตั้ง VSAT', '2024-08-12', '2024-08-13', NULL, NULL,
   'admin', '2024-08-11 09:00:00', 'admin', '2024-08-13 17:00:00', 'admin'),
  -- installation ที่ปิดแล้ว + มีรายงานผล CCTV
  ('99990000-0000-4000-8000-000000003002', NULL, '240079',
   '99990000-0000-4000-8000-000000002201', '99990000-0000-4000-8000-000000001101',
   '99990000-0000-4000-8000-000000000001', 'installation', 'completed', 2,
   'ติดตั้ง CCTV + VSAT เพิ่ม 2 จุด', '2024-08-20', '2024-08-22',
   '2024-08-19 08:00:00', '2024-08-23 18:00:00', 'admin', '2024-08-18 10:00:00',
   'admin', '2024-08-22 16:30:00', 'admin'),
  -- installation ที่รออนุมัติ (เดโม survey gate / waiver)
  ('99990000-0000-4000-8000-000000003003', NULL, '240080',
   '99990000-0000-4000-8000-000000002202', '99990000-0000-4000-8000-000000001102',
   '99990000-0000-4000-8000-000000000002', 'installation', 'approve', 1,
   'ติดตั้ง TVRO ชุดใหม่ (เรือไม่ต้อง survey)', '2024-09-02', '2024-09-03', NULL, NULL,
   NULL, NULL, NULL, NULL, 'admin'),
  -- แผนงาน (ยังไม่มีเลขใบงาน) — PM รายปี (F4: recurrence)
  ('99990000-0000-4000-8000-000000003004', 'PL240001', NULL,
   '99990000-0000-4000-8000-000000002201', '99990000-0000-4000-8000-000000001101',
   '99990000-0000-4000-8000-000000000001', 'preventive_maintenance', 'planned', 1,
   'PM รายปี VSAT/CCTV', '2025-02-10', '2025-02-11', NULL, NULL,
   NULL, NULL, NULL, NULL, 'admin')
ON CONFLICT (id) DO NOTHING;

-- --- recurrence ของแผน PM ตัวอย่าง (ปิดงานแล้วสร้างรอบถัดไปให้เอง) -------------
UPDATE service_jobs
SET recurrence_rule = 'annual', recurrence_until = '2028-02-10'
WHERE id = '99990000-0000-4000-8000-000000003004'
  AND recurrence_rule IS NULL;

-- --- ท่าเรือ/ผู้ติดต่อของใบงานตัวอย่าง (ของเดิม 69/69 ใบ) ----------------------
UPDATE service_jobs SET port_name = 'PSB Jetty', port_province = 'Songkhla',
       contact_id = '99990000-0000-4000-8000-000000001201'
WHERE id IN ('99990000-0000-4000-8000-000000003001', '99990000-0000-4000-8000-000000003002');

UPDATE service_jobs SET port_name = 'Songkhla Anchorage', port_province = 'Songkhla',
       contact_id = '99990000-0000-4000-8000-000000001202'
WHERE id = '99990000-0000-4000-8000-000000003003';

-- --- อุปกรณ์/ซีเรียลในใบงาน (ของเดิม tbl_service_detail 390 แถว) ----------------
INSERT INTO service_job_equipment (id, job_id, code, name, serial_number, quantity, action) VALUES
  ('99990000-0000-4000-8000-000000002301', '99990000-0000-4000-8000-000000003002',
   '03-01-0002', 'HIK VISION NETWORK VIDEO RECORDER (NVR) DS-7604NI-K1/4P', 'D04974375', 1, 'install'),
  ('99990000-0000-4000-8000-000000002302', '99990000-0000-4000-8000-000000003002',
   '03-02-0004', 'Network Camera (CCTV) DS-2CD2021G1-I', 'D52433149', 1, 'install'),
  ('99990000-0000-4000-8000-000000002303', '99990000-0000-4000-8000-000000003002',
   '03-02-0004', 'Network Camera (CCTV) DS-2CD2021G1-I', 'D52433195', 1, 'install')
ON CONFLICT (id) DO NOTHING;

-- --- ทะเบียนอุปกรณ์บนเรือ (แทน old_equipment) ---------------------------------
-- ของที่ติดตั้งจากใบงาน 240079 + ของที่ติดตั้งมาก่อนใช้ระบบ (job_id = NULL)
INSERT INTO vessel_equipment
  (id, vessel_id, job_id, code, name, serial_number, quantity, status, installed_at, note) VALUES
  ('99990000-0000-4000-8000-000000002601', '99990000-0000-4000-8000-000000001101',
   '99990000-0000-4000-8000-000000003002', '03-01-0002',
   'HIK VISION NETWORK VIDEO RECORDER (NVR) DS-7604NI-K1/4P', 'D04974375', 1, 'installed',
   '2024-08-22', 'ติดตั้งจากใบงาน 240079'),
  ('99990000-0000-4000-8000-000000002602', '99990000-0000-4000-8000-000000001101',
   '99990000-0000-4000-8000-000000003002', '03-02-0004',
   'Network Camera (CCTV) DS-2CD2021G1-I', 'D52433149', 1, 'installed',
   '2024-08-22', 'ติดตั้งจากใบงาน 240079'),
  ('99990000-0000-4000-8000-000000002603', '99990000-0000-4000-8000-000000001101',
   NULL, '01-05-0001', 'VSAT Antenna 1.2m', 'ANT-SC-NATA-01', 1, 'installed',
   '2023-05-10', 'ติดตั้งมาก่อนเริ่มใช้ระบบ (เพิ่มด้วยมือ)'),
  ('99990000-0000-4000-8000-000000002604', '99990000-0000-4000-8000-000000001102',
   NULL, '01-06-0001', 'TVRO Antenna 1.8m', 'ANT-SC-GLORY-01', 1, 'installed',
   '2024-01-15', NULL)
ON CONFLICT (id) DO NOTHING;

-- --- ทะเบียน SN ในคลัง (sku_serials) -----------------------------------------
-- ต้องมาหลัง service_jobs เพราะมี FK job_id; ตัวอย่างครบ 3 สถานะที่หน้า Config ใช้
INSERT INTO sku_serials (id, sku_id, serial_number, warehouse_id, vessel_id, job_id, status, installed_at, note) VALUES
  ('99990000-0000-4000-8000-000000004101', '22222222-2222-4222-8222-222222222201', 'CAP-100-0001', '11111111-1111-4111-8111-111111111111', NULL, NULL, 'in_stock', NULL, 'รับเข้าคลังจาก GR ตัวอย่าง'),
  ('99990000-0000-4000-8000-000000004102', '22222222-2222-4222-8222-222222222202', 'RES-10K-0001', '11111111-1111-4111-8111-111111111111', '99990000-0000-4000-8000-000000001101', '99990000-0000-4000-8000-000000003002', 'installed', '2024-08-22', 'ติดตั้งจากใบงาน 240079'),
  ('99990000-0000-4000-8000-000000004103', '22222222-2222-4222-8222-222222222205', 'GLV-L-0001', '11111111-1111-4111-8111-111111111111', NULL, NULL, 'damaged', NULL, 'บรรจุภัณฑ์ฉีกขาด')
ON CONFLICT (sku_id, serial_number) DO NOTHING;

-- --- เอกสารอ้างอิง (ของเดิม tbl_service_docs) ---------------------------------
INSERT INTO service_job_documents (id, job_id, kind, number) VALUES
  ('99990000-0000-4000-8000-000000002401', '99990000-0000-4000-8000-000000003002', 'quotation', 'QT-240079-1'),
  ('99990000-0000-4000-8000-000000002402', '99990000-0000-4000-8000-000000003002', 'po', 'PO-SC-2024-077')
ON CONFLICT (id) DO NOTHING;

-- --- products / assignments --------------------------------------------------
INSERT INTO service_job_products (id, job_id, product_code) VALUES
  ('99990000-0000-4000-8000-000000004001', '99990000-0000-4000-8000-000000003002', 'CCTV'),
  ('99990000-0000-4000-8000-000000004002', '99990000-0000-4000-8000-000000003002', 'VSAT'),
  ('99990000-0000-4000-8000-000000004003', '99990000-0000-4000-8000-000000003003', 'TVRO')
ON CONFLICT (id) DO NOTHING;

INSERT INTO service_job_assignments (id, job_id, employee_id, member_name, role) VALUES
  ('99990000-0000-4000-8000-000000005001', '99990000-0000-4000-8000-000000003002', '55555555-5555-4555-8555-555555555501', 'สมชาย ใจดี', 'leader'),
  ('99990000-0000-4000-8000-000000005002', '99990000-0000-4000-8000-000000003002', '55555555-5555-4555-8555-555555555503', 'วิชัย มั่นคง', 'technician')
ON CONFLICT (id) DO NOTHING;

-- --- report ตัวอย่าง (CCTV) ---------------------------------------------------
INSERT INTO service_job_reports
  (id, job_id, template_key, header, answers, customer_remark, customer_comment,
   status, signed_by, submitted_by, submitted_at, created_by) VALUES
  ('99990000-0000-4000-8000-000000006001', '99990000-0000-4000-8000-000000003002', 'cctv',
   '{"ves_location":"Monkey Island","nvr_ip":"10.20.30.11","nvr_mac":"00:1A:2B:3C:4D:5E"}'::jsonb,
   '{"1.1.1":"pass","1.1.2":"pass","1.1.3":"green","1.1.4":"checked","1.1.5":"pass"}'::jsonb,
   'กล้องทั้ง 2 จุดทำงานปกติ', 'ลูกค้าเซ็นรับงานเรียบร้อย',
   'submitted', 'คุณกัปตันสมศักดิ์', 'admin', '2024-08-22 16:00:00', 'admin')
ON CONFLICT (id) DO NOTHING;

COMMIT;
