# WORK_PLAN — ERP Central API (สถานะงาน + แผนงานต่อไป)

**อัปเดตล่าสุด:** 2026-11-02 (รอบที่ 2)
**ขอบเขต:** repo `rust-backend/` (Rust + Axum + SeaORM + PostgreSQL) และ repo `central-api-frontend/` (React 19 + Vite + antd 6)
**ที่อยู่เอกสาร:** `rust-backend/docs/` — path ของ backend ในเอกสารนี้อ้างจาก root ของ `rust-backend/`

---

## 1. บทสรุป (TL;DR)

รอบนี้แก้ **integration blockers** ฝั่ง backend และ **UI ที่ error/พัง** ฝั่ง frontend จนทั้งสองโปรเจกต์ build ผ่านและ test ผ่านทั้งหมด:

| ตรวจสอบ | ก่อน | หลัง |
|---|---|---|
| `cargo check --workspace` | ผ่าน (แต่ inventory v1 ไม่มี) | ✅ **0 error** |
| `cargo test --workspace` | 66 passed | ✅ **67 passed / 0 failed** |
| `npx tsc -b` (frontend) | ❌ **24 error** | ✅ **0 error** |
| `npm run build` (frontend) | ❌ ไม่ผ่าน | ✅ **built in 78s** (dist 1.23 MB) |

**ยังไม่ปิด:** HRM REST (20 stub), auth middleware, หน้า frontend ที่ยังว่าง 4 หน้า, Stock Issue (Outbound) → รายละเอียดใน §5

> **รอบที่ 2 (ต่อจากรอบแรก):** purchase repository เขียนจริงครบ 12 method, GR → ตัดสต็อกจริง + อัปเดต PO, หน้า Inbound/PR/PO/GR ต่อ API จริงแล้ว, แก้ table name ใน migration ที่ไม่ตรงกับ entity (bug ที่ทำให้ทุก query พังเมื่อมี DB จริง) — ดู §2.3

---

## 2. รอบนี้ทำอะไรไปแล้ว

### 2.1 Backend (`rust-backend/`)

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| B1 | **สร้าง Inventory v1 API ใหม่ทั้งชุด** (frontend เรียกอยู่แต่ backend ไม่มีโค้ดเลย) | `src/modules/inventory/src/application/stock_service.rs` (ใหม่, 589 บรรทัด)<br>`src/modules/inventory/src/presentation/rest/stock_handler.rs` (ใหม่, 211)<br>`src/modules/inventory/src/infrastructure/db/stock.rs` (ใหม่, 105) | 5 endpoint: `GET /api/v1/inventory`, `/balance`, `/transactions`, `POST /adjust`, `/transfer` |
| B2 | **DB transaction + row lock + idempotency จริง** | `stock_service.rs` | ทุก write อยู่ใน `db.begin()`; ล็อกด้วย `SELECT … FOR UPDATE` (`lock_exclusive`), transfer ล็อกตามลำดับ `warehouse_id` กัน deadlock; `X-Idempotency-Key` เก็บใน `inventory_transactions.idempotency_key` แล้ว replay คืนค่าเดิมไม่บวกซ้ำ |
| B3 | **แก้ route syntax ที่ทำให้ `/:id` ไม่ match** | `inventory`, `job_order`, `data_center` → `presentation/rest/handler.rs` | เปลี่ยน `"/{id}"` → `"/:id"` (axum 0.7) — เดิม `PUT/DELETE /:id` ของ 3 โมดูลนี้เรียกไม่ติดเลย |
| B4 | **mount transfer module** | `src/main.rs` | `.nest("/api/v1/transfers", …)` + เพิ่ม `transfer` เป็น dependency ใน `src/Cargo.toml` (เดิม module ครบแต่ไม่ถูก compile เข้า binary ด้วยซ้ำ) |
| B5 | **`GET /api/auth/me`** | `src/main.rs` | ถอด Bearer token → คืน `{username, role, modules}` (frontend เรียก endpoint นี้มานานแล้ว) |
| B6 | **login คืน role/modules** | `src/main.rs` | `LoginResponse` เพิ่ม `username`, `role`, `modules` |
| B7 | **เปิดใช้ `with-rust_decimal`** | `src/modules/inventory/Cargo.toml` | จำเป็นเพราะตาราง `inventory_levels/inventory_transactions` ใช้คอลัมน์ `decimal` |
| B8 | **regression test กัน route พังซ้ำ** | `stock_handler.rs` (`v1_route_table_builds`) | axum panic ทันทีถ้า path syntax ผิด → test นี้จับได้โดยไม่ต้องมี DB |
| B9 | **smoke test script** | `scripts/smoke_inventory.sh` (ใหม่, รันได้) | ไล่ health → login → me → สร้าง warehouse/SKU → adjust (+100) → replay idempotency key → transfer → อ่าน balance/ledger → ต้อง rejected ตอนติดลบ (409) |

### 2.2 Frontend (`central-api-frontend/`)

| # | อาการที่เจอ | การแก้ |
|---|---|---|
| F1 | **Dashboard พังเงียบ**: เรียก `api.getSystemOverview()` ซึ่งไม่มีอยู่จริง → ถูก catch ทิ้ง ขึ้น 0 ตลอด | เปลี่ยนเป็น `api.get<SystemOverview>('/api/reports/system-overview')` |
| F2 | **หน้า Outbound พังทั้งหน้า** (ขาว): ใช้ `RefreshCw`, `Plus`, `FileText` โดยไม่ import | เพิ่ม import จาก `lucide-react` + ลบ import ที่ไม่ใช้ 5 ตัว |
| F3 | **ปุ่ม/ฟิลด์ SKU ใน AdjustStock ใช้งานไม่ได้จริง**: เป็น `Input` ข้อความอิสระ แต่ API ต้องการ `sku_id` (UUID) | เปลี่ยนเป็น `Select` ที่ดึงจาก `useSKU()` (แสดง `sku_code - name`, ค้นหาได้) |
| F4 | **ปรับลดสต็อกไม่ได้**: `parser` ของ InputNumber ตัดเครื่องหมาย `-` ทิ้ง (`replace(/^[+-]/,'')`) | เอาการตัด sign ออก → ใส่ค่าติดลบได้ตามที่ label บอก ("จำนวนที่ปรับ (+/-)") |
| F5 | **`role` หลัง login เป็น `undefined`** (TS error + เมนู/สิทธิ์ผิด) | เพิ่ม `role/username/modules` ใน `AuthResponse` + เก็บลง `localStorage` (`user_role`, `username`, `user_modules`) |
| F6 | **purchase เรียก path ที่ backend ไม่มี** (`/api/v1/purchase-requisitions` ฯลฯ) | แก้เป็น `/api/v1/purchase/requisitions|orders|receipts` (ตรงกับ route จริง 12 เส้น) |
| F7 | **`getById` คืน `undefined`**: service ประกาศ type เป็น envelope `{sku}` แต่ backend คืน object เปล่า | แก้ `skuService/warehouseService/supplierService.getById` คืน entity ตรง ๆ + ปรับ hook 3 ตัว |
| F8 | **ตาราง "หน่วย" ไม่มีในใบ PO/GR** (ค่า `unit` ถูกเก็บแต่ไม่แสดง/แก้ไม่ได้) | เพิ่มคอลัมน์หน่วย (Select ใน PO, read-only label ใน GR) |
| F9 | **ข้อมูล mock ทำให้เข้าใจผิดว่าทำงานจริง** | ใส่ `Alert` เตือนบนหน้า Inbound / Outbound ว่าเป็นข้อมูลตัวอย่างและยังไม่ต่อ API |
| F10 | **build ไม่ผ่าน** (19 unused imports + `React` import เกินใน 8 ไฟล์) | ลบ import ที่ไม่ใช้ทั้งหมด → `tsc` 0 error |

---

## 2.3 รอบที่ 2 — purchase + stock integration (ต่อจาก §2.1/§2.2)

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| B10 | **purchase repository เขียนจริงครบ 12 method** (เดิม 12 TODO ที่ `Ok(())` เฉย ๆ = ไม่บันทึกอะไรเลย) | `purchase/src/infrastructure/db/entity.rs` (ใหม่, 6 entity)<br>`purchase/src/infrastructure/db/mod.rs` (เขียนใหม่ 600+ บรรทัด) | header + line items เขียนใน `db.begin()` เดียวกัน; update = update header + replace line items; list ใช้ query เดียวต่อตาราง (ไม่ N+1); unique violation → `RepositoryError::Duplicate` |
| B11 | **เพิ่ม `GRStatus::from_str`** ที่หายไป | `purchase/src/domain/entity.rs` | เดิมมีแต่ `as_str` → map จาก DB ไม่ได้ |
| B12 | **GR → ตัดสต็อกจริง** | `inventory/src/application/stock_service.rs`, `purchase/src/application/service.rs`, `src/main.rs` | `adjust()` รับ `Option<StockReference>`; GR แต่ละบรรทัดเรียก `adjust` ด้วย `reference_type=GOODS_RECEIPT`, `reference_id=gr.id`, idempotency key `<gr_number>:<sku_id>` → กดซ้ำไม่บวกสต็อกซ้ำ |
| B13 | **GR → อัปเดต PO** (received_quantity + status) | `purchase/src/application/service.rs` | บวก `received_quantity` ต่อ SKU แล้วเปลี่ยนสถานะเป็น `PARTIALLY_RECEIVED` / `RECEIVED` + ตั้ง `received_at` |
| B14 | **แก้ table name ใน migration ไม่ตรงกับ entity** 🔴 | `migration/src/m20240101_00000[1-7]*.rs` | migration สร้าง `warehouse`/`sku`/`supplier`/`inventory_level` (เอกพจน์) แต่ entity ประกาศ `warehouses`/`skus`/`suppliers`/`inventory_levels` → **ทุก query จะ fail ด้วย `relation does not exist` ทันทีที่ต่อ DB จริง**; แก้ด้วย `#[iden = "..."]` ระดับ enum |
| B15 | **เพิ่ม integrity constraints ของสต็อก** (P1.5) | `migration/src/m20240102_000001_stock_constraints.rs` (ใหม่) | unique `(sku_id, warehouse_id)` บน `inventory_levels` (กันแถวซ้ำที่ทำให้ row-lock ผิด), unique `idempotency_key` (partial), CHECK `quantity >= 0`, CHECK `quantity <> 0` ของ transaction, index `(sku_id, created_at DESC)` |
| B16 | **seed data** (P0.4) | `scripts/seed_demo.sql` (ใหม่) | 2 คลัง, 5 SKU, 3 supplier, 6 แถว stock — รันซ้ำได้ (`ON CONFLICT DO NOTHING`) |
| B17 | **`.gitignore`** | `.gitignore` (ใหม่) | กัน `target/` 20,147 ไฟล์ไม่ให้ถูก track เพิ่ม (ยังต้อง `git rm -r --cached target` เอง) |

**Frontend (รอบที่ 2)**

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| F11 | **`purchaseService` แก้ให้ตรง contract จริง** | `api/purchaseService.ts` (เขียนใหม่) | เดิมคาด envelope `{pr}`/`{data,total}` และส่ง `items` — backend คืน entity เปล่า/array เปล่า และรับ `line_items`; status เปลี่ยนเป็น `UPPER_SNAKE_CASE` |
| F12 | **`usePurchase` ปรับตาม service** | `hooks/usePurchase.ts` | list คืน array, create/get คืน entity, เพิ่ม `rejectPR`, `approvePR` ส่ง `approver_id` จาก `localStorage` |
| F13 | **`CreatePRDrawer` ต่อ API จริง** | `drawers/CreatePRDrawer.tsx` | เลือก SKU จาก `useSKU()` จริง (เดิมพิมพ์ข้อความอิสระ), เพิ่มคลังสินค้า (`useWarehouse()`), ส่ง `line_items` จริง; ลบช่อง priority/required_date ที่ backend ไม่รองรับ (เดิมทำให้เข้าใจผิดว่าบันทึกได้) |
| F14 | **`CreatePODrawer` ต่อ API จริง** | `drawers/CreatePODrawer.tsx` | supplier จาก `useSupplier()` (ลบ mock 3 ราย), เพิ่มคลังสินค้า, `order_date` = วันนี้, ส่ง `line_items` |
| F15 | **`GoodsReceiptDrawer` ต่อ API จริง** | `drawers/GoodsReceiptDrawer.tsx` | PO dropdown ดึงจาก `/purchase/orders` จริง (ลบ mock PO 2 ใบ), line items มาจาก `po.line_items` + ชื่อ SKU จาก `useSKU()`, คลังจริง, `received_by` = user ที่ login |
| F16 | **หน้า Inbound ใช้ข้อมูลจริง** | `Inbound/Inbound.tsx` (เขียนใหม่) | ลบ mock 3 ชุด + Alert "ข้อมูลตัวอย่าง", 3 แท็บอ่านจาก `usePurchase()`, map ชื่อคลัง/เลข PO, ปุ่มรีเฟรชเรียก API จริง |
| F17 | **หน้า PR list ใช้ drawer จริง** | `Inbound/PurchaseRequisition/PurchaseRequisition.tsx` | เดิมยิง `createPR({items: []})` (payload ผิด + PR ว่างเปล่า) → เปลี่ยนไปเปิด `CreatePRDrawer` + ปุ่มอนุมัติ/ไม่อนุมัติ |
| F18 | **`types/purchase.ts`** | `types/purchase.ts` | เดิมประกาศ type ซ้ำและไม่ตรง backend → re-export จาก `api/purchaseService` เพื่อให้มีแหล่งเดียว |

