# Legacy "Support" (CI3) — ถอด Process จากโค้ดจริง + ข้อมูลจริง

> ที่มา: `incoming/support/` (CodeIgniter **3**, ไม่ใช่ CI4) + dump `admin_support.sql`
> ตัวเลขจาก dump: **41 ตาราง**, `tbl_service` **68 ใบงาน** (64 ปิดงานแล้ว, 4 ค้างที่ `fixed`)
> โหมดงาน: Survey 64 · Installation 3 · Preventive Maintenance 1
> Controller หลัก: `Service.php` (2,349 บรรทัด), `Prints.php` (1,267), `Report.php` (658), `Pages.php` (717)
>
> เอกสารนี้เป็น **ข้อสรุปเพื่อตัดสินใจ** ยังไม่ใช่แบบก่อสร้าง — ใช้คู่กับ `PROCESS_FLOW.md` ของระบบใหม่

---

## 1. ระบบเดิมคืออะไร (โดเมนจริง)

ระบบบริการ **อิเล็กทรอนิกส์/ไอทีบนเรือ** (VSAT, TVRO, CCTV, VOIP, PMS/PC) ให้บริการที่ **ท่าเรือ**
→ หน่วยงานจริงคือ `Job Order` (ใบแจ้งซ่อม) ที่ผูก **ลูกค้า → เรือ → ท่าเรือ → อุปกรณ์ → ช่าง → รายงานผล**

| แนวคิด | ตารางเดิม |
|---|---|
| ใบงาน (หัวใจ) | `tbl_service` (48 คอลัมน์) |
| อุปกรณ์ที่ติดตั้ง/ซ่อมในใบนั้น | `tbl_service_detail` (code, service_name, serial_number, amount) |
| ระบบที่เกี่ยวข้องในใบนั้น | `tbl_service_product` (KU Band Thaicom, CCTV, TVRO, VOIP, …) |
| ช่างผู้ปฏิบัติ | `tbl_engineer` (ชื่อ + รายละเอียด, **ผูกคนจริงไม่ได้**) |
| เอกสารอ้างอิง | `tbl_service_docs` (`quote_no`, `po_no`, `con_no`) |
| ประวัติ/ตีกลับ | `tbl_history` + `tbl_service.his_count` |
| แจ้งเตือน/อีเมลต่อขั้น | `tbl_notify` (คอลัมน์ `user_*` / `*_date` ต่อสถานะ) |
| ปฏิทินงาน | `tbl_calendar` (สีต่อสถานะ) , `tbl_plan_work` (แผนงานซ้ำโครง `tbl_service`) |
| ทะเบียนอุปกรณ์บนเรือ | `old_equipment` (fleet/vessel/satellite/zone/antenna/modem/cctv/voip/tvro/status) |
| งานเลื่อน/พัก | `tbl_suspend` (from_date → to_date) |
| Package / data quota | `tbl_package`, `tbl_project_topup*`, `tbl_project_setting` |
| รายงานผล (ต่อระบบ) | `tbl_report_{pms,cctv,tvro,voip,vsat}` + `tbl_atp_detail` + `tbl_atp_upload` (ไฟล์/รูป) |
| ผู้ใช้ | `tbl_admin` (`admin_position`: Super admin / Management / Admin / employee) |

**ข้อมูลลูกค้า/เรือ/ท่าเรือ ถูก copy ลงในใบงานทุกใบ** (`cus_*`, `ves_*`, `port_*`, `con_*`) — ไม่มี master table
ทำให้แก้ข้อมูลเรือที่เดียวไม่ได้ และมีข้อมูลเพี้ยนปนกัน (ดู `ves_imo`/`ves_mmsi` ที่สลับกันในข้อมูลจริง)

---

## 2. Process as-is (จาก `Service::change_status()`)

```
                     ┌──────────── ตีกลับ (Back_Order) ────────────┐
                     │  his_count++ , log tbl_history              │
                     ▼                                             │
[สร้างใบงาน] created ──save──► verify ──verify──► approve ──approve──► wait ──finish──► fixed ──close──► done ('')
      │                          │                   │                 │                  │
      └──────── cancel ──────────┴───────────────────┴─────────────────┴──────────────────┘
```

| สถานะ | ความหมาย | ใครกด | ผลข้างเคียงในโค้ด |
|---|---|---|---|
| `created` | สร้างใบแจ้งซ่อม | ธุรการ/เซลล์ | `tbl_calendar.color = #ffcca0` |
| `verify` | ผู้ตรวจสอบข้อมูล | ผู้ตรวจ | `tbl_notify.user_save/save_date`, อีเมลหัวข้อตามโหมดงาน |
| `approve` | รออนุมัติ | ผู้อนุมัติ | `service.approve_date`, calendar → `#ffa500`, ตั้ง flag `cctv/tvro/voip/vsat` ตาม product |
| `wait` | อนุมัติแล้ว/กำลังทำ | ผู้อนุมัติ | calendar → `#3cb371`, ตอนจบขั้นนี้เขียน `old_equipment` (ทะเบียนอุปกรณ์) |
| `fixed` | งานเสร็จ รอตรวจ/รอปิด | ช่าง | calendar → `#ff0000`; ถ้า Installation → เช็คสัญญา/ปิด `old_equipment.status` |
| `done` (`''`) | ปิดงาน | ผู้ปิดงาน | `tbl_notify.user_complete/complete_date` |
| `cancel` | ยกเลิก (ผ่าน "Delete Job Order") | ผู้มีสิทธิ์ | calendar → สีขาว, log history |

**Suspend** (`tbl_suspend`) = เลื่อนช่วงวันที่โดยไม่เปลี่ยนสถานะ — ระบบใหม่ทำเป็น `on_hold` + ช่วงเวลาได้ชัดกว่า

---

## 3. Report หลังจบงาน (ส่วนที่ระบบใหม่ยังไม่มีเลย)

ระบบเดิมมี **2 ชุดรายงาน** ที่คนหน้างานกรอกจริง:

1. **Checklist ต่อระบบ** — `views/pages/reports/{pms,cctv,tvro,voip,vsat}_report.php`
   เช่น CCTV: `1.1.1 Camera (Monkey Island)` เลือก `Pass / Not Pass`, `1.1.3 NVR Status` เลือก `Green / Red`,
   `1.1.4 Rack Physical Check` = `Checked / Not Checked` → เก็บลง `tbl_report_cctv.cctv1_1 … cctv5_2`
   + `ves_location`, `nvr_ip`, `nvr_mac`, `customer_remark`, `customer_comment`
2. **ATP (Acceptance Test Procedure)** — `tbl_atp_detail` (`page6_11…page7_41`, download/upload, mac_address,
   type_device, email, website) + **แนบไฟล์/รูปต่อหน้า** ใน `tbl_atp_upload` (โฟลเดอร์ `upload_atp/{240001…}`)
3. **พิมพ์รายงาน** — `Prints.php`: `print_job`, `print_pms`, `print_cm`, `print_report`, `print_atp_install`,
   `print_atp_survey`, `print_customer`, `export_excel`

