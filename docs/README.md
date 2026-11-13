# rust-backend / docs

เอกสารของโปรเจกต์ ERP Central API — ใช้ร่วมกันทั้ง repo นี้ (`rust-backend/`) และ repo `central-api-frontend/`

> 📍 เอกสารทั้งหมดอยู่ **ใน repo นี้** (มี version control แล้ว)
> คำสั่งในเอกสารให้รันจาก **root ของ `rust-backend/`** เว้นแต่ระบุไว้เป็นอย่างอื่น

## เอกสารในชุดนี้

| ไฟล์ | เนื้อหา |
|---|---|
| [`WORK_PLAN.md`](WORK_PLAN.md) | แผนงาน/บันทึกรายรอบ + ผลตรวจ (round-by-round) |
| [`PROCESS_FLOW.md`](PROCESS_FLOW.md) | flow ของแต่ละ module (auth / master data / inventory / purchase / HRM) |
| [`ERP_OVERVIEW.md`](ERP_OVERVIEW.md) | ภาพรวมระบบ + ความเชื่อมโยงระหว่าง module |
| [`LEGACY_SUPPORT_PROCESS.md`](LEGACY_SUPPORT_PROCESS.md) | **Job Order v2** — ถอด process จากระบบเดิม (CI3) + design §9–11 + สถานะการทำ §12–14 |
| [`MANUAL_TEST_FLOW.md`](MANUAL_TEST_FLOW.md) | **ลำดับทดสอบด้วยมือ** 17 section + diagram — ใช้ตรวจว่า flow ถูก/ผิดทีละขั้น |
| [`SERIAL_TRACKING_DESIGN.md`](SERIAL_TRACKING_DESIGN.md) | **โมเดล SN / lot / กล่อง (UOM) / เครื่องมือช่าง / ประกัน** — ข้อสรุป + schema + เฟส P1–P4 |

## ภาพรวม workspace

ระบบ ERP (Inventory · Purchase · HRM Leave · Job Order · Data Center) แยกเป็น 2 repo

```
workspace/                          ← ไม่ได้อยู่ใน repo ใด (ไฟล์ในเครื่อง)
├── README.md                       ← ไฟล์ชี้ทาง (stub)
├── docker-compose.yml              ← รันทั้งระบบ (postgres + api + frontend)
├── central-api-frontend/           ← repo 2: React 19 + Vite + antd 6
└── rust-backend/                   ← repo 1: Rust + Axum + SeaORM + PostgreSQL
    ├── docs/                       ← เอกสารชุดนี้ ✅
    ├── openapi.yaml                ← API contract
    ├── migration/  scripts/  src/
    └── .env.example
```

### เริ่มใช้งานเร็วสุด (จาก root ของ workspace)

```bash
export JWT_SECRET=$(openssl rand -hex 32)      # จำเป็น — API ไม่ start ถ้าไม่มี
docker compose up -d --build                   # postgres:5433 (host), api:8080, frontend:3000

psql "postgres://postgres:postgres@localhost:5433/central_api" \
     -f rust-backend/scripts/seed_demo.sql     # ข้อมูลตัวอย่าง + user ทดสอบ (จำเป็น)

open http://localhost:3000
```

**ต้อง seed ก่อนถึงจะ login ได้:** ไม่มี migration ไหนสร้าง user — ถ้าตาราง `users`
ว่าง `POST /api/auth/login` จะได้ 401 เสมอ (`seed_demo.sql` เขียนแบบ `ON CONFLICT`
รันซ้ำได้)

บัญชีทดสอบ: `admin/admin123` · `hrm_mgr/hrm123` · `inv_mgr/inv123` · `purchase_mgr/purchase123` · `readonly/read123`

## อ่านอะไรก่อน

| ไฟล์ | ใช้เมื่อไหร่ |
|---|---|
| **[PROCESS_FLOW.md](PROCESS_FLOW.md)** | **เริ่มที่นี่** — ระบบทำงานยังไง, 1 request วิ่งผ่านชั้นไหน, flow ของทุก module, playbook "เริ่มงานแต่ละส่วนยังไง", ตาราง endpoint ↔ ไฟล์ ↔ ตาราง DB, กับดักที่เจอมาแล้ว |
| **[WORK_PLAN.md](WORK_PLAN.md)** | สถานะงานตอนนี้ / ทำอะไรไปแล้วในแต่ละรอบ / แผนต่อไป / สิ่งที่ยังต้องตัดสินใจ |
| **[ERP_OVERVIEW.md](ERP_OVERVIEW.md)** | ภาพรวมธุรกิจ & ขอบเขตระบบ ERP (ใช้คุยกับคนที่ไม่ใช่สายเทคนิค) |

## เอกสารแผนงาน (แผนตอนออกแบบ — ใช้อ้างอิง ไม่ใช่สถานะปัจจุบัน)

| ไฟล์ | เนื้อหา |
|---|---|
| [plans/inventory_plan.md](plans/inventory_plan.md) | แผนระบบคลังสินค้า (multi-warehouse, ledger, transfer) |
| [plans/inventory_ui_plan.md](plans/inventory_ui_plan.md) | แผนหน้า UI ฝั่งคลังสินค้า |
| [plans/hrm_leave_plan.md](plans/hrm_leave_plan.md) | แผนระบบลาหยุด + approval chain |

> เอกสารใน `plans/` เขียนไว้ก่อนลงมือ บางส่วนอาจต่างจากโค้ดจริงแล้ว — ให้ยึด `PROCESS_FLOW.md` + โค้ดเป็นหลัก

## เอกสารที่อยู่นอกโฟลเดอร์นี้

| เอกสาร | ที่อยู่ |
|---|---|
| API contract (54 path, OpenAPI 3.0) | [`../openapi.yaml`](../openapi.yaml) |
| ตัวอย่าง env / วิธีรัน backend | [`../.env.example`](../.env.example) |
| smoke scripts | [`../scripts/`](../scripts/) |
| เอกสาร frontend | `../../central-api-frontend/README.md`, `../../central-api-frontend/docs/` |

## กติกาการอัปเดตเอกสาร

1. **จบงานแต่ละรอบ** → อัปเดต `WORK_PLAN.md` (เพิ่มหัวข้อ "รอบที่ N" + ติ๊กงานที่เสร็จ)
2. **เปลี่ยน flow / เพิ่ม module / เปลี่ยนสิทธิ์** → อัปเดต `PROCESS_FLOW.md` §ที่เกี่ยวข้อง + [`../openapi.yaml`](../openapi.yaml)
3. **ตัดสินใจอะไรใหม่** (เช่น เลือก endpoint แบบไหน) → บันทึกใน `WORK_PLAN.md` §6 พร้อมเหตุผล
4. เอกสารเป็นภาษาไทย ใช้คำเทคนิคอังกฤษได้ตามสะดวก
5. commit เอกสารพร้อมโค้ดในรอบเดียวกัน (ไม่ได้แยก repo อีกแล้ว)