**ผลตรวจรอบที่ 2**
```bash
cd rust-backend && CARGO_TARGET_DIR=/home/sandboxuser/workspace/target cargo check --workspace   # 0 error
cd central-api-frontend && npx tsc -b && npm run build                                        # 0 error, built in 1m 12s
```

---

## 2.4 รอบที่ 3 — HRM leave REST ครบ 20 route (P1.1)

ก่อนรอบนี้: domain + application พร้อม แต่ **repository ทั้ง 6 ตัวเป็น stub** (`Ok(None)` / `Ok(vec![])` ทุก method) และ **REST ทั้ง 20 route ตอบ `"Not implemented yet"`** → ทั้งโมดูล HRM ไม่เคยบันทึกข้อมูลอะไรลง DB เลย

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| H1 | **SeaORM entity สำหรับตาราง leave 6 ตาราง** | `hrm/src/infrastructure/db/leave_entity.rs` (ใหม่) | `leave_types`, `leave_balances`, `leave_requests`, `leave_approvals`, `approval_chains`, `notifications` (คอลัมน์ `type` เป็น keyword → map ด้วย `column_name`; `read_at/delivered_at/created_at` เป็น `timestamptz` → `DateTime<FixedOffset>`) |
| H2 | **implement repository จริง 6 ตัว (~55 method)** | `hrm/src/infrastructure/db/repository.rs` (เขียนใหม่ 1,000+ บรรทัด) | เดิมทุก method เป็น placeholder; ใหม่ใช้ SeaORM จริงทั้งหมด + `lock_exclusive()` ใน `find_for_update` (ใช้ใน transaction ของ approval) + map unique violation → `Duplicate` |
| H3 | **ลบไฟล์ repository ซ้ำที่ไม่ถูก compile** | `hrm/src/infrastructure/db/leave_repository.rs` (ลบ) | 527 บรรทัดที่ไม่เคยอยู่ใน module tree (dead code ที่ทำให้เข้าใจว่ามี implementation แล้ว) |
| H4 | **application service สำหรับ use case ที่ไม่ใช่ approval** | `hrm/src/application/leave_service.rs` (ใหม่ 700+ บรรทัด) | leave type CRUD (ลบ = soft delete), balance list + auto-create จาก `default_days`, สร้างคำขอลา (ตรวจ notice period / max consecutive / ช่วงวันทับซ้อน / reserve pending days / สร้าง approval rows จาก chain / แจ้งเตือนผู้อนุมัติคนแรก), แก้/ยกเลิกคำขอ, approval history, notifications |
| H5 | **REST handler 20 route** | `hrm/src/presentation/rest/handler.rs` (เขียนใหม่) | map DTO ↔ service ครบ + `AppError` แยก code ตาม domain error (เช่น `OVERLAPPING_LEAVE` 409, `INSUFFICIENT_BALANCE` 409) |
| H6 | 🔴 **แก้ bug: อนุมัติไม่ได้เมื่อยอดคงเหลือถูกจองเต็ม** | `hrm/src/domain/leave_balance.rs`, `hrm/src/application/approval_service.rs` | `approve()` เดิมเรียก `can_deduct()` + `deduct()` ซึ่งเทียบกับ `available_days()` ที่ถูกหัก pending ไปแล้ว → คำขอที่จองเต็มวงเงินจะ **approve ไม่ผ่านเสมอ**; เพิ่ม `consume_pending()` (pending → used โดยไม่เช็คซ้ำ) |
| H7 | **migration constraints ของ HRM** | `migration/src/m20240102_000002_hrm_constraints.rs` (ใหม่) | unique `(employee, leave_type, year)` ของ balance, unique `(request, level)` + `(request, approver)` ของ approval, unique `(employee, leave_type, level)` ของ chain + index ที่ใช้บ่อย |
| H8 | **identity ชั่วคราว** | `handler.rs` | ยังไม่มี auth middleware → resolve จาก header `X-Employee-Id` → query `?employee_id=`/`?approver_id=` → fallback พนักงาน active คนแรก |
| H9 | **seed + smoke script** | `scripts/seed_demo.sql`, `scripts/smoke_hrm.sh` (ใหม่) | seed 3 พนักงาน / 4 leave type / approval chain 2 ระดับ / balance ปีนี้; smoke ไล่ 8 ขั้นจนถึง approve 2 ระดับ + ตรวจ pending→used + notification |

---

## 2.5 รอบที่ 4 — Auth middleware (P1.2) + JWT_SECRET บังคับ (P1.4)

ก่อนรอบนี้: **ทุก endpoint เปิดสาธารณะ** (ไม่มี middleware เลย) และ secret fallback เป็น `dev_secret_key`

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| A1 | **middleware `require_auth`** | `src/auth.rs` (ใหม่ ~380 บรรทัด) | ตรวจ Bearer token → ใส่ `AuthUser(Claims)` + `common::RequestUser` ลง request extensions; public เฉพาะ `/health`, `/api`, `/api/auth/login`, OPTIONS; error แยก `TOKEN_EXPIRED` / `INVALID_TOKEN` |
| A2 | **middleware `require_module` (role guard)** | `src/auth.rs` | map path → module (`/api/v1/purchase`→`purchase`, `/api/modules/hrm`→`hrm`, …); admin ผ่านหมด; `readonly` อ่านได้ทุก module แต่เขียนไม่ได้; role อื่นต้องมี module ใน token |
| A3 | **แยก public / protected router** | `src/main.rs` | `protected_routes.layer(require_module).layer(from_fn_with_state(require_auth))` — เลเยอร์ที่ใส่ทีหลังรันก่อน ดังนั้น auth ทำงานก่อน guard |
| A4 | **ผูก login กับ employee** | `src/main.rs`, `src/auth.rs` | Claims เพิ่ม `employee_id` (optional, `serde(default)`); ตอน login หา employee จาก `employee_number` → email → email local-part |
| A5 | **HRM ใช้ identity จาก token** | `hrm/.../rest/handler.rs`, `common/src/auth_context.rs` (ใหม่) | เลิกใช้ "พนักงาน active คนแรก" (ช่องโหว่สวมรอย); employee มาจาก token, `admin` เท่านั้นที่ override ด้วย `X-Employee-Id` / query param ได้ |
| A6 | **JWT_SECRET บังคับ** | `validate_jwt_secret` ใน `src/main.rs` | ปฏิเสธ start ถ้า secret ว่าง / < 32 ตัว / เป็น placeholder (`dev_secret_key`, `change-me`, …) + `docker-compose.yml` บังคับ `${JWT_SECRET:?…}` + `.env.example` |
| A7 | **ซ่อม CORS/Compose ที่จะพังเมื่อใช้ token** | `src/config.rs`, `docker-compose.yml` | allowed headers เพิ่ม `X-Employee-Id`, `X-Request-Time` (frontend ส่งอยู่แล้วแต่ preflight เคย block) และแก้ `DATABASE_URL` ที่ชี้ port 5434 (host) แทน 5432 (ใน network) |
| A8 | **ปรับ smoke script + frontend** | `scripts/smoke_{inventory,hrm}.sh`, `api/axiosInstance.ts`, `LoginForm.tsx` | script แนบ token ทุก call (และ login ก่อนเริ่ม), frontend เก็บ `employee_id` ลง localStorage ตอน login + ล้างตอน logout |

**ผลตรวจรอบที่ 4**
```bash
cargo check --workspace --all-targets    # 0 error
cargo test --bin central-api auth::      # 6 passed
npx tsc -b                               # 0 error (frontend)
```

> ⚠️ **ผลกระทบ**: ต้อง export `JWT_SECRET` ก่อนรัน backend ทุกครั้ง ไม่งั้น start ไม่ขึ้น
> ```bash
> export JWT_SECRET=$(openssl rand -hex 32)
> ```

---

## 2.6 รอบที่ 5 — Users table (P1.3) + หน้า HRM (P2.4)

### P1.3 — เลิก hardcode credential
| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| U1 | ตาราง `users` (username unique, password_hash, role, modules jsonb, employee_id, is_active, last_login_at) | `migration/src/m20240103_000001_create_users_table.rs` (ใหม่) | แทน match `("admin","admin123") => …` ที่อยู่ใน `main.rs` |
| U2 | PBKDF2-HMAC-SHA256 (210k รอบ, salt 16 byte) + constant-time compare | `common/src/password.rs` (ใหม่) | sandbox ไม่มี crate `bcrypt`/`argon2` ใน registry → ใช้ `ring` (ตัวเดียวกับ jsonwebtoken) + `subtle` |
| U3 | entity + query `users` | `src/users.rs` (ใหม่) | `find_active_by_username`, `touch_last_login`, `create_user` |
| U4 | `login` อ่านจาก DB + verify hash + ใส่ `employee_id` จาก user row | `src/main.rs` | error เดิม (401) เมื่อ user ไม่มี/ปิดใช้งาน/รหัสผิด |
| U5 | CLI สำหรับสร้าง hash | `src/bin/hash_password.rs` (ใหม่) | `cargo run --bin hash-password -- 'MyPassword'` (`--allow-weak` สำหรับ seed) |
| U6 | seed user 5 บัญชี + ผูก `hrm_mgr` → EMP-003 | `scripts/seed_demo.sql` | hash ถูกตรวจแล้วว่าตรงกับรหัสเดิม (`admin123`, `inv123`, …) |
| U7 | smoke script ตรวจ auth/authz | `scripts/smoke_auth.sh` (ใหม่) | public/401/รหัสผิด/403 ตาม module/readonly อ่านได้แต่เขียนไม่ได้/admin override |

### P2.4 — หน้า HRM
| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| H10 | service ครอบ 21 endpoint (เพิ่ม `GET /employees`) | `src/api/hrmService.ts` (ใหม่) | types ตรงกับ DTO ฝั่ง Rust |
| H11 | hook จัดการ state + error แยกกรณี 403 | `src/hooks/useLeave.ts` (ใหม่) | `forbidden` flag → แสดงคำอธิบายว่าไม่มีสิทธิ์/ไม่ผูก employee |
| H12 | หน้า HRM 5 แท็บ + การ์ดสรุป + modal ไม่อนุมัติ | `src/components/Hrm/Hrm.tsx` (ใหม่) | ยอดวันลา / คำขอของฉัน (ยกเลิกได้) / รออนุมัติ (อนุมัติ-ไม่อนุมัติ) / ประวัติ / แจ้งเตือน (อ่านแล้ว/อ่านทั้งหมด) |
| H13 | drawer ยื่นคำขอลา | `src/components/Hrm/drawers/CreateLeaveDrawer.tsx` (ใหม่) | เลือกประเภทลา → แสดง notice period/เพดานวัน/จำนวนระดับอนุมัติ, คำนวณวันทำการอัตโนมัติ, เลือกผู้อนุมัติเมื่อยังไม่มี chain |
| H14 | เปิด route `/hrm` | `App.tsx` | แทน placeholder |
| H15 | `GET /api/modules/hrm/employees` | `hrm/.../rest/handler.rs` | ให้ UI เลือกผู้อนุมัติ/แสดงชื่อได้ |