> จุดสำคัญ: ระบบเดิม**ไม่มีแนวคิด "ใบเบิกของ/อะไหล่ – สต็อก – มูลค่างาน"** เลย
> (มีแต่ `service_detail` ที่เป็นรายการอุปกรณ์ + `amount`) → ระบบใหม่ชนะตรงนี้ทันทีเพราะมี inventory/stock จริง

---

## 4. ปัญหาเชิงโครงสร้าง → "ทำให้ง่ายขึ้นได้อย่างไร"

| # | ปัญหาในของเดิม | หลักฐาน | ทางที่ง่ายกว่าในระบบใหม่ |
|---|---|---|---|
| P1 | **Checklist กลายเป็นคอลัมน์** (`cctv1_1`, `vsat2_9`, `pms3_2` …) 5 ตาราง × ~30 คอลัมน์ | `tbl_report_cctv` 26 คอลัมน์, `tbl_report_vsat` 39 คอลัมน์ | 1 ตาราง `job_report` + `template_key` + `answers jsonb` → เพิ่ม checklist ใหม่ **ไม่ต้อง migration** |
| P2 | สถานะใช้ `''` (สตริงว่าง) แทน `done` | `service_status varchar(10) NOT NULL DEFAULT 'created'` | enum ชัดเจน `draft·submitted·approved·scheduled·in_progress·work_done·closed` + `cancelled/on_hold` |
| P3 | ตีกลับถูกนับเป็น "สถานะ" (`his_count`) และรีเซ็ตกลับ `created` | `Back_Order()` | ทำเป็น **transition + audit log** ไม่แตะ "สถานะปัจจุบัน" |
| P4 | copy ข้อมูลลูกค้า/เรือ/ท่าเรือลงทุกใบงาน | 48 คอลัมน์ใน `tbl_service` | master: `customers`, `vessels`, `ports`, `contacts` + snapshot บางฟิลด์ ณ วันปิดงาน |
| P5 | `tbl_service` กับ `tbl_plan_work` โครงซ้ำกัน | 2 ตาราง field คล้ายกัน | 1 ตาราง `job_orders` + ตาราง `job_schedule` (ช่วงวันที่/นัด) |
| P6 | ช่างเป็นข้อความ (`tbl_engineer.engineer varchar`) | ไม่ผูก `employee` | `job_assignments(job_id, employee_id, role)` → ต่อ HRM (กะ/ลา/โอที) ได้ |
| P7 | flag `pms/cctv/tvro/voip/vsat` ในหัวใบ ซ้ำกับข้อมูลรายงาน | `tbl_service.cctv`, `tbl_report_cctv` | derive จาก `job_report` / `job_products` (ไม่ต้องเก็บซ้ำ) |
| P8 | แจ้งเตือนต่อขั้นเก็บเป็นคอลัมน์ (`user_verify`, `verify_date`, …) | `tbl_notify` | `job_status_history` + notifications (มีอยู่แล้วใน HRM) |
| P9 | ไม่มี FK / index ที่จำเป็น, query ต่อสตริง | `"... WHERE due_date >= '$datestart'"` | SeaORM + FK (ระบบใหม่มี migration + constraints แล้ว) |
| P10 | รหัสผ่านเป็น **SHA-1 ไม่มี salt** | `d033e22ae348aeb5660fc2140aec35850c4da997` = sha1("admin") | PBKDF2 ที่มีอยู่แล้ว + บังคับเปลี่ยนรหัสเมื่อ import (ถ้าทำ migration data) |

**สรุป "ง่ายขึ้น" 5 ข้อที่แนะนำจริง** (เรียงตามผลตอบแทน/แรงที่ใช้)

1. **Report = template + JSON** (P1) → ลด 5 ตาราง/140 คอลัมน์ เหลือ 2 ตาราง และเพิ่ม checklist ใหม่ได้เอง
2. **ยุบสถานะ 7 → 6 + แยก "ตีกลับ" เป็น event** (P2/P3) → state machine อ่านง่าย, UI ปุ่มเดียวต่อขั้น
3. **Master data + snapshot** (P4) → เปลี่ยนข้อมูลเรือ/ลูกค้าที่เดียว, สร้างใบงานเสร็จใน 30 วินาทีจาก vessel ที่มีอยู่
4. **ผูกช่างกับ employee + ทีม** (P6) → ต่อ HRM/ค่าแรง/OT และมอบหมายงานหลายคนได้
5. **เบิกของผูกกับใบงาน + มูลค่าวัสดุ** (ของใหม่) → ต่อใบเสนอราคา/PO/วางบิลได้ (ของเดิมมีแค่ `quote_no/po_no` เป็นข้อความ)

---

## 5. โครงที่เสนอในระบบใหม่ (ร่าง)

```sql
-- master
customers(id, code, name, tax_id, address, tel, email, zipcode)
vessels(id, customer_id, fleet, name, type, callsign, imo, mmsi, year_built, flag, gross_tonnage, home_port)
ports(id, name, province, country)
contacts(id, customer_id, vessel_id, name, tel, email)      -- ผู้ติดต่อบนเรือ

-- งาน
job_orders(id, job_no, customer_id, vessel_id, port_id, contact_id,
           work_type,            -- survey | installation | uninstall | pm | cm
           status, priority, description,
           scheduled_start, scheduled_end, eta, etd,
           agreement_start, agreement_end,
           approved_by, approved_at, closed_by, closed_at,
           created_by, created_at, updated_at)
job_order_products(job_id, product_code)                     -- CCTV/TVRO/VOIP/VSAT…
job_order_equipment(job_id, sku_id, serial_number, qty, action)  -- ติดตั้ง/ถอด/เปลี่ยน
job_assignments(job_id, employee_id, role)                   -- หัวหน้าทีม/ช่าง/ผู้ตรวจ
job_status_history(job_id, from_status, to_status, by_user, reason, at)  -- รวม "ตีกลับ"
job_documents(job_id, kind, number)                          -- quote_no / po_no / con_no
job_report(id, job_id, template_key, answers jsonb, submitted_by, submitted_at,
           customer_remark, customer_comment, signed_by, signed_at)
job_attachments(job_id, report_id, kind, file_path, page)
material_issue(job_id, …) / material_return(job_id, …)        -- ✅ มีอยู่แล้วในระบบนี้
```

**State machine ที่เสนอ**

```
draft ─submit─► submitted ─verify─► approved ─schedule─► scheduled ─start─► in_progress
                                                                              │
                                                     work_done ◄── report ─────┘
                                                        │
                                                     closed   (ต้องมี report + ลูกค้าเซ็น)
   ทุกขั้น: ─cancel─► cancelled   ·   ─hold─► on_hold (มีช่วง from/to)   ·   ─return─► สถานะก่อนหน้า + เหตุผล
```

---

## 6. จุดเชื่อมกับโมดูลอื่น (เป้าหมาย "ทำให้ process ต่อกันมากขึ้น")