**ผลตรวจรอบที่ 5**
```bash
cargo check --workspace --all-targets   # 0 error
cargo test -p common                    # 4 passed (hash/verify/wrong/malformed/short)
npx tsc -b                              # 0 error
npm run build                           # ✓ built in 1m 10s
```

---

## 2.7 รอบที่ 6 — JobOrder + DataCenter + งานเก็บกวาด (P2.2, P2.3, P3)

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| J1 | **หน้า JobOrder** | `components/JobOrder/JobOrder.tsx`, `api/jobOrderService.ts`, `hooks/useJobOrders.ts` | list / create / delete + นับตามสถานะ + แปลง priority 0-3 เป็นป้ายภาษาไทย |
| J2 | **หน้า DataCenter** | `components/DataCenter/DataCenter.tsx`, `api/dataCenterService.ts`, `hooks/useDataCenters.ts` | list / create / delete + การ์ดสรุปความจุ/การใช้งาน + progress bar |
| J3 | route รับ path ทั้งมี/ไม่มี trailing slash | `job_order/.../handler.rs`, `data_center/.../handler.rs` | เดิมลงทะเบียนเฉพาะ `"/"` → `/api/modules/job-orders` (ไม่มี `/`) ตอบ 404 |
| J4 | **code-split frontend** | `App.tsx` | `React.lazy` + `Suspense` ต่อหน้า → entry bundle เหลือ ~69 KB (เดิม 1.23 MB ก้อนเดียว), build 21s (เดิม 70s) |
| J5 | **`openapi.yaml` เขียนใหม่** | `openapi.yaml` | 53 path / 38 schema ตรงกับโค้ดจริง + auth/authorization/error codes (เดิม 5 path) |
| J6 | **untrack `target/`** | `.gitignore`, git index | `git rm -r --cached target` → repo เหลือ 210 ไฟล์ที่ track (เดิม 20,357) |
| J7 | **untrack `.env`** 🔴 | git index | `.env` ถูก commit ไปแล้วใน `70cb6985` (มี `JWT_SECRET` + รหัส DB) → `git rm --cached .env`; **ควร rotate secret** |
| J8 | ลบ dead code ที่ไม่เคยถูก compile | `hrm/src/tests/`, `common/src/{error,types}.rs` | ไม่ได้อยู่ใน module tree มาก่อน |

**ผลตรวจรอบที่ 6**
```bash
cargo check --workspace --all-targets   # 0 error
cargo test -p common                    # 4 passed
npx tsc -b                              # 0 error
npm run build                           # ✓ built in 21.84s (entry 69 KB + chunk ต่อหน้า)
yaml-rust2 parse openapi.yaml           # OK (1 document)
```

---

## 2.8 รอบที่ 7 — Stock Issue endpoint (P2.5) + เอกสาร Flow

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| I1 | **`POST /api/v1/inventory/issue`** | `inventory/.../application/stock_service.rs`, `.../rest/stock_handler.rs` | `IssueRequest` (quantity เป็นบวกเสมอ + reference_type/id/number), `StockReference::issue()` → `transaction_type="Issue"`, prefix `ISS`; ภายในเรียก `adjust()` ด้วย delta ติดลบ จึงได้ row lock + idempotency + guard สต็อกติดลบเหมือนเดิม |
| I2 | **หน้า Outbound ใช้ข้อมูลจริง** | `components/Inventory/Outbound/Outbound.tsx` (เขียนใหม่) | ลบ mock 3 ชุด + Alert; ตารางอ่าน ledger `transaction_type=Issue` (มี pagination จาก server), modal เบิกจ่ายมี SKU/คลัง/จำนวน/เหตุผล/เอกสารอ้างอิง, การ์ดสรุป เบิกวันนี้/รวม/ทั้งหมด |
| I3 | เพิ่ม `Issue` / `GoodsReceipt` ใน union type ฝั่ง FE | `api/inventoryService.ts`, `types/inventory.ts` | กัน type ไม่ตรงกับ ledger จริง |
| I4 | `openapi.yaml` เพิ่ม `/inventory/issue` | `openapi.yaml` | 54 path |
| I5 | **เอกสาร Flow/Process** | `PROCESS_FLOW.md` (ใหม่, ~720 บรรทัด) | ภาพรวมสถาปัตยกรรม, anatomy ของ 1 request, flow ของ auth/master data/inventory/purchase/HRM, playbook "เริ่มงานแต่ละส่วนยังไง", ตาราง endpoint ↔ ไฟล์ ↔ ตาราง DB, กับดักที่เจอมาแล้ว |

**ผลตรวจรอบที่ 7**
```bash
cargo check --workspace --all-targets   # 0 error
npx tsc -b                              # 0 error
npm run build                           # ✓ built in 22.20s
```

---

## 2.9 รอบที่ 8 — Clean UI pass (AntD เป็นหลัก)

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| UI1 | **ธีมเดียวจบ (token-driven)** | `src/styles/theme.ts` | `appTheme` light + เพิ่ม `darkAppTheme` (สลับได้บรรทัดเดียว), ตั้ง radius/spacing/control height/ตาราง/การ์ด/เมนู/แท็บ ให้ตรงกันทั้งระบบ, ปิด shadow ปุ่ม |
| UI2 | **Layout ล้วน AntD** | `src/layout/AppLayout.tsx` | `Layout`+`Menu`+`Dropdown`+`Avatar`, เมนูกรองตาม module ใน token, ลบ `AppLayout.css` (229 บรรทัด) |
| UI3 | **PageHeader กลาง** | `src/components/shared/PageHeader.tsx` (ใหม่) | แทน `.page-header` + `.gradient-text` ที่กระจายอยู่ 7 หน้า รองรับ `level`/`noDivider` |
| UI4 | **ลบ CSS ที่ซ้ำกับ AntD** | ลบ `AppLayout.css`, `Dashboard.css`, `Metric.css`, `InventoryList.css`, `InventoryForm.css` | รวม −658 บรรทัด, ไม่มี `!important` override ธีมอีก |
| UI5 | **ไอคอนชุดเดียว** | ทั้งโปรเจกต์ | `lucide-react` → `@ant-design/icons` (30 ไอคอน) รวมหน้า Login |
| UI6 | **หน้า Inventory ไม่ซ้อน Card** | `components/Inventory/Inventory.tsx` | Tabs ตรง ๆ, แท็บย่อยใช้หัวข้อระดับ section, ยอดคงเหลือเป็นแท็บแรก |
| UI7 | **มาตรฐาน Drawer** | 6 drawer | ความกว้าง 480 (ฟอร์มสั้น) / 640 (กลาง) / 800 (ตาราง) |
| UI8 | โครงหน้า Dashboard ใหม่ | `Dashboard.tsx`, `Metric.tsx` | PageHeader + Statistic + Progress + Descriptions (ไม่มี gradient/glow) |

**ผลตรวจรอบที่ 8**
```bash
npx tsc -b        # 0 error
npx oxlint src    # 0 warning
npm run build     # ✓ built in 16.6s · CSS 12.7 kB → 4.6 kB
```

> CSS ที่เหลือทั้งโปรเจกต์ 375 บรรทัด (global 48 + Login module 327)

---

## 2.10 รอบที่ 9 — เก็บงานค้างในโค้ด (bug + tech debt)

| # | อาการ | การแก้ |
|---|---|---|
| F1 | **เลขเอกสาร PR/PO/GR ชนกัน → 500** (ใช้ `rand() % 10000`) | ตาราง `document_sequences` (migration `m20240103_000002`) + `next_document_number()` ด้วย `INSERT … ON CONFLICT DO UPDATE … RETURNING` → เลขรันต่อวันแบบ atomic, รูปแบบ `PR-YYYYMMDD-0001` |
| F2 | **Notification เขียนนอก transaction ของการอนุมัติ** → commit ล้มแล้วเหลือ notification ลอย | เพิ่ม `NotificationRepository::save_in_tx()` ใช้ทั้ง approve / reject / แจ้งผู้อนุมัติถัดไป |
| F3 | **`inventory_levels` ไม่มี FK** → ลบ SKU/คลังแล้วเหลือแถวกำพร้า | migration `m20240103_000003`: ลบแถวกำพร้าเดิม + FK `ON DELETE RESTRICT` + index `warehouse_id` |
| F4 | **`SERVER_HOST` ไม่มีผล** (`main.rs` hard-code `0.0.0.0`) | ใช้ `config.server.host` + log URL ที่ bind จริง |
| F5 | **Filter ที่ API รับมาแล้วทิ้ง** (`?status=`, `?supplier_id=`, `?warehouse_id=`) | ส่งต่อไป service/repository จริง (`list_pos`, `list_grs`) |
| F6 | **ปุ่ม "แก้ไข" บนตารางสต็อกเป็นทางตัน** (`console.log` + toast "กำลังพัฒนา") และไอคอนซ้ำกัน 2 ปุ่ม | ลบปุ่ม (แถวสต็อกต้องแก้ผ่าน adjust/issue/transfer) + เปลี่ยนไอคอนเป็น `SlidersOutlined` |
| F7 | **log ทุก request ทุก environment** | `axiosInstance` log เฉพาะ `import.meta.env.DEV` |
| F8 | **warning 59 จุด** (unused import / dead code) + **77 clippy warning** | เก็บจนเหลือ 0 (ลบ dead code, `cargo clippy --fix`, `clippy.toml` + allow พร้อมเหตุผล) |
| F9 | ไม่มี CI | `.github/workflows/ci.yml` ทั้งสอง repo — backend: fmt/clippy `-D warnings`/check/test + job ยก PostgreSQL 16 รัน migration & smoke 3 ตัว; frontend: tsc/oxlint/build |
| F10 | โค้ดไม่ผ่าน rustfmt | `cargo fmt --all` ทั้ง workspace (ตรวจ clippy/build/test ยังผ่าน 74 tests) |

**ผลตรวจรอบที่ 9**
```bash
cargo fmt --all -- --check     # clean
cargo clippy -D warnings       # 0 warning
cargo test --workspace         # 74 passed
npx tsc -b / npx oxlint src    # 0 error / 0 warning
```

---

## 2.11 รอบที่ 10 — ปิดวงจร Job Order

ก่อนรอบนี้ Job Order ทำได้แค่ create / get / list / delete — `change_status()` มีใน domain
(พร้อม unit test) แต่ **ไม่มี endpoint ไหนเรียก** → งานทุกใบค้างที่ `pending` ตลอด

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| JO1 | **application service** | `job_order/src/application/service.rs` (ใหม่) | `list(status)` / `get` / `create` / `update` / `change_status` / `delete` — handler เลิกแตะ repository ตรง (ตรง pattern module อื่น) |
| JO2 | **`PUT /:id/status`** | `presentation/rest/handler.rs` | เปลี่ยนสถานะตาม state machine ของ domain; สถานะไม่รู้จัก → 400, กระโดดข้าม → 409 `INVALID_STATUS_TRANSITION` |
| JO3 | **`PUT /:id`** (แก้รายละเอียด) | handler + `domain::JobOrder::update_details()` | แก้ title / description / priority ได้เฉพาะใบที่ `pending` หรือ `in_progress` |
| JO4 | **`description` ใช้งานได้จริง** | entity/DTO/UI | เดิมมีคอลัมน์แต่ไม่มีทางกรอก; เพิ่มใน create/update + แสดงใต้หัวข้องาน |
| JO5 | **`?status=` filter + เรียงใหม่→เก่า** | repository/service/handler | ตรวจสถานะผิด → 400 พร้อมข้อความบอกค่าที่ใช้ได้ |
| JO6 | **กันเลขที่ซ้ำที่ service** | `find_by_order_number()` | ก่อนหน้านี้ชนที่ DB แล้วได้ 500; ตอนนี้ 400 พร้อมข้อความชัด |
| JO7 | **error mapping ที่มีความหมาย** | handler `HandlerError` | 400 `INVALID_TITLE` / 400 `VALIDATION_ERROR` / 404 `NOT_FOUND` / 409 `INVALID_STATUS_TRANSITION` |
| JO8 | **UI วงจรงาน** | `components/JobOrder/JobOrder.tsx` (เขียนใหม่) | ปุ่ม ▶ เริ่มงาน / ✓ ปิดงาน / ⛔ ยกเลิก แสดงตาม `ALLOWED_TRANSITIONS`, modal แก้ไข, ช่องรายละเอียด, การ์ดนับ 4 สถานะ, ตัวกรองสถานะ |
| JO9 | **เอกสาร** | `docs/PROCESS_FLOW.md` §10, `openapi.yaml` | flow + state machine + ตาราง error; OpenAPI เพิ่ม `PUT /:id` และ `PUT /:id/status` (57 path) |

**ผลตรวจรอบที่ 10**
```bash
cargo fmt --all -- --check   # clean
cargo clippy -D warnings     # 0 warning
cargo test --workspace       # 74 passed
npx tsc -b · oxlint · build  # 0 error / 0 warning / build ผ่าน
```

**ยังค้างของ Job Order** (บันทึกไว้ใน PROCESS_FLOW §10.1)
- `assignee_id` / `due_date` — ยังไม่มีผู้รับผิดชอบ/กำหนดเสร็จ
- ตัดสต็อกต่อใบงาน (endpoint `/inventory/issue` รองรับ reference แล้ว แต่ยังไม่เรียกจาก job order)
- pagination ฝั่ง server

---

## 2.12 รอบที่ 11 — Job Order ตัดสต็อกได้จริง (เบิกอะไหล่)

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| M1 | **`stock_service::issue_batch()`** | `inventory/.../stock_service.rs` | เบิกหลาย SKU จากคลังเดียวใน **ธุรกรรมเดียว**: validate ทั้งหมด → lock `inventory_levels` เรียงตาม `sku_id` (กัน deadlock) → ตรวจว่าพอทุกบรรทัด → เขียน ledger ทุกบรรทัด → commit; ถ้าขาดแม้บรรทัดเดียว **ไม่ตัดอะไรเลย** + รองรับ `X-Idempotency-Key` (replay) |
| M2 | **`list_issues_by_reference()`** | เดียวกัน | อ่านรายการเบิกที่อ้างเอกสารเดียวกัน (เช่น ใบสั่งงานหนึ่งใบ) จาก ledger |
| M3 | **`JobOrderService::issue_materials / list_materials`** | `job_order/.../application/service.rs` | ผูก `inventory` crate เข้า job_order; ตรวจสถานะใบงานก่อนเบิก (จบ/ยกเลิก → 400); ส่ง reference `JOB_ORDER` + เลขใบงานลง ledger |
| M4 | **2 endpoint ใหม่** | `job_order/.../rest/handler.rs` | `POST /:id/issues` (201 + ยอดคงเหลือหลังตัด), `GET /:id/issues` (ประวัติ) |
| M5 | **UI drawer เบิกอะไหล่** | `components/JobOrder/drawers/IssueMaterialDrawer.tsx` (ใหม่) | เลือกคลัง + หลายบรรทัด (กัน SKU ซ้ำ), เหตุผล/หมายเหตุ, แสดง "อะไหล่ที่เบิกไปแล้ว" จาก ledger, แจ้งยอดคงเหลือหลังตัด |
| M6 | **ปุ่มในตารางใบงาน** | `components/JobOrder/JobOrder.tsx` | ปุ่ม 🛒 เบิกอะไหล่ เฉพาะใบ `pending` / `in_progress` |

**ผลตรวจรอบที่ 11**
```bash
cargo fmt --all -- --check   # clean
cargo clippy -D warnings     # 0 warning
cargo test --workspace       # 74 passed
npx tsc -b · oxlint · build  # 0 error / 0 warning / build ผ่าน
```

---

## 2.13 รอบที่ 12 — ผู้รับผิดชอบ/กำหนดเสร็จ + คืนอะไหล่

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| N1 | **`assignee_id` + `due_date`** | migration `m20240103_000004_job_order_assignment` | เพิ่มคอลัมน์ + FK `employees` (`ON DELETE SET NULL`) + index; ใบงานเดิมไม่เสียหาย (`ADD COLUMN IF NOT EXISTS`) |
| N2 | **domain บังคับกติกา** | `job_order/.../domain/entity.rs` | `update_details()` รับ assignee/due date; ตั้งกำหนดเสร็จย้อนหลัง → `DomainError::Validation` |
| N3 | **เติมชื่อผู้รับผิดชอบใน response** | `infrastructure/{repository,db/employee}.rs` | อ่าน `employees` แบบ read-only + `employee_names()` (query ครั้งเดียวต่อชุด ไม่ N+1) |
| N4 | **`GET /:id/employees`** | handler | รายชื่อพนักงาน active สำหรับ dropdown (employee_number + ชื่อ) |
| N5 | **`stock_service::return_batch()`** | `inventory/.../stock_service.rs` | คืนของในธุรกรรมเดียว, `transaction_type=Return`, ตรวจ **คืนเกินยอดที่เบิก** จาก ledger ของเอกสารอ้างอิง |
| N6 | **`POST /:id/returns`** | `job_order` service+handler | คืนอะไหล่ต่อใบงาน (ใบ cancelled คืนไม่ได้); ประวัติ `GET /:id/issues` คืนทั้ง Issue และ Return พร้อม `transaction_type` |
| N7 | **UI** | `components/JobOrder/*` | ฟอร์มสร้าง/แก้ไขมีผู้รับผิดชอบ + กำหนดเสร็จ, คอลัมน์ใหม่ + ป้าย "เลยกำหนด", ปุ่ม ↩ คืนอะไหล่, drawer รองรับ 2 โหมด (เบิก/คืน) และประวัติแสดง +/- พร้อมป้ายประเภท |
| N8 | **เอกสาร** | `docs/PROCESS_FLOW.md` §10.1, `openapi.yaml` | flow คืนอะไหล่ + ตารางกติกา assignee/due date; OpenAPI เพิ่ม `/:id/returns`, `/employees`, field ใหม่ |

**ผลตรวจรอบที่ 12**
```bash
cargo fmt --all -- --check   # clean
cargo clippy -D warnings     # 0 warning
cargo test --workspace       # 74 passed
npx tsc -b · oxlint · build  # 0 error / 0 warning / build ผ่าน
```

---

## 2.14 รอบที่ 13 — Pagination ให้ทุก list endpoint

ก่อนรอบนี้: `warehouse/sku/supplier` และ `inventory` แบ่งหน้าอยู่แล้ว แต่
`purchase` (PR/PO/GR), `job orders`, `data centers`, `transfers`,
`HRM leave requests`, `HRM notifications` คืนรายการ **ทั้งหมด** ทุกครั้ง
(เสี่ยงช้าทันทีที่ข้อมูลโต) และ `transfers` มีบั๊ก: คำนวณ page แล้วแต่ **ไม่ตัดข้อมูลจริง**

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| P1 | **`common::pagination`** | `src/common/src/pagination.rs` (ใหม่) | `PageQuery` (`?page&page_size`), `Pagination` (clamp 1..100, default 20, `offset/limit`), `Page<T>` envelope `{data,total,page,page_size,total_pages}` + `map()` + unit test 3 ตัว |
| P2 | **purchase** | trait + repo + service + handler | `find_prs/find_pos/find_grs` รับ `(offset, limit)` และคืน `(rows, total)` (นับด้วย `PaginatorTrait::count`); response เป็น `Page<T>` |
| P3 | **job orders** | repo + service + handler | `list(status, offset, limit)` → `Page<JobOrderResponse>` (ยังเติม `assignee_name`) |
| P4 | **data centers** | repo + handler | `list(offset, limit)` → `Page<DataCenterResponse>` |
| P5 | **transfers** | service | 🔴 แก้บั๊ก: เดิมคืนรายการทั้งหมดโดยไม่ skip/take → ตัดข้อมูลตาม page จริง |
| P6 | **HRM** | trait + repo + service + handler | เพิ่ม `find_by_employee_paged`, `find_by_recipient_paged` → `Page<LeaveRequestResponse>` / `Page<NotificationResponse>` |
| P7 | **frontend** | `api/*Service.ts`, hooks, 3 หน้า | service คืน `Page<T>`; `useJobOrders`/`useDataCenters`/`useLeave`/`usePurchase` เก็บ `data/total/page`; ตารางผูก pagination ฝั่ง server + `showTotal` |
| P8 | **เอกสาร** | `docs/PROCESS_FLOW.md` §4/§7/§8, `openapi.yaml` | อธิบาย envelope กลาง + เพิ่ม `PageMeta` schema และแก้ list ทั้ง 7 เส้นเป็น paginated |

**ผลตรวจรอบที่ 13**
```bash
cargo fmt --all -- --check   # clean
cargo clippy -D warnings     # 0 warning
cargo test --workspace       # 77 passed (+3 pagination tests)
npx tsc -b · oxlint · build  # 0 error / 0 warning / build ผ่าน
```

> **breaking change**: response ของ list เปลี่ยนจาก array → `{data,total,...}`
> (frontend ทั้งหมดอัปเดตตามแล้ว)

## 2.15 รอบที่ 14 — Permission: ปิดรูรั่ว module guard + หน้าจัดการผู้ใช้/สิทธิ์

ก่อนรอบนี้: API guard ทำงานเป็นส่วนใหญ่ แต่ **`/api/modules/inventory` ไม่ถูกแมป**
ใน `module_for_path()` → ผู้ใช้ที่ไม่มี module ไหนเลยก็ POST/DELETE ข้อมูลได้
และไม่มีทางจัดการสิทธิ์ผู้ใช้เลย (ต้อง `UPDATE users SET modules` ใน psql)
ฝั่ง UI ซ่อนแค่เมนู — พิมพ์ URL ตรงก็เข้าหน้านั้นได้ และ `readonly` ยังเห็นปุ่มเขียนครบ

| # | งาน | ไฟล์ | รายละเอียด |
|---|---|---|---|
| PM1 | **ปิดรูรั่ว legacy inventory** | `src/auth.rs` | `/api/modules/inventory` (+`/api/v1/inventory`) → module `inventory`; เพิ่ม unit test `test_legacy_inventory_path_is_guarded` |
| PM2 | **guard พิเศษ `_users`** | `src/auth.rs` | `/api/users/*` → admin เท่านั้น (`403 MODULE_ACCESS_DENIED`), outside admin ไม่ผ่านแม้มี module อื่น |
| PM3 | **module crate `users`** | `src/modules/users/` (ใหม่ 11 ไฟล์) | DDD ครบ 4 ชั้นตาม pattern warehouse: domain (`User`, `KNOWN_MODULES`, `KNOWN_ROLES`, repository trait) · application (`UsersService`, commands/queries/DTO + `Page<T>`) · infrastructure (`PostgresUserRepository`, entity `users`) · presentation (REST `/api/users`) |
| PM4 | **กติกาธุรกิจของสิทธิ์** | `application/service.rs` | ห้ามถอด admin/ปิดบัญชีตัวเอง (`CANNOT_MODIFY_SELF`) · ต้องเหลือ active admin ≥ 1 (`LAST_ADMIN`) · validate role/module · hash รหัสผ่านด้วย `common::password` |
| PM5 | **ย้าย `src/users.rs` เข้า module** | `src/users.rs` (ลบ) → `modules/users/.../db/mod.rs` | login ใช้ `users::find_active_by_username` / `touch_last_login` จาก crate ใหม่ (signature เดิม, `main.rs` แทบไม่เปลี่ยน) |
| PM6 | **`/api/users` mount** | `src/main.rs`, `src/Cargo.toml`, `Cargo.toml` | nest `/api/users` ใน protected routes + เพิ่ม workspace member |
| PM7 | **PermissionProvider** | `components/shared/{PermissionProvider.tsx,permissionContext.ts}`, `hooks/usePermission.ts` | ยิง `/api/auth/me` ครั้งเดียวต่อ session (dedupe promise), cache ลง localStorage, ให้ `isAdmin/isReadonly/canWrite/canAccess` |
| PM8 | **guard ระดับ route** | `components/shared/RequireModule.tsx`, `App.tsx` | ทุกหน้า module ถูกห่อ `<RequireModule module=...>`; `/users` = `adminOnly`; หน้าไม่มีสิทธิ์เห็น `403 Result` ไม่ใช่หน้าว่าง |
| PM9 | **เมนูตามสิทธิ์จริง** | `layout/AppLayout.tsx` | ใช้ `usePermission()` แทนการอ่าน localStorage เอง, เพิ่มเมนู "ผู้ใช้และสิทธิ์" (admin), `/reports` ปลด module ที่ผิด (`inventory` → ไม่ผูก module) |
| PM10 | **ซ่อนปุ่มเขียนเมื่อ readonly** | `Inventory{List,Balance}`, `Inbound`, `Outbound`, `JobOrder`, `DataCenter`, `Hrm`, `MasterData/{SKU,Warehouse}` | `const { canWrite } = usePermission()` + ซ่อนปุ่ม/คอลัมน์ action (backend ยังกัน 403 อีกชั้น) |
| PM11 | **หน้าจัดการผู้ใช้** | `components/Users/UsersPage.tsx`, `hooks/useUsers.ts`, `api/userService.ts` | ตาราง+ค้นหา+กรองสถานะ, สร้างผู้ใช้ (role/modules), แก้สิทธิ์, ตั้งรหัสผ่านใหม่, ปิดใช้งาน; แสดง error code จาก backend (`LAST_ADMIN`, `CANNOT_MODIFY_SELF`) |
| PM12 | **เอกสาร** | `docs/PROCESS_FLOW.md` §5.2/§5.4/§3.6/§10.3, `openapi.yaml` | แผนภาพ guard ใหม่ + section permission 2 ชั้น, users 5 path + schema `User`/`ModuleKey` (57→62 path) |