| จุดเชื่อม | ทำอะไรได้ | ต้องมีอะไรเพิ่ม |
|---|---|---|
| **Inventory** (มีแล้ว) | เบิกอะไหล่ต่องาน, คืนของ, ตัดสต็อก, ต้นทุนวัสดุต่องาน | `job_order_equipment` + ผูก `serial_number` กับ ledger |
| **Purchase** (มีแล้ว) | ซื้ออะไหล่เฉพาะงาน (PR/PO/GR) แล้วตัดเข้างาน | job_id ใน PR/PO |
| **HRM** (มีแล้ว) | ทีมช่าง, กะ, ลา, โอที, ค่าแรงต่องาน | `job_assignments` → employee |
| **Reports** (มี endpoint) | งานค้าง/เกินกำหนด, SLA ต่อโหมดงาน, ต้นทุนต่องาน | aggregate จาก `job_orders` + material |
| **Vessel/Port registry** (ใหม่) | ทะเบียนอุปกรณ์บนเรือ + ประวัติ PM รายลำ | แทน `old_equipment` ด้วย `vessel_equipment` + plan PM |
| **Docs/Quotation** (อนาคต) | ใบเสนอราคา → PO → ใบวางบิล | `job_documents` + ลูกค้า |

---

## 7. Roadmap ที่แนะนำ (ทีละเฟส ให้เลือกได้)

| เฟส | เนื้อหา | ผลลัพธ์ |
|---|---|---|
| **F1** | Master data (customer/vessel/port/contact) + `job_orders` ใหม่ + state machine + history | สร้าง/มอบหมาย/ปิดงานได้จริง บนโครงที่ต่อยอดได้ |
| **F2** | Report engine (template + jsonb) + แนบไฟล์/รูป + ลูกค้าเซ็น | ปิดงานพร้อมหลักฐาน (ของเดิมมี checklist นี้) |
| **F3** | เบิกวัสดุผูกงาน + ต้นทุนต่องาน + เชื่อม PR/PO | เห็นกำไรต่องาน |
| **F4** | ปฏิทิน/นัดหมาย (ETA/ETD), แจ้งเตือนเกินกำหนด, Reports/SLA, พิมพ์เอกสาร | ใช้งานหน้างานครบวงจร |

---

## 8. ต้องเคาะก่อนลงมือ

1. **Vocabulary**: ใช้คำว่า `Job Order` (ใบงาน) ตามของเดิม หรือเปลี่ยนเป็น `Service Order`? และเลขรันแบบเดิม `YYMMDD`/รันปี (`240078`) หรือรูปแบบใหม่
2. **โหมดงาน (work_type)**: `Survey · Installation · Uninstall · Preventive Maintenance · Corrective Maintenance` ครบไหม มีอย่างอื่นอีกไหม
3. **ขั้นอนุมัติ**: ต้องมี 2 ขั้น (verify → approve) จริงหรือรวมเป็นขั้นเดียว? ของจริงข้อมูลชี้ว่าอนุมัติผ่านหมด (approve 1 ใบ) แต่ verify 12 ใบ
4. **Report**: ต้องคง checklist 5 ชุดเดิม (PMS/CCTV/TVRO/VOIP/VSAT) เป๊ะ ๆ เพื่อพิมพ์แบบเดิม หรือปรับใหม่ได้
5. **ลูกค้าเซ็น**: ต้องเป็นลายเซ็นบนจอ/อัปโหลดรูปใบเซ็น หรือพอแค่ชื่อผู้รับ + ไฟล์แนบ
6. **การเงิน**: เฟสนี้ยังไม่ต้องมีใบเสนอราคา/วางบิลใช่ไหม (ของเดิมมีแค่เลข quote/po)

---

# 9. F1 Design — ตกลงกันแล้ว (Working Tree: Group → Vessel → Project → Job Order)

**การตัดสินใจที่เคาะแล้ว**
1. `work_type` ครบ 5 แบบ: `survey · installation · uninstall · preventive_maintenance · corrective_maintenance`
2. อนุมัติ **2 ขั้น**: `verify` → `approve` (คงตามของเดิม)
3. เลขใบงาน **คงรูปแบบเดิม**: `YY` + running 4 หลักต่อปี เช่น `240078` (ของเดิม `service_invoice`)
4. **Disrupt**: หน้า Job Order เป็น **Working Tree** — `Group (Customer/Group Vessel) → Vessel → (Project) → Job Order`
   และ **Project Code ต้องถูกสร้างใหม่ภายใน vessel นั้น** (ไม่ดึงจากที่อื่น)

## 9.1 ลำดับชั้นข้อมูล (Working Tree)

```
Group            "SC GROUP" / "UNIWISE OFFSHORE"      (เจ้าของเรือ/ลูกค้า)
 └── Vessel      "SC NATA" (IMO, MMSI, type, flag, …)
      ├── Project    "SET-22SNT001-1"  (สัญญา: agreement_start → agreement_end)
      │    └── Job Order   240079 · Installation · done
      │    └── Job Order   240078 · Survey · done
      └── Project    "SET-23SNT002-1"
           └── Job Order   230012 · Preventive Maintenance · fixed
```

- **สร้าง Job Order ได้เฉพาะภายใน Vessel** (context บังคับ) — ไม่มีฟอร์มลอยที่ต้องเลือกเรือจาก dropdown ทั้งระบบ
- **Project Code สร้างใน vessel** (`POST /vessels/:id/projects`) แล้วเอาไปเลือกในใบงานได้
- ต้นไม้มี search +badge จำนวนงานค้าง (`created/verify/approve/wait/fixed`) ต่อ vessel

## 9.2 Schema (Postgres — จะแทน `job_orders` เดิม)

```sql
groups(id, code UNIQUE, name, kind, tax_id, address, tel, email, created_at, updated_at)
vessels(id, group_id FK, code, name, type, callsign, imo, mmsi,
        year_built, flag, gross_tonnage, home_port, is_active)
projects(id, vessel_id FK, code UNIQUE, agreement_start, agreement_end,
         status, note)                     -- Project Code ต่อเรือ (ไม่ดึงจากที่อื่น)
job_orders(id, job_no UNIQUE, project_id FK, vessel_id FK, group_id FK,
           work_type, status, priority, description, remark,
           due_date, end_date, eta, etd,
           submitted_by/at, verified_by/at, approved_by/at, closed_by/at,
           created_by, created_at, updated_at)
job_order_products(job_id, product_code)          -- CCTV/TVRO/VOIP/VSAT… (multi)
job_assignments(job_id, employee_id, role)        -- หัวหน้าทีม/ช่าง/ผู้ตรวจ
job_status_history(job_id, from_status, to_status, action, by_user, reason, at)
job_documents(job_id, kind, number)               -- quote_no / po_no / con_no
```

**State machine (ของใหม่ = ของเดิม + ชื่ออ่านง่าย)**

```
created ─submit─► verify ─verify─► approve ─approve─► wait ─finish─► fixed ─close─► done
   ▲                 │                │                 │
   └──── return ─────┴────────────────┴─────────────────┘   (ตีกลับ: บันทึก history + return_count)
   ทุกขั้น: ─cancel─► cancel        ─hold─► suspend(from_date, to_date)
```