**ผลตรวจรอบที่ 14**
```bash
cargo fmt --all -- --check   # clean
cargo clippy -D warnings     # 0 warning
cargo test --workspace       # 87 passed (+9: users entity/dto + auth guard)
npx tsc -b · oxlint · build  # 0 error / 0 warning / build ผ่าน (53s)
```

**ยังค้าง (ต้องมี DB/คนตัดสินใจ)**
- ~~smoke test จริงของ `/api/users`~~ → ✅ **รันแล้ว (รอบ 15)**: `admin` = 200, `inv_mgr` = 403 `MODULE_ACCESS_DENIED`, ไม่มี token = 401
- `employee_id` ยังผูกจาก UI ไม่ได้ (ต้องมี employee picker) — ปัจจุบันแก้ผ่าน API/seed
- หน้า `/reports` ยังเป็น placeholder (P2.1) แม้ `reportService.ts` พร้อมแล้ว

---

## 2.16 รอบที่ 15 — ทำให้ `cargo run` start ได้จริง + bootstrap admin

รอบก่อนๆ ตรวจด้วย `cargo test`/`build` เท่านั้น (sandbox ไม่มี PostgreSQL) ทำให้บั๊กที่
"ตายตอน start" ทั้งชุดหลุดมา — รอบนี้ตั้ง PostgreSQL 16 ในซานด์บ็อกซ์เองแล้วรัน
end-to-end เป็นครั้งแรก แล้วไล่แก้ทีละชั้น

| # | อาการ | สาเหตุ | ไฟล์ |
|---|---|---|---|
| R1 | `could not determine which binary to run` | มี 2 bin ไม่มี `default-run` | `src/Cargo.toml` |
| R2 | `os error 22` ตอนเขียน fingerprint | workspace เป็น v9fs (9p) | `~/.cargo/config.toml` (นอก repo, ชี้ `target-dir` ไป ext4) |
| R3 | `relation "employee" does not exist` | enum อ้างตารางรุ่นเก่าไม่มี `#[iden]` → FK ชี้ `employee`/`leave_type` (เอกพจน์) | `m20240101_0000{10,11,12}_*` |
| R4 | `relation "inventory_levels" does not exist` (DB รุ่นเก่า) | `be6ac96` เปลี่ยนชื่อตาราง **ในไฟล์ migration เดิม** → version ถูกบันทึกว่า apply แล้ว แต่ตารางพหูพจน์ไม่ถูกสร้าง | migration ใหม่ `m20240102_000000_repair_legacy_table_names` |
| R5 | API panic `Paths must start with a /` | `.route("")` panic ใน axum 0.7 | `job_order`/`data_center` handler |
| R6 | `GET /api/v1/skus` → 400 `mismatched types` | คอลัมน์ `numeric` แต่ entity เป็น `i64` | migration ใหม่ `m20240104_000001_align_sku_quantity_types` |
| R7 | อนุมัติลาระดับ 2 → 409 `INSUFFICIENT_BALANCE` | `consume_pending()` ถูกเรียกทุกระดับอนุมัติ | `hrm/application/approval_service.rs` |
| R8 | `smoke_hrm.sh` รันไม่ได้เลย | ไม่ใส่ prefix `/api/modules/hrm`, ส่ง `EMP_001` (literal) แทน `"$EMP_001"` | `scripts/smoke_hrm.sh` |

**ไม่มี user ใน DB ใหม่ (ตั้งใจ):** ไม่มี migration ไหนสร้าง admin — ใช้
`scripts/seed_demo.sql` (dump เข้าได้เลย, เขียนแบบ `ON CONFLICT DO NOTHING` รันซ้ำได้)
ถ้าตาราง `users` ว่าง `POST /api/auth/login` จะได้ 401 เสมอ

**ผลตรวจรอบที่ 15** (PostgreSQL 16 จริง ในซานด์บ็อกซ์)
```bash
cargo test --workspace       # 89 passed (+1 repair sql)
cargo clippy -D warnings     # 0 warning
smoke_auth.sh                # ALL AUTH SMOKE CHECKS PASSED
smoke_inventory.sh           # ALL SMOKE CHECKS PASSED   ← P0.1 ปิดแล้ว
smoke_hrm.sh                 # ALL HRM SMOKE CHECKS PASSED (2-level approval)
# DB legacy (18 ตารางเอกพจน์) → repair + serve ปกติ, ข้อมูลเดิมครบ
# /api/users: admin = 200, inv_mgr = 403 MODULE_ACCESS_DENIED, ไม่มี token = 401
```

**ยังค้างรอบที่ 15**
- ต้อง seed `users` เองทุก DB ใหม่ (ไม่มี bootstrap admin โดยเจตนา)
- `smoke_inventory.sh` รันซ้ำบน DB เดิมไม่ได้ (สร้าง `WH-SMOKE-A/B` ด้วย code ตายตัว → 409) — ต้องล้างข้อมูลก่อนหรือแก้ให้ idempotent
- `employee_id` ของ `admin` (จาก bootstrap) เป็น `NULL` → endpoint HRM ต้องส่ง `X-Employee-Id` (employee picker ยังไม่มีใน UI)

---

## 2.17 รอบที่ 16 — Service Job Order v2 (F1): แทน `job_order` เดิมทั้งโมดูล

เปลี่ยนจาก "ใบงานซ่อมทั่วไป" (`title/assignee/status pending`) เป็นโดเมนจริงของงานหน้างาน
marine service — วิเคราะห์จากระบบเดิม CI3 + dump 41 ตาราง/68 ใบงาน (`incoming/support`)
แล้วออกแบบ 3 รอบใน [`LEGACY_SUPPORT_PROCESS.md`](LEGACY_SUPPORT_PROCESS.md) §9–11

| # | สิ่งที่ทำ | ไฟล์ |
|---|---|---|
| 1 | โมดูลใหม่ `service_job` (Group → Vessel → Project → Job) แทน `job_order` | `src/modules/service_job/` (13 ไฟล์) |
| 2 | ตารางใหม่ 14 ตาราง + drop ตาราง `job_orders` เดิม (ข้อมูล demo เท่านั้น) | `m20240105_000001_create_service_job_tables`, `m20240105_000002_drop_legacy_job_orders` |
| 3 | state machine `planned → created → verify → approve → wait → completed` (+cancel/return) พร้อมกติกา survey gate, attachment gate, vessel suspension | `service_job/domain/entity.rs`, `application/service.rs` |
| 4 | API ใหม่ใต้ `/api/v1` (tree/stats/calendar/lifecycle/attachments/groups/vessels/projects/plans/suspensions) | `service_job/presentation/rest/handler.rs` |
| 5 | dashboard/report query เปลี่ยนไปนับ `service_jobs` | `src/orchestrator.rs` |
| 6 | scheduler ระงับเรือทุก 60 วิ | `src/main.rs` |

**ผลตรวจรอบที่ 16**
```bash
cargo test --workspace    # 94 passed
cargo clippy -D warnings  # 0
migration บน PostgreSQL 16 (DB ใหม่) # ผ่านครบ, /health = healthy
```

**ยังค้างรอบที่ 16 (ปิดในรอบที่ 17)**
- `cargo fmt --check` ยังไม่ผ่าน (โค้ดใหม่ยังไม่ format)
- ยังไม่ commit / ยังไม่อัปเดต `openapi.yaml`, `WORK_PLAN`, seed, smoke

---

## 2.18 รอบที่ 17 — F2 Report engine + F3 วัสดุผูกงาน + ปิดงานค้างของ F1

| # | สิ่งที่ทำ | ไฟล์ |
|---|---|---|
| 1 | **F2 report engine**: template + `answers jsonb` แทน `tbl_report_{pms,cctv,tvro,voip,vsat}` (~140 คอลัมน์) | `m20240106_000001_create_job_reports`, `service_job/domain/report.rs` |
| 2 | seed checklist 5 ชุดจาก view เดิม (CCTV/TVRO/VOIP/VSAT/PMS) + `GET /report-templates` | migration (seed), `presentation/rest/handler.rs` |
| 3 | `GET/PUT /job-orders/:id/report` + `POST /report/submit` (บังคับตอบครบ, ห้ามแก้หลังส่ง) | `service_job/application/service.rs` |
| 4 | ผูกกับปิดงาน: มี draft report → `wait → completed` ไม่ผ่าน (422 `REPORT_INCOMPLETE`) | `service_job/application/service.rs` |
| 5 | **F3 วัสดุผูกงาน**: `POST /materials` (เบิก), `POST /materials/returns` (คืน), `GET /materials` — ตัดสต็อกจริงผ่าน `stock_service` + `Idempotency-Key` | `service_job/application/service.rs`, `infrastructure/db/mod.rs` |
| 6 | `JobDetail` แสดง `report` + `materials` (issued/returned/net) | `service_job/infrastructure/db/mod.rs` |
| 7 | `PUT /job-orders/:id/schedule` (เลื่อนนัดจาก calendar + history `reschedule`) | `presentation/rest/handler.rs` |
| 8 | Working Tree search ครอบคลุม vessel/project/`job_no` (เดิมค้นแค่ชื่อ group) | `service_job/application/service.rs` |
| 9 | `cargo fmt` ทั้ง workspace + docs (`LEGACY_SUPPORT_PROCESS` §12–13, README, PROCESS_FLOW banner) | หลายไฟล์ |
| 10 | `openapi.yaml`: ลบสัญญาเก่า `/api/modules/job-orders` ทั้งชุด (6 path ที่ตายแล้ว) → เขียนใหม่ ~25 path + schema (Group/Vessel/Project/JobSummary/JobDetail/Report/Materials/Suspension) | `openapi.yaml` |
| 11 | seed demo: 2 groups / 2 vessels / 2 projects / 4 jobs (completed, approve, planned) / products / assignments / report ตัวอย่าง | `scripts/seed_demo.sql` |
| 12 | smoke test end-to-end 14 ขั้น | `scripts/smoke_service_job.sh` (ใหม่) |

**ผลตรวจรอบที่ 17** (PostgreSQL 16 + DB ใหม่ในซานด์บ็อกซ์)
```bash
cargo test --workspace      # 99 passed
cargo clippy --workspace --all-targets -- -D warnings   # 0
cargo fmt --check           # clean
psql -f scripts/seed_demo.sql                          # groups=2 vessels=2 projects=2 jobs=4 reports=1 templates=5
scripts/smoke_service_job.sh                           # ALL SERVICE JOB SMOKE CHECKS PASSED
```

**ยังค้างรอบที่ 17 / ต้องเคาะ** (รายละเอียดใน `LEGACY_SUPPORT_PROCESS.md` §13)
- **ต้นทุนวัสดุต่องาน**: ยังไม่มีราคาในระบบ (`skus.cost_price` / `inventory_transactions.unit_cost` ไม่มี) → ต้องเลือกนโยบายราคาก่อน
- **พิมพ์เอกสาร / ATP / recurrence / vessel_equipment / แจ้งเตือนต่อขั้น** = F4
- **Frontend ยังเรียกสัญญาเก่า** (`/api/modules/job-orders`, `pending/in_progress`) → หน้า Job Order พัง ต้อง rewrite

---

## 3. หลักฐานการตรวจสอบ (รอบแรก)

```bash
# backend
cd rust-backend
CARGO_TARGET_DIR=/home/sandboxuser/workspace/target cargo check --workspace   # 0 error
CARGO_TARGET_DIR=/home/sandboxuser/workspace/target cargo test  --workspace   # 67 passed, 0 failed
bash -n scripts/smoke_inventory.sh                                           # syntax ok

# frontend
cd central-api-frontend
npm install                                                                  # ติดตั้ง deps ครบ (typescript/vite/antd/react เดิมหาย)
npx tsc -b                                                                   # 0 error
npm run build                                                                # ✓ built in 1m 18s
```

> **หมายเหตุสภาพแวดล้อม:** sandbox นี้เป็น 9p mount (ไดรฟ์ Windows) ทำให้ cargo เขียน fingerprint แล้ว fail ด้วย `os error 22` — ต้องรันด้วย
> `CARGO_TARGET_DIR=/home/sandboxuser/workspace/target` (ext4 volume) เสมอ
> และใน sandbox **ไม่มี PostgreSQL server** (มีแต่ client) จึงยังไม่ได้รัน `smoke_inventory.sh` แบบ end-to-end

---

## 4. สถานะปัจจุบัน แยกตามชั้น

| ชั้น | สถานะ |
|---|---|
| **Backend: warehouse / sku / supplier** | ✅ CRUD + pagination ต่อ DB จริง |
| **Backend: inventory v1** | ✅ balance / adjust / **issue** / transfer / ledger + idempotency (ยังไม่ผ่าน smoke test เพราะไม่มี DB ใน sandbox) |
| **Backend: transfers** | ✅ mount แล้ว (เดิมไม่ถูกใช้) |
| **Backend: purchase** | ✅ domain + 12 routes + **repository เขียน DB จริงครบ 12 method** (รอบ 2) |
| **Backend: goods receipt** | ✅ บันทึก GR → เพิ่มสต็อกใน `inventory_levels` → อัปเดต `received_quantity` + สถานะ PO (รอบ 2) |
| **Backend: HRM (leave)** | ✅ **20 REST route ต่อ DB จริง** (รอบ 3) — repository เขียนครบ 6 ตัว, มี migration constraints, ยังขาด auth middleware (§6 ข้อ 8) |
| **Backend: auth** | ⏳ มี `/api/auth/login` + `/api/auth/me` แต่ **ยังไม่มี middleware** → ทุก endpoint เปิดสาธารณะ, secret fallback `dev_secret_key`, user hardcode |
| **Frontend: Login / Dashboard / Layout** | ✅ ใช้งานได้จริง + **Clean UI pass** (AntD token ล้วน, ไม่มี CSS เฉพาะหน้า) |
| **Frontend: Inventory (balance/log/adjust/transfer, SKU, Warehouse)** | ✅ ต่อ API จริง (ต้องมี DB + seed data) |
| **Frontend: Inbound / PR / PO / GR** | ✅ ต่อ API จริงแล้ว (รอบ 2) — ไม่มี mock เหลือในเส้นทางนี้ |
| **Frontend: Outbound (Stock Issue)** | ✅ **ต่อ API จริงแล้ว** (รอบ 7): `POST /api/v1/inventory/issue` + ตารางอ่านจาก ledger |
| **Frontend: HRM (leave)** | ✅ **ต่อ API จริงแล้ว** (รอบ 5): ยอดวันลา / คำขอลา / รออนุมัติ / ประวัติ / แจ้งเตือน |
| **Frontend: JobOrder / DataCenter** | ✅ **ต่อ API จริงแล้ว** (รอบ 6) + **วงจรสถานะครบ** (รอบ 10): create → start → complete/cancel, edit |
| **Frontend: Reports** | ⏳ ยังเป็น placeholder (เลื่อนไว้ตามที่ตกลง) |
| **Frontend: Permission (page/action)** | ✅ **รอบ 14**: `PermissionProvider` + `RequireModule` ครอบทุก route, `canWrite` ซ่อนปุ่มเขียน, เมนูมาจาก `usePermission()` |
| **Frontend/Backend: จัดการผู้ใช้** | ✅ **รอบ 14**: `/api/users` (admin only) + หน้า `/users` — role/modules/password/ปิดใช้งาน |
| **Backend: module guard** | ✅ **รอบ 14**: ปิดรูรั่ว `/api/modules/inventory`, เพิ่ม `_users` (admin only), `_reports` |

---

## 5. แผนงานต่อไป

### P0 — ปิดช่องที่ทำให้ "ดูเหมือนทำงาน แต่ไม่ทำงาน" (~2 วัน)

| # | งาน | ไฟล์ | เกณฑ์ผ่าน |
|---|---|---|---|
| P0.1 | รัน `scripts/smoke_inventory.sh` กับ PostgreSQL 16 จริง แล้วแก้บั๊กที่เจอ | `scripts/smoke_inventory.sh` | script จบด้วย `ALL SMOKE CHECKS PASSED` |
| ~~P0.2~~ | ~~implement purchase repository 12 methods~~ | ✅ **เสร็จรอบ 2** (`purchase/infrastructure/db/{entity,mod}.rs`) | — |
| ~~P0.3~~ | ~~wire 3 drawer + ตาราง Inbound เข้ากับ `purchaseService`~~ | ✅ **เสร็จรอบ 2** | — |
| ~~P0.4~~ | ~~seed data~~ | ✅ **เสร็จรอบ 2** (`scripts/seed_demo.sql`) | — |

### P1 — Backend ที่ยังเป็น stub (~1 สัปดาห์)

| # | งาน | ไฟล์ | หมายเหตุ |
|---|---|---|---|
| ~~P1.1~~ | ~~HRM REST 20 route~~ | ✅ **เสร็จรอบ 3** (`hrm/.../rest/handler.rs`, `application/leave_service.rs`, `infrastructure/db/{leave_entity,repository}.rs`) | ต้องรัน `scripts/smoke_hrm.sh` กับ DB จริง |
| ~~P1.2~~ | ~~auth middleware + role guard~~ | ✅ **เสร็จรอบ 4** (`src/auth.rs`, `src/main.rs`, `common/src/auth_context.rs`) | `/health`, `/api`, `/api/auth/login` เท่านั้นที่เป็น public |
| ~~P1.3~~ | ~~ย้าย user จาก hardcode → ตาราง `users` + hash~~ | ✅ **เสร็จรอบ 5** (`m20240103_000001_create_users_table`, `src/users.rs`, `common/src/password.rs`) | PBKDF2-HMAC-SHA256 (ring) แทน bcrypt เพราะ sandbox ไม่มี crate bcrypt/argon2 |
| ~~P1.4~~ | ~~`JWT_SECRET` required~~ | ✅ **เสร็จรอบ 4** (`validate_jwt_secret` ใน `src/main.rs`) | start ไม่ขึ้นถ้า secret ว่าง / สั้นกว่า 32 ตัว / เป็น placeholder |
| ~~P1.5~~ | ~~CHECK constraint `quantity >= 0` + unique/idempotency index~~ | ✅ **เสร็จรอบ 2** (`m20240102_000001_stock_constraints`) | ยังเหลือ FK `inventory_levels` → `skus`/`warehouses` |

### P2 — หน้า frontend ที่ยังไม่มี (~1 สัปดาห์)

| # | หน้า | ต้องมี |
|---|---|---|
| P2.1 | `Reports` | ใช้ `/api/reports/*` ที่ backend มีอยู่แล้ว (4 endpoint) — เร็วที่สุด |
| ~~P2.2~~ | ~~`JobOrder`~~ | ✅ **เสร็จรอบ 6** (`components/JobOrder/*`, `api/jobOrderService.ts`, `hooks/useJobOrders.ts`) |
| ~~P2.3~~ | ~~`DataCenter`~~ | ✅ **เสร็จรอบ 6** (`components/DataCenter/*`, `api/dataCenterService.ts`, `hooks/useDataCenters.ts`) + การ์ดสรุปความจุ |
| ~~P2.4~~ | ~~`HRM` (leave)~~ | ✅ **เสร็จรอบ 5** (`components/Hrm/*`, `api/hrmService.ts`, `hooks/useLeave.ts`) |
| ~~P2.5~~ | ~~`stock issue` (Outbound)~~ | ✅ **เสร็จรอบ 7** — เลือกทำ **endpoint แยก** `POST /api/v1/inventory/issue` (reuse adjust ภายใน) |

### P3 — คุณภาพ / ops (~3 วัน)

- อัปเดต `openapi.yaml` (ปัจจุบัน 5 paths, เก่ากว่าโค้ดมาก) — แนะนำ generate จาก utoipa
- CI: `cargo check/test` + `tsc -b` + `oxlint` + `npm run build` + smoke script
- `.gitignore` — ตอนนี้ git track `target/` **20,147 ไฟล์** (repo บวม)
- ลบของซ้ำ: `nginx.conf` (root, เวอร์ชันเก่า), `session_ai/wednesday.example*`, `central-api-frontend/dist`
- E2E (Playwright) 3 flow: login → adjust → transfer

| 6 | **Purchase numbering** — รูปแบบเลขเอกสาร PR/PO/GR | ⚠️ ตอนนี้ใช้ `rand` (`PR-YYYYMMDD-####`) → ชนกันแล้วได้ 500 จาก unique constraint |
| 7 | **PR/PO field ที่ยังไม่มีใน backend** — `priority`, `required_date`, discount | ถอดออกจากฟอร์มชั่วคราว |

### ลำดับที่แนะนำ (หลังรอบ 2)

```
P0.1 (ต้องมี DB) → P2.1 (Reports, เห็นผลเร็ว) → P3
(ที่เหลือ: HRM UI ต่อยอด เช่น หน้าตั้ง approval chain, users management)
```

---

## 6. ต้องตัดสินใจก่อนลงมือ (blocking decisions)

1. **Stock Issue (Outbound)** — ใช้ adjust ติดลบ + `reference_type=ISSUE` หรือสร้าง endpoint `/api/v1/inventory/issue` แยก?
2. **Purchase numbering** — รูปแบบเลขเอกสาร PR/PO/GR (เช่น `PR-YYYYMM-####`) และใครเป็นคนออกเลข (service หรือ DB sequence)
3. **Auth scope** — ล็อกทุก `/api/v1/*` ทันที หรือทยอยเปิดทีละโมดูล
4. **Multi-tenant / warehouse scope** — `Claims.warehouse_access` มีอยู่แล้วแต่ยังไม่ถูกใช้: ต้องบังคับที่ระดับ query หรือไม่
5. **Mock UI** — ✅ ลบ mock ออกจากเส้นทาง Inbound/PR/PO/GR แล้ว (รอบ 2); เหลือ Outbound ที่รอข้อ 1
6. **PR ที่ backend ยังไม่มี field** — `priority`, `required_date`, ส่วนลดต่อบรรทัด (PO): จะเพิ่มลง domain+migration หรือตัดออกจาก UI ถาวร? (ตอนนี้ถอดออกจากฟอร์มแล้ว)
7. **Purchase numbering** — `generate_*_number()` ใช้ `rand` → โอกาสชนกันแล้วได้ 500 จาก unique constraint: เปลี่ยนเป็น DB sequence ต่อเดือน / `MAX(number)+1` ใน transaction ดี?
8. **HRM identity** — ก่อนมี auth middleware (P1.2) ผมใช้ header `X-Employee-Id` + fallback พนักงาน active คนแรก: ยอมรับได้ชั่วคราวหรือให้บังคับ header อย่างเดียว (403 ถ้าไม่ส่ง)?
9. **หลักการหักวันลา** — ตอนสร้างคำขอจะ reserve เป็น `pending_days` ทันที: ถ้าองค์กรต้องการหักเฉพาะตอนอนุมัติ ต้องเปลี่ยน flow
10. ~~**`reports` module**~~ — ✅ **ตัดสินแล้ว (รอบ 14)**: ใช้ module พิเศษ `_reports` = admin/readonly/ใครมี module ใดก็ได้อ่านได้ (ไม่ผูกกับ `inventory` อีก)
11. **`/api/users` scope** — ✅ **ตัดสินแล้ว (รอบ 14)**: admin เท่านั้น (`_users` guard) + service กัน last-admin/self-modify; ยังไม่มี granular permission ระดับ action (เช่น "แก้ได้แต่ลบไม่ได้") — ถ้าต้องการต้องออกแบบ permission table เพิ่ม