## 9.3 เลขรันเอกสาร (ของเดิม → ระบบใหม่)

| เอกสาร | ของเดิม | ใหม่ (`document_sequences`) |
|---|---|---|
| Job Order | `YY` + 4 หลัก (`240078`) | `doc_type='JOB_ORDER'`, `period='24'`, `last_number+1` → `240079` |
| Project Code | มนุษย์ตั้ง (`SET-22SNT001-1`) | ตั้งเอง (unique ต่อระบบ) หรือ auto `SET-YY<รหัสเรือ><seq>` — รอยืนยัน |

## 9.4 API ที่จะเพิ่ม (REST, ใต้ guard module `job_order`)

```
GET    /api/v1/groups?q=                       POST /api/v1/groups
GET    /api/v1/groups/:id/vessels              POST /api/v1/groups/:id/vessels
GET    /api/v1/vessels/:id                    PUT  /api/v1/vessels/:id
GET    /api/v1/vessels/:id/projects            POST /api/v1/vessels/:id/projects
GET    /api/v1/vessels/:id/job-orders          POST /api/v1/vessels/:id/job-orders   (job_no auto)
GET    /api/v1/job-orders/tree?q=              -- ข้อมูลสำหรับ Working Tree + badge count
GET    /api/v1/job-orders/:id                  PUT  /api/v1/job-orders/:id
POST   /api/v1/job-orders/:id/verify | approve | start | finish | close | cancel | return | suspend
```

## 9.5 ต้องยืนยันอีก 4 ข้อ (ก่อนเขียนโค้ด F1)

1. **Group** เก็บข้อมูลออกบิลด้วย (tax_id/ที่อยู่/เบอร์/อีเมล) หรือเป็นแค่ "ชื่อกลุ่ม" แล้วมีตาราง Customer แยก underneath?
2. **Project Code**: ให้ผู้ใช้พิมพ์เอง (unique) หรือให้ระบบรันให้ และ **1 vessel มีหลาย project พร้อมกัน** ได้ไหม?
3. **Job Order บังคับต้องมี Project** ไหม (ถ้าไม่มี project → ใช้ agreement จาก Group/Vessel แทนได้หรือไม่)
4. **ย้าย vessel ข้าม group** และ **ย้าย job ข้าม vessel** อนุญาตไหม (ถ้าไม่ ผมจะล็อกไว้)

---

# 10. F1 Design (รอบ 2) — Survey gate · Calendar · Process board · Suspend ระดับเรือ

## 10.1 Survey ก่อน Installation (บางลำต้อง / บางลำไม่ต้อง)

ระบบเดิม **ไม่มีการบังคับ** — เห็นได้จากข้อมูลจริง: มี Survey 64 ใบ และ Installation 3 ใบ
โดยไม่มีอะไรผูกว่า Installation ใบนั้นต้องมี Survey มาก่อน (คนจำเอง)

**แบบที่เสนอ — กติกา + ทางผ่อนผัน (ไม่บล็อกงานจริง)**

```sql
vessels(id, …, survey_required boolean NOT NULL DEFAULT true)   -- toggle ที่หน้าเรือ
projects(id, …, survey_required boolean NULL)                   -- override ต่อสัญญา (NULL = ตามเรือ)
job_waivers(id, job_id, rule, reason, approved_by, approved_at) -- ผ่อนผันพร้อมเหตุผล (audit)
```

กติกา (rule `installation_requires_survey`):

| เงื่อนไข | ผล |
|---|---|
| `work_type = installation` และ vessel/project ไม่ต้อง Survey | ผ่าน |
| ต้อง Survey แต่มี survey job ของเรือ(+project) สถานะ `fixed`/`done` | ผ่าน (แสดงลิงก์ "อ้างอิง Survey: 240078") |
| ต้อง Survey แต่ยังไม่มี/ยังไม่ปิด | **บล็อกที่ขั้น `approve`** → ข้อความ "ต้องปิดงาน Survey ก่อน" + ปุ่ม **Waive** (admin เท่านั้น, ต้องใส่เหตุผล) |

- จุดบล็อกเลือกที่ `approve` (ไม่ใช่ `start`) เพื่อให้ยังสร้าง/อนุมัติข้อมูลล่วงหน้าได้ และมี audit ชัด
- ทุกครั้งที่ Waive → เขียน `job_waivers` + `job_status_history`
- หน้า vessel แสดงสถานะ "ต้อง Survey ก่อนติดตั้ง: ใช่/ไม่ (override โดย project X)"

## 10.2 Calendar = ทางเข้าที่ 2 (service layer เดียวกัน)

- **ไม่เก็บตาราง calendar แยก** (ของเดิมมี `tbl_calendar` + `color` ซ้ำกับ `tbl_service` → ข้อมูลเพี้ยนได้)
- ปฏิทินอ่านจาก `job_orders.due_date/end_date` (+ ETA/ETD) และ `vessel_suspensions`
- สร้างงานจากปฏิทิน: `POST /api/v1/job-orders` **ตัวเดียวกัน** โดยส่ง `vessel_id` + `due_date/end_date` (prefill จากช่องที่คลิก)
- ลากเปลี่ยนวัน: `PUT /api/v1/job-orders/:id/schedule` → เขียน `job_status_history(action='reschedule')`
- สี = mapping จากสถานะ (คงที่ในโค้ด ไม่เก็บใน DB): `created #ffcca0 · verify #ffd166 · approve #ffa500 · wait #3cb371 · fixed #ff0000 · done #6c757d · cancel …`
- endpoint เสริม: `GET /api/v1/job-orders/calendar?from=&to=&group_id=&vessel_id=`

## 10.3 Process board (หน้าดู Process ของ JO ทั้งหมด)

หน้าจอเดียว มี tab ตามขั้น + ตัวนับ (ของเดิมใช้ query `?status=` แล้วเปลี่ยน title):

| Tab | สถานะที่รวม | ที่มา (ของเดิม) |
|---|---|---|
| **All** | ทุกสถานะ (ยกเว้น cancel ถ้าไม่เลือก) | `/pages/service` |
| **Add Service** | `created` | `created` ("Add Service") |
| **Verify** | `verify` | `verify` |
| **Approval** | `approve` | `approve` |
| **In Progress** | `wait` (+ `in_progress` ถ้าแยก) | `wait` ("Inprogress") |
| **Completed** | `fixed` + `done` (แยก badge "รอปิดงาน / ปิดแล้ว") | `fixed` ("Complete") |

- `GET /api/v1/job-orders?status=…&group_id=&vessel_id=&q=&page=` + `GET /api/v1/job-orders/stats` (นับต่อ tab)
- ทุกแถวคลิกเข้า detail ได้ และปุ่ม action ขึ้นตามสิทธิ์ + สถานะ (เหมือน working tree)

## 10.4 Suspend ย้ายไประดับ "เรือ" (ไม่ใช่การกระทำของ JO)

ของเดิม `tbl_suspend` ผูก `from_invoice` (ต่อใบงาน) ทั้งที่ความหมายจริงคือ "ระงับบริการของเรือช่วงหนึ่ง"
→ ของใหม่:

```sql
vessel_suspensions(id, vessel_id FK, from_date, to_date NULL, reason,
                   status,        -- active | ended | cancelled
                   created_by, created_at, ended_by, ended_at)
```

ผลในระบบ:
- **หน้า vessel**: แถบ "Suspended 2024-05-01 → 2024-06-30 (เหตุผล …)" + ปุ่มเริ่ม/สิ้นสุดการระงับ
- **Working Tree**: badge 🚫 ที่ vessel และนับ "งานที่กระทบ" (job ที่ due_date ทับช่วงระงับ)
- **สร้าง/นัดงาน**: ถ้าช่วงวันทับช่วงระงับ → เตือนและบล็อก (admin override ได้ พร้อมเหตุผล)
- **Calendar**: แสดงแถบระงับของเรือเป็น background
- **สถานะ job**: **ถอด `on_hold`/suspend ออกจาก state machine ของงาน** — งานยังเดินสถานะเดิม
  (ของเดิมการระงับไม่เปลี่ยน `service_status` อยู่แล้ว)

## 10.5 State machine (final draft)

```
created ─submit─► verify ─verify─► approve ─approve─► wait ─finish─► fixed ─close─► done
   ▲                 │                │(survey gate)     │
   └───── return ────┴────────────────┴──────────────────┘        (return_count++, history)
   ทุกขั้น: ─cancel─► cancel
   * ไม่มีสถานะ suspend/on_hold ในงาน — การระงับอยู่ที่ vessel_suspensions
```

## 10.6 ยังต้องเคาะ (4 ข้อ)

1. **Survey gate**: เกณฑ์อยู่ที่ **Vessel** (toggle) / **Project** (override) — ใช้ทั้งคู่ไหม และจุดบล็อกที่ `approve` ถูกต้องหรือควรเป็น `start`? ต้องมีสิทธิ์ **Waive** (admin + เหตุผล) ไหม
2. **Tab Completed**: รวม `fixed` (รอปิดงาน) กับ `done` (ปิดแล้ว) ไว้ tab เดียวกันและมี badge แยก — หรือแยกเป็น 2 tab
3. **Suspend**: ระงับ **ทั้งเรือ** (ทุกงาน) หรือเลือกเฉพาะบาง Product/Project; `to_date` บังคับกรอกหรือเปิดค้างได้ (จนกว่าจะสั่งสิ้นสุด)
4. **Calendar**: 1 ช่อง = 1 job ตาม `due_date–end_date`, ลากเลื่อนนัดได้, คลิกช่องว่างเพื่อสร้างงาน (prefill เรือ/วันที่) — ตรงตามที่ต้องการไหม

---

# 11. F1 Design (รอบ 3) — ตัดสินใจสุดท้าย + Planning ของเดิม

## 11.1 สิ่งที่เคาะแล้ว

| # | เรื่อง | ข้อสรุป |
|---|---|---|
| 1 | Survey gate | ใช้ทั้ง Vessel + Project override, บล็อกที่ `approve`, admin **Waive** ได้ (ต้องมีเหตุผล) |
| 2 | สถานะ | **รวม `fixed` + `done` เป็น `completed`** → `planned → created → verify → approve → wait → completed` + `cancel` |
| 2b | บังคับไฟล์แนบ | `wait → completed` **ต้องมี ≥ 1 attachment** (ไม่งั้น 422 `ATTACHMENT_REQUIRED`) |
| 3 | Suspend | ระดับ **เรือทั้งลำ**, `to_date` เปิดค้างได้ (NULL), มี scheduler อัปเดต `scheduled→active→ended` + event log |
| 4 | Calendar | 1 event ที่ **วันเริ่ม** + popup รายละเอียด, ลากเลื่อนนัด, คลิกช่องว่างสร้างงาน |
| 5 | Project Code | **1 Project Code = 1 เรือ** (`code UNIQUE`, `vessel_id NOT NULL`) |

## 11.2 Planning ของเดิมทำอะไร (จาก `Service::create_plan()` + `tbl_plan_work`)

- `plan_invoice = "PL" + genPlan()` → เก็บใน `tbl_plan_work.plan_invoice` **และ** `tbl_calendar.plan_invoice`
- `tbl_plan_work` copy 20+ คอลัมน์จาก `tbl_service` (cus_*, ves_*, create/due/end, status, completed_date, `from_invoice`, `to_invoice`, `mode`, `product`)
- ถ้า `mode` เป็น PM/CM และเลือกหลาย Product → **วนสร้าง plan ต่อ product โดยใช้ `plan_invoice` เดียวกัน**
- `pages/new_plan.php` มีฟิลด์เดียวกับ Job Order + checkbox **"By Pass to Maintenance"**
- `pages/plan.php` = 2 มุมมอง: **Find Installation** / **Find Maintenance**
- ตอนปิดงาน Installation โค้ดจะอ่าน `tbl_plan_work` ด้วย `to_invoice` → อัปเดตทะเบียน `old_equipment`
- `Schedule.php::check_suspend()` / `update_suspend()` = **cron เดิม** ที่ไล่อัปเดตสถานะระงับ (แต่ของเดิมไปแก้ `tbl_service.service_status='suspend'` ซึ่งปนกับสถานะงาน)

**ปัญหาของ Planning เดิม:** ข้อมูลซ้ำ (plan คู่กับ service), 1 `plan_invoice` ใช้หลาย product → join กำกวม,
calendar เก็บซ้ำกับตารางงาน, สถานะแผน/งานคนละชุด, ไม่มี kฏเกณฑ์ทำซ้ำ (PM รายเดือน/รายปี ต้องสร้างมือ)

## 11.3 Planning ใหม่ — "แผน = ใบงานที่ยังไม่เกิด"

```
service_jobs.status = 'planned'  +  plan_no = 'PL000123'      ← แผนงาน (ยังไม่มี job_no)
        │  กด "สร้างใบงาน"  (จาก calendar หรือจาก vessel/plan list)
        ▼
   job_no = '240079' , status = 'created'                      ← ใบงานจริง (เข้าสู่ process ปกติ)
```

- **ไม่ต้องมีตาราง plan แยก** (ตัดปัญหา copy ข้อมูล 20+ คอลัมน์) — reused ตารางเดียว
- 1 แผน **มีหลาย Product ได้** ผ่าน `service_job_products` (ไม่ต้องแตกใบเหมือนเดิม)
- Calendar แสดง **chip โปร่ง = planned** / **chip ทึบ = ใบงานจริง** ที่ `due_date` + popup
- ปุ่ม "สร้างใบงานจากแผน" คัดลอก: vessel/project/work_type/products/assignments/dates → ตั้ง `job_no` ใหม่, `status='created'`
- เลขแผน: `plan_no` = `PL` + running 6 หลัก (ของเดิม `PL`+genPlan) · เลขใบงาน: `YY` + 4 หลัก
- **ทำซ้ำ/PM รายปี/รายเดือน** (recurrence) = F4 — จะเก็บ `recurrence_rule` เพิ่มตอนนั้น

## 11.4 ไฟล์แนบ (บังคับก่อนปิดงาน)