---

## 7. วิธีรัน / ตรวจสอบระบบ

```bash
# 1) ทั้งระบบ (ต้องมี Docker + PostgreSQL)
docker compose up -d --build
open http://localhost:3000            # frontend (nginx proxy /api -> api:8080)
curl -s localhost:8080/health

# 2) backend smoke test
./scripts/smoke_inventory.sh

# 3) dev แยกส่วน
cd rust-backend && CARGO_TARGET_DIR=/home/sandboxuser/workspace/target cargo run
cd central-api-frontend && npm run dev     # http://localhost:3000 (proxy ไป 8080)
```

Demo users (ยัง hardcode อยู่ใน `main.rs`): `admin/admin123`, `inv_mgr/inv123`, `purchase_mgr/purchase123`, `hrm_mgr/hrm123`, `readonly/read123`

---

## 8. ไฟล์ที่แก้ในรอบนี้

**Backend (3 ไฟล์ใหม่, 10 ไฟล์แก้)**
```
+ src/modules/inventory/src/application/stock_service.rs
+ src/modules/inventory/src/presentation/rest/stock_handler.rs
+ src/modules/inventory/src/infrastructure/db/stock.rs
+ scripts/smoke_inventory.sh
~ src/main.rs                      (inventory v1, transfers, auth/me, login role)
~ src/Cargo.toml                   (dep: transfer)
~ src/modules/inventory/Cargo.toml (with-rust_decimal)
~ src/modules/inventory/src/{lib.rs, application/mod.rs, infrastructure/db/mod.rs,
                             presentation/mod.rs, presentation/rest/mod.rs}
~ src/modules/inventory/src/presentation/rest/handler.rs   ({id} → :id)
~ src/modules/job_order/src/presentation/rest/handler.rs   ({id} → :id)
~ src/modules/data_center/src/presentation/rest/handler.rs ({id} → :id)
~ Cargo.lock
```

**Frontend (19 ไฟล์แก้)**
```
~ src/api/axiosInstance.ts            (AuthResponse + role/modules)
~ src/api/purchaseService.ts          (path 11 จุด)
~ src/api/{sku,supplier,warehouse}Service.ts   (getById คืน entity)
~ src/hooks/{useSKU,useSupplier,useWarehouse}.ts
~ src/components/Dashboard/Dashboard.tsx
~ src/components/Login/LoginForm/LoginForm.tsx
~ src/components/Inventory/Inbound/Inbound.tsx
~ src/components/Inventory/Outbound/Outbound.tsx
~ src/components/Inventory/List/InventoryList.tsx
~ src/components/Inventory/components/InventoryFilters.tsx
~ src/components/Inventory/drawers/{AdjustStock,CreatePR,CreatePO,GoodsReceipt,TransferStock}Drawer.tsx
```

---

## 9. ความเสี่ยง / ข้อควรระวัง

- **ยังไม่มี DB ใน sandbox** → โค้ด inventory v1 ผ่านแค่ compile + unit test; ต้องรัน `smoke_inventory.sh` บนเครื่องที่มี PostgreSQL 16 ก่อนถือว่าปิดงาน
- **redeem ผิดพลาดได้ถ้า idempotency key ซ้ำ**: key มาจาก frontend (`crypto.randomUUID()` ต่อ request) — ถ้า user กดซ้ำจะได้ key ใหม่ → ระบบถือเป็นรายการใหม่ (ถูกต้องตามสเปก แต่ควรเพิ่ม unique index `(idempotency_key)` ใน DB เพื่อกันชนกันในระดับ constraint)
- **`inventory_levels` ไม่มี FK** ไปที่ `skus`/`warehouses` ใน migration เดิม → เพิ่ม FK ใน P1.5 จะช่วยกันข้อมูลกำพร้า
- **frontend bundle 1.23 MB** (ยังไม่ code-split) → ควรทำ dynamic import ตอนทำ P2
- ~~`.git` track `target/` 20,147 ไฟล์~~ → ✅ แก้แล้ว (untrack + ล้าง history; repo เหลือ 520 KB)

---

## 2.19 รอบที่ 18 — ปิดช่องว่าง "รายละเอียดตอนสร้างใบงาน" (§12.3b)

ตรวจ `tbl_service` 69 ใบงานของระบบเดิม (fill-rate รายคอลัมน์) เทียบกับสิ่งที่ v2 เก็บได้
ตอนสร้าง → เติม 6 อย่างที่ของจริงกรอกครบแต่ยังขาด

| # | สิ่งที่ทำ | ไฟล์ |
|---|---|---|
| 1 | migration: `service_jobs.port_name/port_province/contact_id`, `vessels.voip_no` | `m20240106_000002_job_detail_fields` |
| 2 | `CreateJobCommand` รับ `remark`, `port_name`, `port_province`, `contact_id`, `equipment[]`, `documents[]` | `service_job/application/dto.rs`, `application/service.rs` |
| 3 | ผู้ติดต่อบนเรือ: `GET/POST /vessels/:id/contacts`, `DELETE .../:contact_id` (is_primary มีคนเดียว) | `presentation/rest/handler.rs`, `infrastructure/db/mod.rs` |
| 4 | อุปกรณ์/ซีเรียล: `POST /job-orders/:id/equipment`, `DELETE .../:equipment_id` (ตรวจชื่อ/จำนวน/action) | เหมือนข้างบน |
| 5 | เอกสารอ้างอิง: `POST /job-orders/:id/documents`, `DELETE .../:document_id` (quotation/po/contract) | เหมือนข้างบน |
| 6 | `JobDetail` เพิ่ม `port_name`, `port_province`, `contact`, `vessel_voip_no` + `EquipmentView` มี `code/sku_id/note` | `service_job/infrastructure/db/mod.rs` |
| 7 | UI: ฟอร์มสร้างใบงานมีหมายเหตุ/ท่าเรือ/ผู้ติดต่อ/อุปกรณ์, drawer มีแท็บอุปกรณ์+เอกสาร, ปุ่มจัดการผู้ติดต่อที่หน้าเรือ | `central-api-frontend/src/components/ServiceJob/*` |
| 8 | seed: ผู้ติดต่อ 2 ราย, voip_no, port/contact ของใบตัวอย่าง, อุปกรณ์ 3 รายการ + เอกสาร 2 ใบ | `scripts/seed_demo.sql` |
| 9 | smoke: เพิ่มขั้น "ผู้ติดต่อ" + "สร้างใบงานพร้อมรายละเอียดครบ" + add/delete equipment/documents (15 ขั้น) | `scripts/smoke_service_job.sh` |
| 10 | openapi: 6 path ใหม่ + schema `VesselContact`/`JobEquipment`/`JobEquipmentInput`/`JobDocument` | `openapi.yaml` |

**ผลตรวจรอบที่ 18** (PostgreSQL 16, DB ใหม่)
```bash
cargo test --workspace      # 102 passed (+3: validate equipment/document/trim)
cargo clippy --workspace --all-targets -- -D warnings   # 0
cargo fmt --check           # clean
scripts/smoke_service_job.sh                            # ALL SERVICE JOB SMOKE CHECKS PASSED (15 steps)
# frontend: tsc -b 0 · oxlint 0 · npm run build ผ่าน
```

---

## 2.20 รอบที่ 20 — F4 (ครึ่ง backend): ต้นทุนวัสดุ · recurrence · ทะเบียนอุปกรณ์เรือ · ATP · แจ้งเตือน

| # | สิ่งที่ทำ | ไฟล์ |
|---|---|---|
| 1 | migration: `skus.standard_cost`, `inventory_transactions.unit_cost`, `service_jobs.recurrence_rule/until/parent_id`, ตาราง `vessel_equipment` (+unique serial ต่อเรือ), template ATP 2 ชุด | `m20240107_000001_f4_costs_recurrence_registry` |
| 2 | snapshot ราคา SKU ลง ledger ทุกการเคลื่อนไหว (adjust / issue / return / transfer) | `inventory/application/stock_service.rs`, `infrastructure/db/stock.rs` |
| 3 | `GET /api/v1/inventory/sku-costs` + `PUT /api/v1/inventory/sku-costs/{sku_id}` (ปฏิเสธค่าติดลบ) | `inventory/presentation/rest/stock_handler.rs` |
| 4 | ต้นทุนต่องาน: `issued_cost` / `returned_cost` / `net_cost` + `unit_cost`/`cost` ต่อบรรทัดวัสดุ | `service_job/application/dto.rs`, `infrastructure/db/mod.rs` |
| 5 | recurrence: monthly / quarterly / semiannual / annual + `until` + `parent` — ปิดงานแล้วสร้าง planned ใบถัดไป (คัดลอก products, assignments, port, contact, remark) | `domain/entity.rs`, `application/service.rs` |
| 6 | ทะเบียนอุปกรณ์บนเรือ: `GET/POST/DELETE /api/v1/vessels/{id}/equipment` + auto-register จากใบงานตอนปิดงาน (install/replace/remove) | `presentation/rest/handler.rs`, `infrastructure/db/mod.rs` |
| 7 | แจ้งเตือนต่อขั้น: `GET /api/v1/job-orders/notifications` (คืน `unread` + รายการ) และ `POST .../{id}/read` | เหมือนข้างบน |
| 8 | migration: `notifications.recipient_user_id → users(id)` + ปลด NOT NULL ของ `recipient_id` — ของเดิม FK ชี้ `employees(id)` ทำให้ insert ของใบงานล้มเงียบ (จะเห็น unread = 0) | `m20240107_000002_job_notification_recipient` |
| 9 | unit test ใหม่ 4 ตัว: rule → months, `set_recurrence` validation, วันรอบถัดไป + month-end clamp, ต้นทุนบรรทัดวัสดุ | `domain/entity.rs` |
| 10 | openapi: 6 path + 6 schema ใหม่ (SkuCost, MaterialMovement, JobNotification(List), VesselEquipment(Input)) และปรับ JobSummary/JobDetail/JobMaterials/PaginatedTransactions/body ของ create job & plans | `openapi.yaml` |
| 11 | seed: `standard_cost` 5 SKU, ทะเบียนอุปกรณ์ 4 รายการ, แผน PM มี recurrence annual | `scripts/seed_demo.sql` |
| 12 | smoke: เพิ่ม 4 ขั้น (sku-costs → net_cost, ทะเบียนอุปกรณ์, recurrence + แผนถัดไป, กล่องแจ้งเตือนแยกผู้รับ) รวม 19 ขั้น | `scripts/smoke_service_job.sh` |

**ผลตรวจรอบที่ 20** (PostgreSQL 16, DB ใหม่ + seed รันซ้ำ 2 รอบ)
```bash
cargo test --workspace                                   # 106 passed (+4)
cargo clippy --workspace --all-targets -- -D warnings    # 0
cargo fmt --check                                        # clean
scripts/smoke_service_job.sh                             # ALL SERVICE JOB SMOKE CHECKS PASSED (19 steps)
scripts/smoke_hrm.sh                                     # ALL HRM SMOKE CHECKS PASSED
scripts/smoke_inventory.sh                               # ALL SMOKE CHECKS PASSED
```
> หมายเหตุ sandbox: `target/` เคยเสียหายจากดิสก์เต็ม (rlib ถูกตัดครึ่ง → `cargo test` fail ด้วย E0786)
> ล้าง `target/` แล้ว rebuild ใหม่ทั้งชุด — ไม่ใช่บั๊กของโค้ด