```
POST /api/v1/job-orders/:id/attachments   (multipart: kind=photo|report|signature|other)
GET  /api/v1/job-orders/:id/attachments            · GET /…/attachments/:aid  (ดาวน์โหลดแบบมี auth)
DELETE /api/v1/job-orders/:id/attachments/:aid     (ก่อนปิดงานเท่านั้น)
```
- เก็บที่ `storage/service_jobs/{job_id}/{uuid}.{ext}` · allowlist: `jpg/jpeg/png/webp/pdf` · สูงสุด 15 MB/ไฟล์
- ปุ่ม **"จบงาน"** บน UI disable จนมีไฟล์ ≥ 1 (backend บังคับซ้ำอีกชั้นด้วย 422)

---

# 12. สถานะการนำไปใช้ (implemented)

อัปเดต: หลังรอบที่ 17 — โค้ดจริงอยู่ที่ `src/modules/service_job/` + `migration/src/m2024010{5,6}_*`

## 12.1 F1 — Working Tree + state machine (เสร็จ)

| ของใน §9–11 | ทำจริง |
|---|---|
| `groups → vessels → projects → service_jobs` | 14 ตาราง (`m20240105_000001`) — `service_groups`, `vessels`, `vessel_contacts`, `projects`, `service_jobs` + 6 ตารางลูก, `vessel_suspensions`, `vessel_suspension_events` |
| 1 Project Code = 1 เรือ | `projects.code UNIQUE` + `vessel_id NOT NULL` |
| สถานะรวม `fixed`+`done` = `completed` | `planned · created · verify · approve · wait · completed · cancel` (CHECK ใน DB + state machine ใน Rust) |
| เลขใบงาน `YY`+4 หลัก | `next_sequence('JOB_ORDER', 'YY')` → `260079`; แผนงาน `PL`+6 หลัก |
| แผน = ใบงานที่ยังไม่เกิด | `status='planned'` + `plan_no`, `job_no` เป็น NULL (มี CHECK คู่กัน) → `POST /job-orders/:id/convert` |
| Survey gate ที่ขั้น `approve` (vessel toggle + project override) | `check_survey_gate()` — ใช้ `projects.survey_required ?? vessels.survey_required`, ผ่านได้ถ้ามี survey job สถานะ `completed` หรือมี waiver |
| Waiver (admin + เหตุผล) | `service_job_waivers` + history action `waive` |
| Suspend ระดับเรือ + scheduler | `vessel_suspensions` (+`_events`), scheduler ทุก 60 วิ `scheduled→active→ended`, `effective_status` คำนวณจากวันที่ตอนอ่าน |
| Calendar = ทางเข้าที่ 2 | `GET /job-orders/calendar`, สร้างงานด้วย `POST /vessels/:id/job-orders` ตัวเดียวกับ tree, เลื่อนนัด `PUT /job-orders/:id/schedule` (history `reschedule`) |
| Process board | `GET /job-orders?status=…` + `GET /job-orders/stats` (นับต่อ tab) |
| Working Tree + search + badge | `GET /job-orders/tree?q=` — ค้นได้ทั้ง group / vessel code-name-IMO-MMSI / project code / `job_no` / `plan_no` / description, มี `open_jobs` + `suspended` ต่อเรือ |
| ไฟล์แนบ + บังคับก่อนปิดงาน | `service_job_attachments`, allowlist jpg/jpeg/png/webp/pdf, 15 MB, เก็บที่ `storage/service_jobs/{job_id}/{uuid}.{ext}`, ปิดงานไม่มีไฟล์ → 422 `ATTACHMENT_REQUIRED` |

## 12.2 F2 — Report engine (เสร็จ)

| ของใน §3/§4 P1 | ทำจริง |
|---|---|
| checklist เดิม 5 ชุด (PMS/CCTV/TVRO/VOIP/VSAT) | `service_report_templates` seed 5 ชุด — label/`legacy` column คัดจาก `views/pages/reports/*.php` + `views/print/Store.php` |
| template + `answers jsonb` (ไม่ต้อง ALTER TABLE) | `service_job_reports(job_id UNIQUE, template_key, header jsonb, answers jsonb, …)` |
| ชนิดข้อตรวจ | `pass_fail` (Pass/Not Pass) · `green_red` · `checked` (Checked/Not Checked) · `score_1_5` (PMS เดิม) · `date` · `text` · `number` |
| customer remark/comment + ลายเซ็นผู้รับ | `customer_remark`, `customer_comment`, `signed_by` |
| ขั้นตอน | `PUT /report` = ร่าง, `POST /report/submit` = ส่ง (ต้องตอบครบข้อ `required` → 422 `REPORT_INCOMPLETE` บอก code ที่ขาด) |
| ห้ามแก้หลังส่ง | `status='submitted'` → 409 `REPORT_ALREADY_SUBMITTED` |
| ผูกกับการปิดงาน | ถ้ามีรายงานเป็น draft → ปิดงานไม่ได้ (422 `REPORT_INCOMPLETE`) |

เพิ่มใหม่ที่ไม่อยู่ในดีไซน์เดิม: `GET /api/v1/report-templates` (ให้ UI สร้างฟอร์มได้เอง) และ
การเดา `template_key` จาก `service_job_products` (CCTV/TVRO/VOIP/VSAT/PMS) ถ้าไม่ส่งมา

## 12.3 F3 — วัสดุผูกใบงาน (เสร็จ — ยังไม่รวมต้นทุน)

| ของใน §6 | ทำจริง |
|---|---|
| เบิกอะไหล่ต่องาน ตัดสต็อกจริง | `POST /job-orders/:id/materials` → `stock_service::issue_batch` (ธุรกรรมเดียว, ledger อ้าง `reference_type='SERVICE_JOB'`, `reference_id=job`) |
| คืนของ | `POST /job-orders/:id/materials/returns` → `return_batch` (คืนเกินที่เบิกไม่ได้) |
| Idempotency | รับ `Idempotency-Key` header (กันกดซ้ำแล้วตัดสต็อกสองรอบ) |
| ดูรายการ/ยอด | `GET /job-orders/:id/materials` + `JobDetail.materials` (`issued_total` / `returned_total` / `net_total`) — อ่านจาก ledger ไม่เก็บซ้ำ |
| ไม่ให้เบิกงานที่จบแล้ว | `completed`/`cancel` → 400 |

## 12.3b รายละเอียดใบงานตอนสร้าง — ปิดช่องว่างจากของเดิม (รอบที่ 19)

ตรวจ fill-rate ของ `tbl_service` (69 ใบงาน) เทียบกับสิ่งที่ v2 เก็บได้ตอนสร้าง
แล้วเติมสิ่งที่ระบบเดิมกรอกครบทุกใบแต่ยังขาด

| ของเดิม | fill rate | เพิ่มเป็น |
|---|---|---|
| `tbl_service_detail` (อุปกรณ์ + serial + จำนวน) | **390 แถว / 68 ใบ** | `service_job_equipment` — ส่งได้ตอนสร้าง (`equipment[]`) + `POST/DELETE /job-orders/:id/equipment` · แสดงในแท็บ "อุปกรณ์/เอกสาร" |
| `con_name`/`con_tel`/`con_email` | 69/69 | `vessel_contacts` (master ต่อเรือ) + `service_jobs.contact_id` · `GET/POST/DELETE /vessels/:id/contacts` · เลือกได้ตอนสร้าง · แสดงใน detail |
| `port_name`/`port_province` | 69/69 | `service_jobs.port_name/port_province` (migration `m20240106_000002`) |
| `voip_no` | 69/69 | `vessels.voip_no` (แสดงใน tree + detail) |
| `remark_create` | 69/69 | `CreateJobCommand.remark` (เดิมส่งได้เฉพาะตอน update) |
| `tbl_service_docs` (quote/po/con) | 3/69 | `service_job_documents` — `POST/DELETE /job-orders/:id/documents` (ตารางเดิมมีอยู่แล้วแต่ไม่มีทางเขียน) |

ยังไม่ทำ (ตัดสินใจได้ทีหลัง): snapshot ข้อมูลลูกค้า/เรือ ณ วันปิดงาน (design §4 P4)

## 12.4 หลักฐานการตรวจ (รอบที่ 17)

```bash
cargo test --workspace      # 99 passed
cargo clippy --workspace --all-targets -- -D warnings   # 0
cargo fmt --check           # clean
scripts/smoke_service_job.sh # ALL SERVICE JOB SMOKE CHECKS PASSED (14 ขั้น)
```

`smoke_service_job.sh` ครอบคลุม: health → login → templates → group/vessel/project →
สร้างใบงาน (job_no รันเอง) → submit/verify → **409 SURVEY_REQUIRED** → waiver → approve →
reschedule → stats/tree → ตั้งสต็อก → **เบิก 3 คืน 1 (net=2)** → รายงาน draft →
**422 REPORT_INCOMPLETE** → ค่าไม่ผ่าน 400 → กรอกครบ + แนบ PDF → **ปิดงานไม่ได้ (draft report)** →
submit รายงาน → ปิดงานได้ → detail มี report+materials → **409 VESSEL_SUSPENDED** → override ผ่าน

---

# 13. ยังค้าง / ต้องเคาะ (ต่อจาก F3)

## 13.1 F4 — สถานะ (ทำแล้วบางส่วน รอบที่ 20)

| # | เรื่อง | สถานะ |
|---|---|---|
| 0 | ~~อุปกรณ์/ผู้ติดต่อ/ท่าเรือ/voip_no/remark ตอนสร้าง~~ | ✅ ทำแล้วในรอบที่ 19 (ดู §12.3b) |
| 1 | **ต้นทุนวัสดุต่องาน** | ✅ เลือก **snapshot ราคา ณ วันเคลื่อนไหว**: `skus.standard_cost` → `inventory_transactions.unit_cost` (ต้นทุนย้อนหลังไม่เปลี่ยน) + `GET/PUT /api/v1/inventory/sku-costs` · ใบงานเห็น `issued_cost/returned_cost/net_cost` |
| 2 | **พิมพ์เอกสาร** (`print_job`, `print_pms`, `print_cm`, `print_report`, `print_atp_*`, `print_customer`) | ❌ ยังไม่ทำ — ต้องเลือก HTML/PDF ฝั่ง frontend หรือ server-side + ฟอนต์ไทย |
| 3 | **Recurrence (PM รายเดือน/รายปี)** | ✅ `recurrence_rule` (monthly/quarterly/semiannual/annual) + `recurrence_until` + `recurrence_parent_id` — ปิดงานแล้วสร้าง planned ใบถัดไป (คัดลอก products/assignments/port/contact/remark) |
| 4 | **ATP / customer acceptance** | ✅ ใช้ `service_job_reports` อีก 2 template (`atp_survey`, `atp_installation`) — ไม่มีตารางใหม่; ยังไม่มีหน้าพิมพ์ (ข้อ 2) |
| 5 | **ทะเบียนอุปกรณ์บนเรือ** (`vessel_equipment` แทน `old_equipment`) | ✅ ตาราง `vessel_equipment` (serial + installed/removed + job_id) + `GET/POST/DELETE /api/v1/vessels/{id}/equipment` + auto-register ตอนปิดงาน (install/replace/remove) |
| 6 | **แจ้งเตือนต่อขั้น** (เดิม `tbl_notify`) | ✅ ใช้ตาราง `notifications` ของ HRM แต่เพิ่ม `recipient_user_id → users(id)` (migration รอบที่ 20) — ของเดิม FK `recipient_id → employees(id)` ทำให้ insert ของใบงานล้มเงียบ; ตอนนี้แยกผู้รับตามชนิดข้อความ |
| 7 | **Migration ข้อมูลเก่า** (68 ใบงาน + 41 ตาราง) | ❌ ยังไม่ทำ — ต้อง map `tbl_service` → `service_jobs` + `tbl_report_*` → `answers` |
| 8 | **UI ของ F4** | ✅ รอบที่ 20: กระดิ่งแจ้งเตือน (+deep link ไปใบงาน), ต้นทุนในแผงวัสดุ, ทะเบียนอุปกรณ์บนเรือ, ช่อง recurrence ในฟอร์ม, แท็บราคามาตรฐานวัสดุ — ดู §13.2 (ยังไม่ได้คลิกทดสอบบนเบราว์เซอร์) |

## 13.2 งานฝั่ง UI (rewrite แล้ว — ยังไม่ทดสอบบนเบราว์เซอร์จริง)

`central-api-frontend` rewrite หน้า `/job-orders` ใหม่ทั้งหน้า (ลบ `components/JobOrder/`,
`api/jobOrderService.ts`, `hooks/useJobOrders.ts` ที่ชี้ endpoint ที่ตายแล้ว)