**UI ของ F4 (รอบที่ 20 ครึ่งหลัง)** — `central-api-frontend`
```bash
cd central-api-frontend && npx tsc -b && npx oxlint && npm run build   # ทั้งหมดผ่าน
```
| ไฟล์ | หน้าที่ |
|---|---|
| `src/hooks/useJobNotifications.ts` + `src/components/shared/JobNotificationBell.tsx` | กระดิ่ง + badge unread (poll 60 วิ), กดแล้ว mark read + เปิดใบงานผ่าน `?job=<id>` |
| `src/components/ServiceJob/VesselEquipmentModal.tsx` | ทะเบียนอุปกรณ์บนเรือ (เพิ่ม/ลบ/ดู serial + job ที่ติดตั้ง) |
| `src/components/ServiceJob/MaterialsPanel.tsx` | ราคา/หน่วย, ต้นทุนต่อบรรทัด, ต้นทุนเบิก/คงเหลือ |
| `src/components/ServiceJob/JobFormModal.tsx` + `constants.ts` | ช่อง "รอบงาน PM" + "สร้างรอบถึงวันที่" |
| `src/components/ServiceJob/JobDetailDrawer.tsx` | แสดงรอบงาน/รอบก่อนในแท็บภาพรวม |
| `src/components/Inventory/SkuCost/SkuCostPanel.tsx` (แท็บใหม่ในคลังสินค้า) | ตั้งราคามาตรฐานต่อ SKU |
| `src/api/serviceJobService.ts`, `src/api/inventoryService.ts`, `src/hooks/useServiceJob.ts` | type/ฟังก์ชันของ endpoint ใหม่ทั้งหมด |

**ยังค้างของ F4**: พิมพ์เอกสาร/PDF (§13.1 ข้อ 2), migrate ข้อมูลเก่า (§13.1 ข้อ 7)
และการคลิกทดสอบ UI บนเบราว์เซอร์จริง (sandbox ไม่มี Chromium)

---

## 2.21 รอบที่ 21 — ชั้น Company · Service master data · ทะเบียน SN · write-off

| # | สิ่งที่ทำ | ไฟล์ |
|---|---|---|
| 1 | migration: ตาราง `service_companies` + `vessels.company_id` — backfill ให้ทุก Group มีบริษัทเริ่มต้น 1 บริษัท (คัดลอก code/name/ที่อยู่/เลขภาษีของ Group) แล้วย้ายเรือเดิมเข้า บริษัทนั้นก่อนบังคับ `NOT NULL` | `migration/src/m20240108_000001_create_service_companies.rs` |
| 2 | migration: master data ฝั่งงานบริการ — `service_provinces` (77 จังหวัด), `service_ports` (48 ท่า, seed จาก `tbl_port`), `service_products` (35 รายการ, seed จาก `tbl_product`) และ `sku_serials` (unique `(sku_id, serial_number)` + CHECK status) | `m20240109_000001_service_master_data.rs` |
| 3 | migration: `gr_line_item.serial_numbers jsonb` — SN ที่รับเข้าคลังต่อบรรทัดใบรับ | `m20240110_000001_gr_line_serials.rs` |
| 4 | migration: `inventory_transactions.location_type/location_id/write_off_reason` + `sku_serials.expires_at` + สถานะ `expired` + partial index ของ SN ใกล้หมดอายุ | `m20240111_000001_inventory_location_writeoff.rs` |
| 5 | guard สิทธิ์: master data งานบริการ (`/companies`, `/contacts`, `/provinces`, `/ports`, `/products`) อยู่ใต้ module `job_order` · **`/serials` อยู่ใต้ `inventory`** (SN = ข้อมูลคลัง, Job Order เรียกผ่าน service ภายใน) + unit test | `src/auth.rs` |
| 6 | `purchase::create_gr` รับ `serial_numbers[]` ต่อบรรทัด: ตรวจจำนวน = `received_quantity`, SN ซ้ำในใบเดียว, SN ต้องว่าง (`in_stock`/`returned`) แล้ว upsert ลง `sku_serials` สถานะ `in_stock` ผูกคลังของใบรับ | `purchase/application/{commands,dto,service}.rs`, `purchase/domain/entity.rs`, `purchase/infrastructure/db/{entity,mod}.rs` |
| 7 | `POST /api/v1/inventory/write-off` — reason `expired`/`damaged`/`scrap`/`lost` → ledger `WriteOff` + location `EXPIRED`/`SCRAP` ใช้กลไก `adjust()` เดิม (idempotent, ยอดติดลบไม่ได้) | `inventory/application/stock_service.rs`, `inventory/presentation/rest/stock_handler.rs` |
| 8 | API งานบริการ: `GET/POST /api/v1/groups/:id/companies`, `GET/PUT /api/v1/companies/:id`, `GET/POST/PUT/DELETE /api/v1/{provinces,ports,products}`, `/api/v1/serials` (+ `assign` / `return` / `write-off`), `GET /api/v1/contacts` (สรุปผู้ติดต่อ + บริบท เรือ/บริษัท/กลุ่ม) | `service_job/presentation/rest/handler.rs`, `service_job/infrastructure/db/mod.rs`, `service_job/application/dto.rs` |
| 9 | **แก้ seed ที่พัง**: `vessels.company_id` เป็น NOT NULL แต่ `seed_demo.sql` ไม่มีบริษัทเลย → DB ใหม่รัน seed ไม่ผ่าน เพิ่ม `service_companies` 2 บริษัท + `company_id` ของเรือ 2 ลำ และ SN ตัวอย่าง 3 สถานะ (วางหลัง `service_jobs` เพราะมี FK `job_id`) | `scripts/seed_demo.sql` |
| 10 | UI: หน้า `/service-config` 5 แท็บ (จังหวัด/ท่าเรือ/ผลิตภัณฑ์/SN/ผู้ติดต่อ), `WriteOffDrawer` ในคลัง, `MasterDataEditModal`, Working Tree + ฟอร์มสร้างเรือรองรับชั้นบริษัท | `central-api-frontend/src/components/ServiceConfig/*`, `Inventory/drawers/WriteOffDrawer.tsx`, `ServiceJob/MasterDataEditModal.tsx`, `api/serviceConfigService.ts` |
| 11 | openapi: +475 บรรทัด (path ของ companies/provinces/ports/products/serials/write-off + schema `SkuSerial`, `PortInput`, `ProductInput`, …) | `openapi.yaml` |

**ผลตรวจรอบที่ 21** — ⚠️ sandbox นี้ **ไม่มี docker และไม่มี postgres server** จึงตรวจได้แค่ระดับ compile/type
```bash
cargo check --workspace --all-targets   # 0 error
cargo test --workspace                  # 108 passed
cd central-api-frontend && npx tsc -b   # 0 error
# ตรวจ seed แบบ static: 65 แถว / 22 ตาราง — จำนวนคอลัมน์ตรงทุกแถว + ลำดับ FK ถูก
#   (service_groups → service_companies → vessels → projects → service_jobs → sku_serials)
```
**คู่มือทดสอบด้วยมือ** (17 section + diagram + อาการ→สาเหตุ): [`MANUAL_TEST_FLOW.md`](MANUAL_TEST_FLOW.md)

**ยังไม่ได้รันจริงในรอบนี้** (ต้องทำบนเครื่องที่มี Docker): `Migrator::up` บน DB เปล่า, `seed_demo.sql`,
`smoke_service_job.sh` (20 ขั้น), `smoke_inventory.sh`, `smoke_hrm.sh`

**ค้าง / รู้ตัวว่ายังไม่เรียบร้อย**
1. smoke ยังไม่ครอบ 2 path ใหม่: `POST /api/v1/inventory/write-off` และ `serial_numbers` ตอนรับของ (GR)
2. ลบ master data ยังเป็น `DELETE FROM` เปล่า ไม่มี guard → `service_products.code` ที่ `service_job_products` อ้างอยู่จะค้าง (ตารางนั้นไม่มี FK) และ `vessels.company_id` เป็น `ON DELETE CASCADE`
3. ~~สิทธิ์: `/api/v1/serials` อยู่ใต้ module `job_order`~~ → **แก้แล้ว**: `/api/v1/serials` เป็น `inventory`
   (UI ย้ายไป `คลังสินค้า → Serial Numbers`) · ยังเหลือ write-off 2 ทาง (`/inventory/write-off` = ตัดสต็อก,
   `/serials/:id/write-off` = ตัด SN รายชิ้น) — ตั้งใจให้เป็นแบบนี้ แต่ควรระบุใน UI ให้ชัด
4. `service_products` กับ `skus` ยังไม่ผูกกัน → ต้นทุนวัสดุยัง roll-up เป็นราย product ไม่ได้
5. หน้าจอใหม่ (`/service-config`, `WriteOffDrawer`) ยังไม่ได้คลิกทดสอบบนเบราว์เซอร์จริง

---

## 2.22 รอบที่ 22 — โมเดลตามรอยวัสดุ (P1: schema)

คุยกับเจ้าของงานแล้วได้ข้อสรุป 4 ข้อ (ของขาย/ติดตั้ง ~100+ SKU มี SN · ต้องตามวันหมดอายุ+ประกัน ·
ของใช้สิ้นเปลืองเบิกเป็น "กล่อง" ได้ · เครื่องมือช่างต้องเก็บแต่แยกจุดเพราะเอาคืน) →
ออกแบบเป็น 3 ชั้นแยกกัน (**ไม่ใช้ boolean เดียว**) แล้วลงเฉพาะชั้น schema

| ชั้น | เก็บที่ | ค่า |
|---|---|---|
| ต้องรู้ว่าชิ้นไหน | `skus.tracking_mode` | `quantity` · `serial` · `lot` |
| ของนี้อยู่กับใคร/ทำอะไร | `skus.usage_class` | `sellable` · `tool` · `consumable` |
| เบิกนับเป็นอะไร | `sku_uoms` | `PCS` (ฐาน) · `BOX 100` · `ROLL` … |

| # | สิ่งที่ทำ | ไฟล์ |
|---|---|---|
| 1 | `skus` + `tracking_mode` (default `quantity`), `usage_class`, `warranty_months` + CHECK constraints | `m20240112_000001_sku_tracking_warranty.rs` |
| 2 | backfill: SKU ที่มี SN อยู่แล้ว → `tracking_mode='serial'` (idempotent) · ของสิ้นเปลืองที่ชื่อรู้จัก → `usage_class='consumable'` | เหมือนกัน |
| 3 | `sku_uoms` + partial unique (`is_base`/`is_default_issue`/`is_default_purchase` อย่างละ 1) + สร้างหน่วยฐานให้ทุก SKU จาก `skus.unit` เดิม | เหมือนกัน |
| 4 | `sku_lots` (lot_no + expires_at + supplier) + index ของวันหมดอายุ | เหมือนกัน |
| 5 | `sku_serials` + `lot_id`, `supplier_id`, `warranty_start/end` (+ CHECK end ≥ start), `holder_user_id` (เครื่องมือที่ช่างถือ) + 2 partial index | เหมือนกัน |
| 6 | `sku_serial_events` (append-only: from/to status, คลัง/เรือ/ใบงาน, holder, doc_type/doc_id, actor, occurred_at) — แทนการใช้ `job_id` เดี่ยวเป็นประวัติ | เหมือนกัน |
| 7 | เอกสารดีไซน์: เหตุผล/ตารางตัดสิน/UOM/warranty/tool flow/แผน P1–P4/หนี้ที่ค้าง | `docs/SERIAL_TRACKING_DESIGN.md` |

**ขอบเขตของรอบนี้ = schema เท่านั้น (additive ทั้งหมด)** — ค่า default ทำให้ของเดิมทำงานเหมือนเดิม
ยังไม่มีการเปลี่ยนพฤติกรรม: ไม่บล็อกการเบิกของ `serial` ที่ไม่ระบุ SN, ไม่แปลงจำนวนกล่อง→ชิ้น, ยังไม่เขียน events
(ทั้งหมดอยู่ใน P2 — ต้องเคาะ 4 ข้อใน `SERIAL_TRACKING_DESIGN.md` §6 ก่อน)

**ตรวจรอบที่ 22**
```bash
cargo check --workspace --all-targets   # 0 error
cargo test --workspace                  # 109 passed (ไม่มีเทสใหม่ — รอบนี้เป็น schema)
```
⚠️ ยังไม่ได้รัน migration บน DB จริง (sandbox ไม่มี docker/postgres) — ต้องรัน `Migrator::up` บน DB เปล่า 1 ครั้งก่อนใช้

**ความเสี่ยงที่รู้ตัว**: `stock_service` ยังไม่รู้จัก `sku_serials` → ของชิ้นเดียวถูกนับทั้ง "อยู่ในคลัง" และ
"เบิกไปงานแล้ว" พร้อมกัน (ดู `SERIAL_TRACKING_DESIGN.md` §8 ข้อ 1) — P2 คือจุดที่ต้องปิดช่องนี้