| ส่วน | ไฟล์ |
|---|---|
| API client + type ครบทุก endpoint (`/api/v1/*`) | `src/api/serviceJobService.ts` |
| state/actions (tree, stats, list, calendar, report, materials, attachments, suspension) | `src/hooks/useServiceJob.ts` |
| หน้า + tab (Working Tree / Process Board / Calendar) | `src/components/ServiceJob/ServiceJob.tsx` |
| Working Tree (Group→Vessel→Project→Job + badge + suspension banner) | `.../WorkingTree.tsx` |
| Process board (tab ต่อขั้น + ตัวนับ + ค้นหา + แบ่งหน้า) | `.../ProcessBoard.tsx` |
| ปฏิทิน (chip ต่อวัน, planned = เส้นประ, คลิกสร้างงาน) | `.../JobCalendar.tsx` |
| รายละเอียด + lifecycle + waiver + ตีกลับ + เลื่อนนัด | `.../JobDetailDrawer.tsx` |
| ฟอร์มรายงานผล (สร้างฟอร์มจาก template + ตรวจครบก่อน submit) | `.../ReportPanel.tsx` |
| เบิก/คืนวัสดุ + ยอดคงเหลือในงาน | `.../MaterialsPanel.tsx` |
| ไฟล์แนบ (อัปโหลด/ดาวน์โหลด/ลบ + เตือนก่อนปิดงาน) | `.../AttachmentsPanel.tsx` |
| สร้าง group/vessel/project | `.../GroupVesselProjectModal.tsx` |
| สร้างใบงาน/แผนงาน (บังคับ vessel context) | `.../JobFormModal.tsx` |
| ระงับบริการระดับเรือ | `.../VesselSuspensionModal.tsx` |
| **F4** กระดิ่งแจ้งเตือน (badge + อ่านแล้ว + กระโดดไปใบงาน) | `.../shared/JobNotificationBell.tsx`, `src/hooks/useJobNotifications.ts` |
| **F4** ทะเบียนอุปกรณ์บนเรือ (อ่าน/เพิ่ม/ลบ + serial) | `.../VesselEquipmentModal.tsx` (ปุ่มใน Working Tree) |
| **F4** ต้นทุนวัสดุในใบงาน (ราคา/หน่วย + ต้นทุนต่อบรรทัด + ต้นทุนคงเหลือ) | `.../MaterialsPanel.tsx` |
| **F4** ช่อง recurrence (รอบ + ถึงวันที่) ตอนสร้างใบงาน/แผน | `.../JobFormModal.tsx`, `.../constants.ts` |
| **F4** แสดง recurrence/แผนรอบก่อนในรายละเอียด | `.../JobDetailDrawer.tsx` |
| **F4** ตั้งราคามาตรฐานวัสดุ (แท็บใหม่ในคลังสินค้า) | `src/components/Inventory/SkuCost/SkuCostPanel.tsx` |

**ตรวจแล้ว:** `tsc -b` 0 error · `oxlint` 0 · `npm run build` ผ่าน ·
ยืนยัน shape ของ JSON ทุก endpoint ที่ UI เรียกกับ backend จริงด้วย curl
(tree / stats / list / detail(รวม report+materials) / calendar / templates / suspensions /
sku-costs / vessel equipment / notifications)

**ยังไม่ได้:** ทดสอบคลิกจริงบนเบราว์เซอร์ (sandbox ไม่มี Chromium — ขาด `libglib-2.0`)
และยังไม่มี print/PDF (F4)

---

# 14. รอบที่ 21 — ชั้น Company + master data + ทะเบียน SN (Y)

## 14.1 ลำดับชั้นใหม่: Group → **Company** → Vessel → Project → Job

ของเดิม `tbl_group` เป็นเจ้าของเรือตรง ๆ ทำให้ใบกำกับ/ใบเสนอราคาออกในนาม Group
ทั้งที่ลูกค้าจริงเป็นนิติบุคคลย่อย — รอบนี้แทรกชั้น **Company** ลงไป:

```
service_groups ──1:N──► service_companies ──1:N──► vessels ──1:N──► projects ──1:N──► service_jobs
```

- `vessels.company_id` เป็น **NOT NULL** — migration backfill อัตโนมัติ: ทุก Group ได้บริษัทเริ่มต้น 1 บริษัท
  (คัดลอก `code`/`name`/`tax_id`/`address`/`tel`/`email` ของ Group มา) แล้วย้ายเรือเดิมเข้า บริษัทนั้น
- API: `GET/POST /api/v1/groups/:id/companies`, `GET/PUT /api/v1/companies/:id`, `GET/POST /api/v1/companies/:id/vessels`
- หน้า Working Tree เพิ่มระดับบริษัท (สร้าง/แก้/ย้ายเรือเข้า company)

## 14.2 Service master data (`/service-config` + API)

ของเดิม hard-code ในฟอร์ม / พิมพ์เอง — ตอนนี้เป็นตารางจริง แก้ได้จากหน้า Config

| ตาราง | seed | API |
|---|---|---|
| `service_provinces` | 77 จังหวัด (region) | `GET/POST /api/v1/provinces`, `PUT/DELETE /:id` |
| `service_ports` | 48 ท่า จาก `tbl_port` | `GET/POST /api/v1/ports`, `PUT/DELETE /:id` |
| `service_products` | 35 รายการ จาก `tbl_product` | `GET/POST /api/v1/products`, `PUT/DELETE /:code` |
| `sku_serials` | — (seed ตัวอย่าง 3 แถวใน `seed_demo.sql`) | `GET/POST /api/v1/serials`, `PUT/DELETE /:id`, `POST /:id/assign`, `/:id/return`, `/:id/write-off` — **module `inventory`** (ดูหน้า `คลังสินค้า → Serial Numbers`) |

## 14.3 ทะเบียน Serial Number (`sku_serials`) — กติกา

```
1 (sku, serial) = 1 แถว · UNIQUE (sku_id, serial_number)
status: in_stock → issued → installed → returned   (หรือ damaged / expired)

in_stock  : อยู่ในคลัง (warehouse_id)          ← เกิดตอนรับของ (GR)
issued    : เบิกออกจากคลังไปกับใบงาน            ← ผูก job_id
installed : ติดตั้งบนเรือจริง                   ← ผูก vessel_id + installed_at
returned  : คืนเข้าคลัง
damaged / expired : ตัดจำหน่าย (write-off)
```

- **จุดที่ SN เข้าระบบ** = ตอนรับของ: `POST /api/v1/purchase/receipts` ส่ง `line_items[].serial_numbers[]`
  → service ตรวจจำนวน/ความซ้ำ/สถานะว่าง แล้ว upsert `sku_serials` (`in_stock`, คลังของใบรับ)
- **ตัดจำหน่ายของในคลัง**: `POST /api/v1/inventory/write-off`
  `{sku_id, warehouse_id, quantity, reason: expired|damaged|scrap|lost, notes?}`
  → ledger `WriteOff` + `location_type = EXPIRED|SCRAP` (ใช้กลไก `adjust()` เดิม → idempotent, ยอดติดลบไม่ได้)

## 14.4 ยังค้างของรอบนี้

| # | เรื่อง | สถานะ |
|---|---|---|
| 1 | smoke ครอบ `write-off` และ `serial_numbers` ตอน GR | ❌ ยังไม่มีขั้นทดสอบ |
| 2 | ลบ master data ที่ถูกอ้างอยู่ (product/port/province/company) | ❌ ยัง `DELETE FROM` ตรง ๆ ไม่มี guard · `vessels.company_id` เป็น `ON DELETE CASCADE` |
| 3 | ~~สิทธิ์ของ `/serials` + `write-off`~~ | ✅ ย้ายเป็น module `inventory` แล้ว (Job Order เรียกผ่าน service ภายในเท่านั้น) + UI ย้ายไปหน้าคลัง |
| 4 | ผูก `service_products` ↔ `skus` (เพื่อ roll-up ต้นทุนราย product) | ❌ ยังไม่ผูก — product เป็น code อิสระ |
| 5 | พิมพ์เอกสาร / PDF (§13.1 ข้อ 2) และ migrate ข้อมูลเก่า (§13.1 ข้อ 7) | ❌ ยังไม่ทำ |
| 6 | คลิกทดสอบ UI จริงบนเบราว์เซอร์ | ❌ sandbox ไม่มี Chromium |
