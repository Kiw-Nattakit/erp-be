# ERP Central API — Flow & Process Guide

> เอกสารนี้ตอบ 3 คำถาม
> 1. **ระบบทำงานอย่างไร** — request วิ่งจาก UI → API → service → repository → DB ที่ไหน
> 2. **แต่ละส่วน (module) ทำงานเป็น flow อะไร** — auth / master data / inventory / purchase / HRM
> 3. **เวลาจะเริ่มทำงานกับส่วนนั้น ๆ ต้องทำอะไรบ้าง** — เปิดไฟล์ไหน, แก้ตรงไหน, เช็คยังไง
>
> อัปเดตล่าสุด: 2026-11-03 · ตรงกับโค้ดหลังรอบที่ 7 (P2.5 — stock issue)
> 📍 ไฟล์นี้อยู่ที่ `rust-backend/docs/` — คำสั่งทั้งหมดในเอกสารนี้ให้รันจาก **root ของ `rust-backend/`** เว้นแต่ระบุไว้เป็นอย่างอื่น
>
> ⚠️ ส่วน **Job Order** ในเอกสารนี้เป็นของโมดูล `job_order` รุ่นแรก (`/api/modules/job-orders`)
> ซึ่ง **ถูกแทนที่แล้ว** ด้วย Service Job Order v2 (`/api/v1/job-orders`, Group → Vessel → Project → Job)
> — ดู [`LEGACY_SUPPORT_PROCESS.md`](LEGACY_SUPPORT_PROCESS.md) §9–13

---

## สารบัญ

1. [ภาพรวมระบบ](#1-ภาพรวมระบบ)
2. [โครงสร้างโฟลเดอร์ และ "ของอยู่ตรงไหน"](#2-โครงสร้างโฟลเดอร์-และของอยู่ตรงไหน)
3. [เริ่มงานครั้งแรก (Setup)](#3-เริ่มงานครั้งแรก-setup)
4. [Anatomy ของ 1 request](#4-anatomy-ของ-1-request)
5. [Flow: Authentication & Authorization](#5-flow-authentication--authorization)
6. [Flow: Master data (warehouse / SKU / supplier)](#6-flow-master-data)
7. [Flow: Inventory (balance / adjust / issue / transfer)](#7-flow-inventory)
8. [Flow: Purchase (PR → PO → GR → stock)](#8-flow-purchase)
9. [Flow: HRM Leave (ขอลา → อนุมัติ → แจ้งเตือน)](#9-flow-hrm-leave)
10. [Flow: Job Order / Data Center / Reports](#10-flow-job-order--data-center--reports)
11. [Playbook: เริ่มงานกับแต่ละส่วน](#11-playbook-เริ่มงานกับแต่ละส่วน)
12. [ตารางอ้างอิง: endpoint ↔ ไฟล์ ↔ ตาราง DB](#12-ตารางอ้างอิง)
13. [ข้อควรระวัง / กับดักที่เจอมาแล้ว](#13-ข้อควรระวัง)

---

## 1. ภาพรวมระบบ

```
┌──────────────────────────┐        ┌───────────────────────────────────────────┐
│ central-api-frontend     │        │ rust-backend (central-api)                │
│ React 19 + Vite + antd 6 │        │ Axum 0.7 + SeaORM 0.12                    │
│                          │        │                                           │
│  pages ──► hooks ──► api │  HTTP  │  router ─► middleware ─► handler           │
│                 service ─┼───────►│              ─► application service       │
│                          │  JSON  │              ─► domain (entities/rules)  │
└──────────────────────────┘        │              ─► repository (SeaORM)      │
                                    │                        │                  │
                                    └────────────────────────┼──────────────────┘
                                                             ▼
                                                    PostgreSQL 16
```

**หลักการแบ่งชั้น (ทุก module เหมือนกันหมด)**

| ชั้น | หน้าที่ | ห้ามทำ |
|---|---|---|
| `presentation/rest` | รับ HTTP, แปลง DTO, map error → status code | ห้ามใส่ business rule |
| `application` | use case / orchestration / transaction | ห้ามเขียน SQL |
| `domain` | entity, value object, invariant, error | ห้ามรู้จัก HTTP/DB |
| `infrastructure/db` | SeaORM entity + repository | ห้ามใส่ business rule |

**ผลลัพธ์ที่ได้**: เปลี่ยน UI ได้โดยไม่แตะ domain, เปลี่ยน DB ได้โดยไม่แตะ domain, และ business rule ถูกบังคับที่จุดเดียว

---

## 2. โครงสร้างโฟลเดอร์ และ "ของอยู่ตรงไหน"

```
workspace/                                  ← ไฟล์ที่ root ไม่ได้อยู่ใน repo ใด
├── README.md
├── docker-compose.yml                       ← postgres + api + frontend
├── central-api-frontend/                    ← repo 2 (React 19 + Vite + antd 6)
└── rust-backend/                            ← repo 1 (ไฟล์นี้อยู่ใน repo นี้)
    ├── docs/                                ← เอกสารกลาง (อยู่ใน repo นี้ ✅)
    │   ├── PROCESS_FLOW.md                  ← ไฟล์นี้
    │   ├── WORK_PLAN.md                     ← แผนงาน + สถานะ + สิ่งที่ตัดสินใจค้าง
    │   ├── ERP_OVERVIEW.md
    │   └── plans/                           ← แผนตอนออกแบบ (inventory / hrm)
    ├── .env / .env.example                  ← DATABASE_URL, JWT_SECRET (ห้าม commit .env)
    ├── openapi.yaml                         ← สัญญา API (54 path)
    ├── migration/src/                       ← schema ทั้งหมด (เรียงตาม timestamp)
    ├── scripts/
    │   ├── seed_demo.sql                    ← ข้อมูลตัวอย่าง (warehouse/SKU/user/leave)
    │   ├── smoke_auth.sh                    ← 401 / 403 / role guard
    │   ├── smoke_inventory.sh               ← adjust / idempotency / issue / transfer / 409
    │   └── smoke_hrm.sh                     ← ขอลา → อนุมัติ 2 ระดับ → แจ้งเตือน
    └── src/
        ├── main.rs                          ← ประกอบทุกอย่าง: config, DB, router, middleware
        ├── auth.rs                          ← JWT + middleware
        ├── users.rs                         ← ตาราง users (credential อยู่ใน DB)
        ├── config.rs                        ← อ่าน env
        ├── orchestrator.rs                  ← /api/reports/*
        ├── bin/hash_password.rs             ← CLI สร้าง password hash
        ├── common/                          ← ของที่ใช้ร่วม (RequestUser, password hashing)
        └── modules/<ชื่อ>/
            ├── src/domain/                  entity + repository trait + error
            ├── src/application/             service (use case) + DTO/command
            ├── src/infrastructure/          db entity + repository impl
            └── src/presentation/            rest handler + router
```

**map ชื่อ**: `modules/purchase` ↔ `api/purchaseService.ts` ↔ `hooks/usePurchase.ts` ↔ `components/Inventory/{Inbound,drawers}`

---

## 3. เริ่มงานครั้งแรก (Setup)

### 3.1 สิ่งที่ต้องมี
- Rust 1.80+ , Node 20+ , Docker (หรือ PostgreSQL 16 local), `psql`, `jq`, `curl`

### 3.2 ครั้งแรกเท่านั้น — สร้าง secret

```bash
# จำเป็น: API จะไม่ยอม start ถ้า JWT_SECRET ว่าง/สั้นกว่า 32 ตัว/เป็นค่า placeholder
export JWT_SECRET=$(openssl rand -hex 32)
echo "JWT_SECRET=$JWT_SECRET" >> .env    # หรือแก้ใน .env ที่มีอยู่
```

### 3.3 วิธีที่เร็วที่สุด (ทั้งระบบผ่าน Docker)

```bash
export JWT_SECRET=$(openssl rand -hex 32)
docker compose up -d --build

# migration รันอัตโนมัติตอน API start (Migrator::up)
# ใส่ข้อมูลตัวอย่าง + user 5 บัญชี
psql "postgres://postgres:postgres@localhost:5433/central_api" \
     -f scripts/seed_demo.sql

curl -s localhost:8080/health          # {"status":"healthy"}
open http://localhost:3000             # frontend (nginx proxy /api → api:8080)
```

### 3.4 วิธี dev แยกส่วน (แก้โค้ดแล้ว reload เร็ว)

```bash
# terminal 1 — backend (ต้องมี Postgres ที่ .env ชี้ไป)
cd rust-backend
export JWT_SECRET=$(openssl rand -hex 32)
CARGO_TARGET_DIR=/home/sandboxuser/workspace/target cargo run
# ⚠️ ถ้าเป็น 9p/drvfs mount ให้ใช้ CARGO_TARGET_DIR ชี้ไป ext4 เสมอ ไม่งั้นเจอ os error 22

# terminal 2 — frontend
cd ../central-api-frontend
npm install          # ครั้งแรก
npm run dev          # http://localhost:5173 (VITE_API_URL=http://localhost:8080)
```

### 3.5 บัญชีทดสอบ (อยู่ใน `users` table หลัง seed)

| username | password | role | modules | employee |
|---|---|---|---|---|
| `admin` | `admin123` | admin | ทั้งหมด | — (ต้องส่ง `X-Employee-Id` เมื่อใช้ HRM) |
| `inv_mgr` | `inv123` | manager | inventory, warehouse, sku | — |
| `purchase_mgr` | `purchase123` | manager | purchase, supplier | — |
| `hrm_mgr` | `hrm123` | manager | hrm, job_order | EMP-003 (ใช้ HRM ได้ทันที) |
| `readonly` | `read123` | readonly | — | — (อ่านได้ทุก module แต่เขียนไม่ได้) |

### 3.6 เปลี่ยนรหัสผ่าน / เพิ่ม user

**ทางปกติ: หน้า UI** — login เป็น `admin` → เมนู **"ผู้ใช้และสิทธิ์"** (`/users`)
สร้างบัญชี / แก้ role+modules / ตั้งรหัสผ่านใหม่ / ปิดใช้งาน ได้ทั้งหมด
(เรียก `/api/users` ซึ่ง guard ด้วย `role=admin` เท่านั้น)

**ทาง CLI** (กรณีฉุกเฉิน/ยังไม่มี admin):

```bash
cd rust-backend
cargo run --bin hash-password -- 'MyNewStrongPassword'     # ได้ pbkdf2-sha256$...
psql "$DATABASE_URL" -c "UPDATE users SET password_hash='<hash>' WHERE username='admin';"
```

### 3.7 ลำดับการตรวจสอบหลัง setup

```bash
./scripts/smoke_auth.sh        # auth/authz 6 ขั้น
./scripts/smoke_inventory.sh   # adjust / idempotency / issue / transfer / 409
./scripts/smoke_hrm.sh         # leave flow (ต้อง seed ก่อน)
```

---

## 4. Anatomy ของ 1 request

ตัวอย่าง: กดปุ่ม "เบิกจ่ายสินค้า" ในหน้า Outbound

```
[UI] components/Inventory/Outbound/Outbound.tsx
  └─ form.submit → inventoryService.issueStock({...})
        │
        ▼
[api] api/inventoryService.ts
  └─ axiosInstance.post('/api/v1/inventory/issue', body)
        ├─ interceptor: แนบ Authorization: Bearer <token> (จาก localStorage)
        └─ interceptor: แนบ X-Idempotency-Key: <uuid>  (POST/PUT/PATCH)
        │
        ▼
[backend] main.rs → protected_routes
  ├─ require_auth      : ตรวจ JWT → ใส่ AuthUser + common::RequestUser
  ├─ require_module    : path /api/v1/inventory ⇒ module "inventory"
  │                      token ต้องมี module นี้ (หรือ admin / readonly+GET)
        │
        ▼
[presentation] inventory/.../rest/stock_handler.rs :: issue_stock
  ├─ อ่าน X-Idempotency-Key + actor จาก header
  └─ เรียก stock_service::issue(&db, IssueRequest, key, actor)
        │
        ▼
[application] inventory/.../application/stock_service.rs :: issue()
  ├─ validate quantity > 0
  ├─ สร้าง StockReference::issue(...)   (transaction_type="Issue", prefix="ISS")
  └─ เรียก adjust(quantity = -qty, reference)
        │
        ▼
[application] stock_service::adjust()
  ├─ db.begin()
  ├─ ถ้ามี idempotency_key และเคยบันทึกแล้ว → คืนผลเดิม (replay) ไม่บวก/ลบซ้ำ
  ├─ SELECT … FOR UPDATE inventory_levels (ล็อกแถว)
  ├─ ถ้ายอดจะติดลบ → StockError::InsufficientStock (HTTP 409)
  ├─ update inventory_levels (quantity, version+1)
  ├─ insert inventory_transactions (ledger)
  └─ db.commit()
        │
        ▼
[infrastructure] inventory/.../db/stock.rs  (SeaORM entity)
        │
        ▼
PostgreSQL: inventory_levels, inventory_transactions
        │
        ▼
[กลับขึ้นไป] 201 → { inventory: {...}, message } → UI แสดง remaining + refetch ตาราง
```

**List endpoint ทั้งหมดคืน envelope มาตรฐาน** (`common::pagination::Page`)

```json
{ "data": [ ... ], "total": 42, "page": 1, "page_size": 20, "total_pages": 3 }
```

- query ที่ใช้ได้ทุก list: `?page=1&page_size=20` (`page` เริ่มที่ 1, `page_size` clamp 1..100, default 20)
- ฝั่ง Rust: `PageQuery` (flatten เข้า query struct เดิม) → `Pagination` → `.offset()` / `.limit()`
- ฝั่ง UI: `api/*Service.ts` คืน `Page<T>` → hook เก็บ `data/total/page` แล้วผูกกับ `Table.pagination`

**จุดที่คนแก้บ่อย**

| ต้องการแก้อะไร | ไปที่ |
|---|---|
| เพิ่ม/แก้ field ที่รับจาก UI | DTO ใน `application/*_request` หรือ `application/dto.rs` + `api/*Service.ts` |
| เพิ่ม business rule | `application/<service>.rs` หรือ `domain/` ถ้าเป็น invariant ของ entity |
| เพิ่มคอลัมน์ DB | `migration/src/m_*.rs` (ใหม่) + entity + mapper |
| เปลี่ยน status code / error message | `presentation/rest/handler.rs` (`IntoResponse`) |
| เปลี่ยนสิทธิ์การเข้าถึง | `src/auth.rs` → `module_for_path()` |

---

## 5. Flow: Authentication & Authorization

### 5.1 Login

```
POST /api/auth/login {username, password}
   │
   ├─ users::find_active_by_username(db, username)      → ไม่พบ/is_active=false → 401
   ├─ common::password::verify_password(pw, hash)        → ผิด → 401
   │     (PBKDF2-HMAC-SHA256, 210k รอบ, เทียบแบบ constant-time)
   ├─ employee_id = user.employee_id ?? จับคู่จาก employee_number/email
   ├─ create_token_with_employee(...)  → Claims{sub, role, modules, employee_id, exp}
   └─ UPDATE users.last_login_at
   ▼
200 { token, token_type, role, modules, employee_id }
   └─ frontend เก็บ localStorage: auth_token / user_role / username / user_modules / employee_id
```

### 5.2 ทุก request หลังจากนั้น

```
Authorization: Bearer <token>
   │
require_auth (middleware)
   ├─ path เป็น public? (/health, /api, /api/auth/login, OPTIONS) → ผ่านเลย
   ├─ ไม่มี header / รูปแบบผิด        → 401 UNAUTHORIZED
   ├─ token หมดอายุ                   → 401 TOKEN_EXPIRED
   ├─ signature ผิด                   → 401 INVALID_TOKEN
   └─ ผ่าน → extensions: AuthUser(Claims) + RequestUser{username, role, modules, employee_id}
   │
require_module (middleware)
   ├─ path → module (purchase / inventory / hrm / job_order / data_center / warehouse / sku / supplier)
   │    • /api/v1/inventory  และ  /api/modules/inventory  → module "inventory" (ทั้งคู่)
   ├─ path ไม่ถูกแมป → ผ่าน (เฉพาะ endpoint ที่ล็อกอินแล้วก็พอ เช่น /api/auth/me)
   ├─ module = "_users" (/api/users/*)  → admin เท่านั้น, นอกนั้น 403
   ├─ module = "_reports" (/api/reports/*) → admin / readonly / มี module ใดก็ได้
   ├─ admin            → ผ่านทุก module
   ├─ modules มีค่านั้น → ผ่าน
   ├─ role=readonly + method=GET → ผ่าน
   └─ นอกนั้น → 403 MODULE_ACCESS_DENIED
```

> ⚠️ บทเรียน: `/api/modules/inventory` (legacy CRUD) เคยไม่ถูกแมปใน `module_for_path()`
> → ผู้ใช้ที่ไม่มีสิทธิ์ก็เรียก POST/DELETE ได้ ตอนนี้แมปแล้วและมี unit test
> (`test_legacy_inventory_path_is_guarded`) — **เพิ่ม route ใหม่ต้องเพิ่ม mapping ด้วยเสมอ**

### 5.3 HRM รู้ว่า "ฉันคือพนักงานคนไหน"

```
RequestUser.employee_id (จาก token)
   ├─ มี → ใช้ค่านั้น
   ├─ ไม่มี + role=admin → ใช้ header X-Employee-Id หรือ ?employee_id=/?approver_id= (acting on behalf)
   └─ ไม่มี + ไม่ใช่ admin → 403 NOT_AUTHORIZED (ไม่อนุญาตให้เดา "พนักงานคนแรก")
```

### 5.4 Permission 2 ชั้น (module ที่ API + page/action ที่ UI)

**ชั้นที่ 1 — API (บังคับจริง)**: `src/auth.rs` → `require_module`

```
users.modules (JSON) ──login──> Claims.modules ──> can_access(module)
                                     │
                       admin ผ่านหมด · readonly GET ได้ทุก module
```

**ชั้นที่ 2 — UI (แค่ประสบการณ์ใช้งาน ไม่ใช่ security)**

| ไฟล์ | หน้าที่ |
|---|---|
| `components/shared/PermissionProvider.tsx` | ยิง `GET /api/auth/me` ครั้งเดียวต่อ session, cache ลง localStorage, ให้ค่า `isAdmin / isReadonly / canWrite / canAccess` |
| `hooks/usePermission.ts` | hook อ่านค่าข้างบน (ไม่มี provider → fallback = อ่านอย่างเดียว) |
| `components/shared/RequireModule.tsx` | guard ระดับ route: `<RequireModule module="hrm">` / `<RequireModule adminOnly>` → 403 Result แทนการปล่อยให้หน้าว่าง |
| `usePermission().canWrite` | ซ่อนปุ่มเขียน (readonly เห็นข้อมูลแต่ไม่มีปุ่ม) — ซ่อนแค่ UI, backend ยังกัน 403 |

```
canAccess(module) = isAdmin || isReadonly || modules.includes(module)
canWrite          = ยังโหลดไม่เสร็จ? false : role !== 'readonly'
```

**หน้าจัดการผู้ใช้** (admin): `/users` → `components/Users/UsersPage.tsx` →
`/api/users` (module crate `src/modules/users/`)

```
GET    /api/users            list (+ page/search/active_only)
GET    /api/users/meta       roles + module keys ให้ UI สร้างตัวเลือก
POST   /api/users            สร้างบัญชี (hash PBKDF2 ฝั่ง server)
PUT    /api/users/:id        แทนที่ role/modules/is_active
PUT    /api/users/:id/password
DELETE /api/users/:id        ปิดใช้งาน (soft delete)
```

กติกาที่ service บังคับ (ไม่ใช่แค่ซ่อนปุ่ม):
- ห้ามปิดบัญชี/ถอดสิทธิ์ admin ของตัวเอง → `409 CANNOT_MODIFY_SELF`
- ต้องเหลือ admin ที่ active ≥ 1 คน → `409 LAST_ADMIN`
- role ต้องอยู่ใน `admin|manager|user|readonly`, module ต้องอยู่ใน `KNOWN_MODULES` → `400`

### 5.5 เริ่มงานกับ auth ยังไง

1. อ่าน `src/auth.rs` (ทั้งไฟล์ ~380 บรรทัด) — Claims, middleware, `module_for_path`
2. ถ้าจะเพิ่ม module ใหม่: เพิ่มใน `Claims.modules` ตอน login (มาจาก `users.modules` แล้ว) + เพิ่ม mapping ใน `module_for_path()`
3. ถ้าจะเพิ่ม role ใหม่: แก้ `Claims::{is_admin,is_readonly,can_access}` + seed user
4. ทดสอบ: `./scripts/smoke_auth.sh` (ต้องมี DB)

---

## 6. Flow: Master data

(Route: `/api/v1/warehouses`, `/api/v1/skus`, `/api/v1/suppliers` — module `warehouse` / `sku` / `supplier`)

```
GET  /api/v1/warehouses?active_only=true&page=1&page_size=20
  → handler.list_warehouses → service → repository.find_all(filter, page)
  → 200 { data: [...], total, page, page_size }

POST /api/v1/warehouses {code, name, address?}
  → validate (code ซ้ำ → 409) → insert → 201 { warehouse: {...} }

GET|PUT|DELETE /api/v1/warehouses/:id
  → GET คืน entity ตรง ๆ (ไม่ห่อ envelope), DELETE → 204
```

**จุดสำคัญ**: `getById` ของ 3 service ฝั่ง frontend คืน entity ตรง ๆ (ไม่ใช่ `{warehouse}`) — ตรงกับ backend
การสร้างต้องมี `code` ไม่ซ้ำ (unique ที่ DB → `RepositoryError::Duplicate` → 409)

**เริ่มงานยังไง**: ทำตาม warehouse เป็นแม่แบบ → `modules/warehouse/{domain,application,infrastructure,presentation}` + `api/warehouseService.ts` + `hooks/useWarehouse.ts` + หน้า `components/MasterData/*`

---

## 7. Flow: Inventory

โมดูลนี้มี 2 ชั้น: **ข้อมูลหลัก** (`inventory_levels` = ยอดคงเหลือต่อ SKU+คลัง) และ **ledger** (`inventory_transactions` = ประวัติเคลื่อนไหวทุกครั้ง)

### 7.1 อ่านยอด / ประวัติ

```
GET /api/v1/inventory?sku_id=&warehouse_id=&page=&page_size=
  → { data: InventoryBalanceDto[], total, page, page_size, total_pages }
     โดยแต่ละแถว: { inventory:{quantity,reserved,reorder,version}, sku_code, warehouse_code, ... }

GET /api/v1/inventory/transactions?sku_id=&warehouse_id=&transaction_type=&page=&page_size=
  → ledger (ใช้ transaction_type=Issue เพื่อดูเฉพาะการเบิกจ่าย)
```

### 7.2 ปรับยอด (`POST /api/v1/inventory/adjust`)

```
{sku_id, warehouse_id, quantity(มีเครื่องหมาย), reason, notes?}
  → quantity = 0            → 400
  → reason ว่าง             → 400
  → idempotency_key ซ้ำ     → คืนผลเดิม (replay)
  → ยอดจะติดลบ              → 409 INSUFFICIENT_STOCK
  → สำเร็จ → UPDATE level + INSERT transaction(reference_type=MANUAL_ADJUSTMENT)
```

### 7.3 เบิกจ่าย (`POST /api/v1/inventory/issue`) — Outbound

```
{sku_id, warehouse_id, quantity(ต้อง > 0), reason,
 reference_type?, reference_id?, reference_number?, notes?}
  → ใช้กลไกเดียวกับ adjust แต่ qty = -quantity
  → ledger: transaction_type="Issue", prefix "ISS", reference_type=<ที่ส่งมา หรือ ISSUE>
  → 201 { inventory, message }
```

หน้า UI: `components/Inventory/Outbound/Outbound.tsx` → `inventoryService.issueStock()` → ตารางอ่านจาก ledger `transaction_type=Issue`

### 7.4 โอนคลัง (`POST /api/v1/inventory/transfer`)

```
{from_warehouse_id, to_warehouse_id, items:[{sku_id, quantity}], notes?}
  → ล็อกแถวทั้งสองคลังตามลำดับ warehouse_id (กัน deadlock)
  → ต้นทางไม่พอ → 409
  → ledger: TransferOut (ต้นทาง) + TransferIn (ปลายทาง)
```

### 7.5 เริ่มงานกับ inventory ยังไง

1. อ่าน `stock_service.rs` — `adjust()` คือหัวใจ (transaction + lock + idempotency) `issue()`/`transfer()` เรียกใช้ต่อ
2. entity ที่ `infrastructure/db/stock.rs` (`levels`, `transactions`, `skus`, `warehouses`)
3. route ที่ `presentation/rest/stock_handler.rs` (`v1_routes()`)
4. กติกาที่ DB บังคับเพิ่ม: unique `(sku_id, warehouse_id)`, `CHECK quantity >= 0`, unique `idempotency_key` (migration `m20240102_000001`)
5. ทดสอบ: `./scripts/smoke_inventory.sh`

---

## 8. Flow: Purchase

### 8.1 วงจรเอกสาร

```mermaid
flowchart LR
    PR[ใบขอซื้อ PR<br/>PENDING] -->|PUT :id/approve| PRA[PR APPROVED]
    PRA -->|POST /orders| PO[ใบสั่งซื้อ PO<br/>DRAFT]
    PO -->|PUT :id/status CONFIRMED| POC[PO CONFIRMED]
    POC -->|POST /receipts| GR[ใบรับสินค้า GR]
    GR -->|อัปเดต received_quantity| PO2{ครบทุกบรรทัด?}
    PO2 -->|ไม่ครบ| PART[PARTIALLY_RECEIVED]
    PO2 -->|ครบ| REC[RECEIVED]
    GR -->|post เข้า ledger| STOCK[(inventory_levels)]
```

### 8.2 สร้าง PR

```
GET  /api/v1/purchase/requisitions?status=&page=&page_size=
  → { data, total, page, page_size, total_pages }     (เหมือน orders/receipts)

POST /api/v1/purchase/requisitions
{ requester_id, requester_name, department?, notes?,
  line_items:[{sku_id, warehouse_id, requested_quantity, unit?, notes?}] }
 → service: gen เลข PR-YYYYMMDD-NNNN → domain validate → repo.save_pr()
 → repo: BEGIN; insert header; insert line items; COMMIT
 → 201 PurchaseRequisitionResponse
```

### 8.3 สร้าง PO

```
POST /api/v1/purchase/orders
{ pr_id?, supplier_id?, supplier_name, supplier_contact?, warehouse_id,
  order_date(YYYY-MM-DD), expected_delivery_date?, notes?,
  line_items:[{sku_id, ordered_quantity, unit_price, unit?}] }
 → total_amount = Σ(unit_price × ordered_quantity)
 → 201 PurchaseOrderResponse
```

### 8.4 รับสินค้า (GR) — **จุดที่สต็อกขยับ**

```
POST /api/v1/purchase/receipts
{ po_id?, warehouse_id, received_by, notes?,
  line_items:[{sku_id, received_quantity, unit?, condition_notes?}] }
   │
   ├─ 1) repo.save_gr()                        → insert goods_receipt + gr_line_item
   ├─ 2) post_receipt_to_stock()  (ถ้า service มี db)
   │     ทุกลายการ → stock_service::adjust(+qty,
   │        reference = GOODS_RECEIPT/gr.id,
   │        idempotency_key = "{gr_number}:{sku_id}")
   │     ⇒ ยอดใน inventory_levels เพิ่ม + ledger มี GoodsReceipt
   └─ 3) apply_receipt_to_po()
         บวก received_quantity ต่อ SKU → ถ้าครบทุกบรรทัด = RECEIVED + received_at
         ถ้าไม่ครบ = PARTIALLY_RECEIVED
```

**เริ่มงานกับ purchase ยังไง**
1. entity 6 ตัวอยู่ที่ `purchase/infrastructure/db/entity.rs`
2. repository (12 method) ที่ `purchase/infrastructure/db/mod.rs`
3. service + การเชื่อมสต็อกที่ `purchase/application/service.rs` (`create_gr`, `post_receipt_to_stock`, `apply_receipt_to_po`)
4. route 12 เส้นที่ `purchase/presentation/rest/handler.rs`
5. UI: `components/Inventory/{Inbound,drawers/CreatePRDrawer,CreatePODrawer,GoodsReceiptDrawer}` → `api/purchaseService.ts`
6. **ระวัง**: เลขเอกสารใช้ `rand` → ชนกันแล้วได้ 500 (ค้างใน WORK_PLAN §6 ข้อ 2)

---

## 9. Flow: HRM Leave

### 9.1 ขอลา (employee)

```
POST /api/modules/hrm/leave-requests
{ leave_type_id, start_date, end_date, total_days, reason?, contact_*, assigned_person_id? }
   │
   ├─ ตรวจ leave type มีจริง + is_active
   ├─ ตรวจ min_days_notice          → ไม่ผ่าน 400 MIN_NOTICE_NOT_MET
   ├─ ตรวจ max_consecutive_days     → ไม่ผ่าน 400 MAX_CONSECUTIVE_DAYS
   ├─ LeaveRequest::new()           → validate end>=start, total_days<=วันทำการ
   ├─ ตรวจช่วงวันทับซ้อน (PENDING/APPROVED) → 409 OVERLAPPING_LEAVE
   ├─ หา approver list
   │    ├─ approval_chains (active + effective ตามวันนี้) → [(level, approver_id)]
   │    └─ ไม่มี chain → ใช้ assigned_person_id (ระดับเดียว) / ไม่มีเลย → 400
   ├─ ensure_balance(employee, type, year)  (สร้างจาก leave_types.default_days ถ้ายังไม่มี)
   ├─ balance.add_pending(total_days)   → available ลดลงทันที (จอง)
   ├─ INSERT leave_requests (status=PENDING)
   ├─ INSERT leave_approvals (ระดับละแถว, status=PENDING)
   └─ INSERT notifications → ผู้อนุมัติคนแรก (APPROVAL_REQUIRED)
```

### 9.2 อนุมัติ (approver) — ทีละระดับ

```
POST /api/modules/hrm/approvals/{request_id}/approve {comments?}
   │  (ApprovalService::approve → BEGIN transaction)
   ├─ SELECT … FOR UPDATE leave_requests          (ล็อกคำขอ)
   ├─ ต้อง status=PENDING
   ├─ find leave_approvals by (request, approver) → ต้องมีและ status=PENDING
   ├─ SELECT FOR UPDATE leave_balances
   ├─ balance.consume_pending(total_days)   ← pending → used (ไม่เช็ค available ซ้ำ)
   ├─ UPDATE leave_approvals = APPROVED + decision_at
   ├─ ถ้าทุกระดับ APPROVED
   │     → request.status = APPROVED + processed_at/by
   │     → notification(LEAVE_APPROVED) ถึงพนักงาน
   │     → 200 {status: "APPROVED"}
   └─ ถ้ายังไม่ครบ
         → notification(APPROVAL_REQUIRED) ถึงผู้อนุมัติระดับถัดไป
         → 200 {status: "PARTIALLY_APPROVED"}
```

### 9.3 ไม่อนุมัติ / ยกเลิก

```
POST .../reject {reason}
  → FOR UPDATE request → ต้อง PENDING
  → balance.release_pending(total_days)   (คืนวันให้พนักงาน)
  → approval = REJECTED, request = REJECTED + rejection_reason
  → notification(LEAVE_REJECTED)

DELETE /api/modules/hrm/leave-requests/{id}   (เจ้าของเท่านั้น)
  → ต้อง PENDING → request.cancel() → balance.cancel_pending() → status=CANCELLED
  ⚠️ ใบที่ APPROVED แล้วยกเลิกไม่ได้ (ยังไม่คืน used_days) — ค้างใน WORK_PLAN §6 ข้อ 9
```

### 9.4 แจ้งเตือน

```
GET  /notifications?unread_only=true
GET  /notifications/unread-count          → { count }
PUT  /notifications/{id}/read
PUT  /notifications/read-all              → 204
```

### 9.5 UI

`components/Hrm/Hrm.tsx` — 5 แท็บ (ยอดวันลา / คำขอของฉัน / รออนุมัติ / ประวัติ / แจ้งเตือน) + `drawers/CreateLeaveDrawer.tsx`
ข้อมูลทั้งหมดผ่าน `hooks/useLeave.ts` → `api/hrmService.ts`

**เริ่มงานกับ HRM ยังไง**
1. domain: `hrm/src/domain/{leave_type,leave_balance,leave_request,leave_approval,notification}.rs` — invariant อยู่ที่นี่ (`add_pending`, `consume_pending`, `cancel`, `approve`)
2. repository trait: `hrm/src/domain/repository.rs` (6 trait) → impl ที่ `infrastructure/db/repository.rs`
3. use case: `application/leave_service.rs` (ขอลา/ยกเลิก/แจ้งเตือน) + `application/approval_service.rs` (อนุมัติ/ไม่อนุมัติ)
4. handler 21 route: `presentation/rest/handler.rs`
5. กติกา DB: `m20240102_000002_hrm_constraints.rs`

---

## 10. Flow: Job Order / Data Center / Reports

### 10.1 Job Order — วงจรงานครบ (module `job_order`)

**โครงสร้าง**: มี application service แล้ว (`JobOrderService`) — handler ไม่แตะ repository ตรง ๆ

```
domain/entity.rs        JobOrder + JobOrderStatus + Priority
                        ├─ new()/with_description()   validate title, status = pending
                        ├─ update_details()           แก้ title/description/priority
                        └─ change_status()            บังคับ state machine
application/service.rs  list / get / create / update / change_status / delete
                        └─ ตรวจเลขซ้ำ (find_by_order_number) ก่อน insert
infrastructure/         SeaORM model `job_orders` + repository (list/status filter, update)
presentation/rest/      handler 6 route + map error → 400/404/409
```

**State machine**

```
                 ┌──────────────────────────────► cancelled
                 │                                   ▲
   pending ──────┴──► in_progress ──────────────────┘
                          │
                          └──────► completed

เปลี่ยนจาก completed / cancelled ต่อไม่ได้ (409 INVALID_STATUS_TRANSITION)
```

**Endpoint**

| Method | Path | ผล |
|---|---|---|
| GET | `/api/modules/job-orders?status=` | list (เรียงใหม่→เก่า, กรองสถานะได้) |
| POST | `/api/modules/job-orders` | สร้าง → `201`, status = `pending`, เลขซ้ำ → `409` |
| GET | `/api/modules/job-orders/:id` | ดูใบเดียว |
| PUT | `/api/modules/job-orders/:id` | แก้ title/description/priority (เฉพาะ pending/in_progress) |
| PUT | `/api/modules/job-orders/:id/status` | เปลี่ยนสถานะตาม state machine |
| POST | `/api/modules/job-orders/:id/issues` | เบิกอะไหล่ → ตัดสต็อกจริง (atomic) |
| GET | `/api/modules/job-orders/:id/issues` | ประวัติเบิก/คืนของใบงาน |
| POST | `/api/modules/job-orders/:id/returns` | คืนอะไหล่ → เพิ่มสต็อกกลับ (คืนเกินที่เบิกไม่ได้) |
| GET | `/api/modules/job-orders/employees` | พนักงานที่มอบหมายงานได้ (dropdown) |
| DELETE | `/api/modules/job-orders/:id` | ลบ (`404` ถ้าไม่มี) |

**Flow: สร้าง → เริ่ม → ปิด**

```
UI (components/JobOrder/JobOrder.tsx)
  │  1) กด "สร้างใบสั่งงาน" → POST /api/modules/job-orders
  │       body {order_number, title, description?, priority}
  ▼
require_auth → require_module("job_order")
  ▼
JobOrderService::create
  ├─ JobOrder::with_description(...)     title ว่าง → 400 INVALID_TITLE
  ├─ find_by_order_number() ซ้ำ?         → 400 VALIDATION_ERROR
  └─ repo.save()                          → INSERT job_orders (status=pending)
  ▼
201 JobOrderResponse {id, order_number, title, description, status, priority,
                      created_at, updated_at}
  ▼
UI แสดงปุ่มตาม ALLOWED_TRANSITIONS[status] (ซ่อนปุ่มที่ไม่ valid)

 2) กด ▶ "เริ่มงาน"   → PUT /:id/status {"status":"in_progress"}
      change_status() ตรวจ transition → UPDATE status + updated_at
      ปุ่มที่เหลือเปลี่ยนเป็น "ปิดงาน" / "ยกเลิก"
 3) กด ✓ "ปิดงาน"     → PUT /:id/status {"status":"completed"} → จบ (แก้/เปลี่ยนต่อไม่ได้)
 3') กด ⛔ "ยกเลิก"   → PUT /:id/status {"status":"cancelled"}
```

**Error ที่ frontend ต้องรับ**

| HTTP | code | เกิดเมื่อ |
|---|---|---|
| 400 | `INVALID_TITLE` | title ว่าง/มีแต่ช่องว่าง |
| 400 | `VALIDATION_ERROR` | เลขที่ซ้ำ, สถานะที่ไม่รู้จัก |
| 404 | `NOT_FOUND` | ไม่พบ id |
| 409 | `INVALID_STATUS_TRANSITION` | กระโดดข้ามสถานะ (เช่น pending → completed) หรือแก้ใบที่จบแล้ว |
| 409 | `INSUFFICIENT_STOCK` | เบิกอะไหล่เกินยอดคงเหลือ (ไม่ตัดอะไรเลย) |
| 400 | `VALIDATION_ERROR` | เบิกจากใบที่จบ/ยกเลิกแล้ว, SKU ซ้ำ, จำนวน ≤ 0 |

**Flow: เบิกอะไหล่ให้ใบสั่งงาน (ตัดสต็อกจริง)**

```
UI: ปุ่ม 🛒 "เบิกอะไหล่" (เฉพาะใบที่ pending / in_progress)
    → drawer: เลือกคลัง + หลายบรรทัด (SKU, จำนวน) + เหตุผล/หมายเหตุ
    → POST /api/modules/job-orders/:id/issues
        { warehouse_id, items:[{sku_id, quantity}], reason?, notes? }
  ▼
JobOrderService::issue_materials
  ├─ เช็คสถานะใบงาน (completed/cancelled → 400)
  └─ inventory::stock_service::issue_batch(...)        ★ ธุรกรรมเดียว
       ├─ validate: items ไม่ว่าง, ไม่มี SKU ซ้ำ, qty > 0
       ├─ BEGIN
       ├─ idempotent replay ถ้า X-Idempotency-Key เคยใช้
       ├─ SELECT … FOR UPDATE inventory_levels เรียงตาม sku_id (กัน deadlock)
       ├─ ตรวจสต็อกให้ครบ **ทุกบรรทัดก่อน** → ถ้าขาดแม้บรรทัดเดียว = ไม่ตัดเลย
       ├─ UPDATE ระดับสต็อก + INSERT ledger ต่อบรรทัด
       │     transaction_type=Issue, reference_type=JOB_ORDER,
       │     reference_id=<job_order.id>, reference_number=<order_number>
       └─ COMMIT
  ▼
201 [{sku_id, sku_code, sku_name, warehouse_code, quantity_after}]
  ▼
drawer รีเฟรชตาราง "อะไหล่ที่เบิกไปแล้ว" (GET /:id/issues) + ตารางใบงานรีเฟรช
```

**อ่านประวัติการเบิก**

| Method | Path | ผล |
|---|---|---|
| GET | `/api/modules/job-orders/:id/issues` | รายการที่เบิกไปแล้ว (อ่านจาก `inventory_transactions` ที่ `reference_type=JOB_ORDER`) |

**หมายเหตุสิทธิ์**: endpoint นี้อยู่ใต้ module `job_order` — ผู้ใช้ที่มี `job_order`
แต่ไม่มี `inventory` ก็เบิกได้ (ตัดสต็อกผ่าน service ภายใน ไม่ได้เรียก API ข้าม module)
ถ้าองค์กรต้องการแยกสิทธิ์ "เบิกของ" ออก ต้องเพิ่ม guard เฉพาะเส้นนี้

**Flow: คืนอะไหล่ (Return)**

```
UI: ปุ่ม ↩ "คืนอะไหล่" (ใบที่ไม่ถูกยกเลิก) → drawer โหมด return
    → POST /api/modules/job-orders/:id/returns
        { warehouse_id, items:[{sku_id, quantity}], reason?, notes? }
  ▼
JobOrderService::return_materials
  ├─ ใบ cancelled → 400
  └─ inventory::stock_service::return_batch(...)      ★ ธุรกรรมเดียว
       ├─ BEGIN
       ├─ ตรวจ "คืนเกินยอดที่เบิก" จาก ledger ของเอกสารนี้
       │     (ผลรวม Issue − Return ต่อ SKU) → เกิน = 400
       ├─ lock inventory_levels เรียงตาม sku_id
       ├─ UPDATE quantity += , version + 1
       ├─ INSERT ledger: transaction_type=Return, quantity เป็นบวก
       └─ COMMIT
  ▼
201 [{sku_code, quantity_after}]
```

**ผู้รับผิดชอบ & กำหนดเสร็จ**

| field | ที่มา | กติกา |
|---|---|---|
| `assignee_id` | `employees.id` (อ่านอย่างเดียวจากตารางของ module hrm) | FK `ON DELETE SET NULL` — พนักงานลาออกใบงานไม่หาย |
| `assignee_name` | เติมจาก `employees` ตอนตอบ response | query ชื่อครั้งเดียวต่อชุด (ไม่ N+1) |
| `due_date` | วันที่ (ระดับวัน) | ตั้งย้อนหลังไม่ได้ (400), UI แสดงป้าย "เลยกำหนด" เมื่อเลยวันและงานยังไม่จบ |

**ที่ยังไม่ผูกกัน**

- pagination ฝั่ง server (list ใบงานคืนทั้งหมด)

### 10.2 Data Center (`/api/modules/data-centers`)

```
GET    /            → DataCenter[] (มี usage_percentage = current_usage / capacity)
POST   /            ← {name, location, capacity}
GET    /:id , DELETE /:id
```
UI: `components/DataCenter/DataCenter.tsx` (การ์ดสรุปความจุ + progress bar ต่อแถว)

### 10.3 Reports (`/api/reports/*`, guard พิเศษ = `_reports`)

```
GET /system-overview | /inventory | /job-orders | /data-centers | /hrm
```
`orchestrator.rs` รวมข้อมูลข้าม module — หน้า UI ยังเป็น placeholder (P2.1)

## 11. Playbook: เริ่มงานกับแต่ละส่วน

### A. เพิ่ม endpoint ใหม่ (backend)

```
1.  ออกแบบ contract ก่อน → จดใน openapi.yaml (paths + schema)
2.  domain:   ถ้ามี invariant ใหม่ → เพิ่ม method ใน domain entity
3.  repo:     ถ้าต้อง query ใหม่ → เพิ่ม method ใน trait + impl (SeaORM)
4.  app:      เขียน use case ใน application/<service>.rs (ใส่ transaction ถ้าเขียนหลายตาราง)
5.  handler:  เพิ่ม route + handler ใน presentation/rest/handler.rs (map error → status)
6.  wire:     ถ้าเป็น router ใหม่ → nest ใน src/main.rs (ใต้ protected_routes)
7.  auth:     ถ้า path ใหม่ อยู่นอก prefix เดิม → เพิ่มใน auth::module_for_path()
8.  check:    cargo check --workspace   (+ cargo test ถ้าแตะ domain)
9.  smoke:    เพิ่ม curl ใน scripts/smoke_*.sh
```

### B. เพิ่มหน้า UI ใหม่ (frontend)

```
1.  api/<x>Service.ts        ← type ให้ตรง DTO ของ backend (ระวัง envelope: บางตัว array เปล่า)
2.  hooks/use<X>.ts          ← state + fetch/create + error state
3.  components/<X>/<X>.tsx   ← ตาราง + modal/drawer (ใช้ antd + lucide icons)
4.  App.tsx                  ← เพิ่ม <Route> แบบ lazy (import() เพื่อคง code-split)
5.  layout/AppLayout.tsx     ← เพิ่มเมนู (key = path)
6.  check: npx tsc -b && npm run build
```

### C. เพิ่มตาราง/คอลัมน์ DB

```
1.  migration ใหม่: migration/src/m<YYYYMMDD>_<seq>_<ชื่อ>.rs
      - trait MigrationName { fn name }  ← ต้อง unique
      - up()/down() ใช้ SchemaManager
      - ถ้าต้อง rename table ของเดิม ให้ใส่ #[iden = "..."] ที่ enum
2.  ลงทะเบียนใน migration/src/lib.rs (เรียงต่อท้าย)
3.  เพิ่ม/แก้ SeaORM entity ใน modules/*/infrastructure/db/*.rs
4.  แก้ mapper (model ↔ domain) ใน repository
5.  cargo check → รัน migrate (start API จะ up ให้อัตโนมัติ) → psql ตรวจ
⚠️  migration ที่รันไปแล้วห้ามแก้ย้อนหลัง ให้เพิ่มไฟล์ใหม่เสมอ
```

### D. เปลี่ยนสิทธิ์ / role

```
src/auth.rs:
  Claims::can_access()      ← กติกา module
  require_module()          ← กติกา readonly / path → module
  module_for_path()         ← เพิ่ม prefix ใหม่
users table:
  UPDATE users SET modules='["hrm","inventory"]'::jsonb WHERE username='hrm_mgr';
  (token เก่ายังใช้ modules เดิมจนหมดอายุ → login ใหม่)
```

### E. Debug ปัญหา "เรียก API ไม่ผ่าน"

```
401 → login แล้วหรือยัง / token หมดอายุ (exp 24h) / .env JWT_SECRET เปลี่ยนหรือเปล่า
403 MODULE_ACCESS_DENIED → token ไม่มี module นั้น (login ใหม่หลังแก้ users.modules)
403 NOT_AUTHORIZED (HRM) → user ไม่มี employee_id และไม่ใช่ admin → seed/ผูก employee หรือใช้ hrm_mgr
404 relation does not exist → migration ยังไม่รัน / ชื่อตารางใน entity ไม่ตรง migration
409 → business rule (สต็อกติดลบ / วันลาทับซ้อน / ซ้ำ unique)
500 → ดู log ฝั่ง API (tracing) ; ถ้าเป็น "duplicate key" = unique constraint ทำงานถูก (เช่น เลขเอกสารชนกัน)
```

---

## 12. ตารางอ้างอิง

### 12.1 endpoint ↔ module ↔ ไฟล์

| Endpoint group | Module (สิทธิ์) | Handler | ตาราง DB หลัก |
|---|---|---|---|
| `/api/auth/*` | — (public เฉพาะ login) | `main.rs` | `users` |
| `/api/v1/warehouses` | `warehouse` | `modules/warehouse/.../rest/handler.rs` | `warehouses` |
| `/api/v1/skus` | `sku` | `modules/sku/.../rest/handler.rs` | `skus` |
| `/api/v1/suppliers` | `supplier` | `modules/supplier/.../rest/handler.rs` | `suppliers` |
| `/api/v1/inventory` | `inventory` | `inventory/.../rest/stock_handler.rs` | `inventory_levels`, `inventory_transactions` |
| `/api/v1/transfers` | `inventory` | `modules/transfer/.../rest/handler.rs` | `warehouse_transfers` |
| `/api/v1/purchase/*` | `purchase` | `modules/purchase/.../rest/handler.rs` | `purchase_requisition/order`, `goods_receipt`, line items |
| `/api/modules/hrm/*` | `hrm` | `modules/hrm/.../rest/handler.rs` | `employees`, `leave_*`, `approval_chains`, `notifications` |
| `/api/modules/job-orders` | `job_order` | `modules/job_order/.../rest/handler.rs` | `job_orders` |
| `/api/modules/data-centers` | `data_center` | `modules/data_center/.../rest/handler.rs` | `data_centers` |
| `/api/reports/*` | `inventory` | `src/orchestrator.rs` | (อ่านข้ามตาราง) |

### 12.2 หน้าจอ ↔ hook ↔ service

| หน้า (route) | component | hook | service |
|---|---|---|---|
| `/dashboard` | `Dashboard/Dashboard.tsx` | — | `/api/reports/system-overview` |
| `/inventory` | `Inventory/Inventory.tsx` | `useInventory`, `useTransfer` | `inventoryService`, `transferService` |
| `/hrm` | `Hrm/Hrm.tsx` | `useLeave` | `hrmService` |
| `/job-orders` | `JobOrder/JobOrder.tsx` | `useJobOrders` | `jobOrderService` |
| `/data-centers` | `DataCenter/DataCenter.tsx` | `useDataCenters` | `dataCenterService` |
| (ในหน้า Inventory) รับเข้า | `Inventory/Inbound/Inbound.tsx` | `usePurchase` | `purchaseService` |
| (ในหน้า Inventory) เบิกจ่าย | `Inventory/Outbound/Outbound.tsx` | — | `inventoryService.getTransactions/issueStock` |

### 12.3 migration ที่มีอยู่ (เรียงตามลำดับรัน)

```
m20240101_000001_create_inventory_table          inventory_items (legacy)
m20240101_000001_create_warehouse_table          warehouses
m20240101_000002_create_sku_table                skus
m20240101_000002_create_job_order_table          job_orders
m20240101_000003_create_inventory_level_table    inventory_levels
m20240101_000003_create_data_center_table        data_centers
m20240101_000004_create_supplier_table           suppliers
m20240101_000004_create_employee_table           employees
m20240101_000005_create_purchase_tables          purchase_requisition/order + line items
m20240101_000006_create_goods_receipt_...        goods_receipt + gr_line_item + inventory_transactions
m20240101_000007_create_warehouse_transfer_...   warehouse_transfers
m20240101_000010_create_leave_tables             leave_types/balances/requests/approvals
m20240101_000011_create_notification_table       notifications
m20240101_000012_create_approval_chain_table     approval_chains
m20240102_000001_stock_constraints               unique/check ของสต็อก
m20240102_000002_hrm_constraints                 unique ของ leave
m20240103_000001_create_users_table              users
```

---

## 13. ข้อควรระวัง

### กับดักที่เจอมาแล้วจริงในโปรเจกต์นี้

| อาการ | สาเหตุ | บทเรียน |
|---|---|---|
| ทุก query fail `relation does not exist` | migration สร้างชื่อตารางเอกพจน์ แต่ entity ประกาศพหูพจน์ | ตั้งชื่อตารางให้ตรงกันเสมอ; ใช้ `#[iden = "..."]` เมื่อต้องแก้ |
| `PUT/DELETE /:id` ไม่ match (404) | axum 0.7 ใช้ `:id` ไม่ใช่ `{id}` | path param ของ axum 0.7 = `:name` |
| API "ทำงาน" แต่ข้อมูลไม่ถูกบันทึก | repository เป็น stub `Ok(())` / `Ok(vec![])` | เวลา review ให้เปิด file repository ดูจริง ไม่ดูแค่ route |
| อนุมัติลาไม่ผ่านเสมอ | เช็ค `can_deduct()` กับยอดที่ถูกจองไปแล้ว | คิดเรื่อง state transition (pending → used) ให้ครบ |
| frontend โดน CORS block | `CORS_ALLOWED_HEADERS` ไม่มี header ที่ frontend ส่ง (`X-Request-Time`) | เพิ่ม header ใหม่ใน `.env` ด้วยเสมอ |
| API ไม่ยอม start | `JWT_SECRET` ว่าง/สั้น/เป็น placeholder | ต้อง `export JWT_SECRET=$(openssl rand -hex 32)` |
| `cargo` panic `os error 22` | build บน 9p/drvfs mount | `CARGO_TARGET_DIR=<ext4 path>` |
| เลขเอกสาร PR/PO/GR ชนกัน → 500 | ใช้ `rand()` สร้างเลข | ควรใช้ DB sequence (ค้างใน WORK_PLAN §6) |

### กฎที่ควรยึด

1. **อย่า commit `.env`** — ตอนนี้ untrack แล้ว แต่ `JWT_SECRET` เก่ายังอยู่ใน git history → ควร rotate
2. **อย่าแก้ migration ที่รันไปแล้ว** — เพิ่มไฟล์ใหม่เสมอ
3. **เขียนหลายตาราง = ต้องอยู่ใน transaction เดียว** (ดูตัวอย่าง `stock_service::adjust`, `repo.save_po`)
4. **write ที่รับ retry ได้ ต้องมี idempotency key** (adjust / issue / GR)
5. **error ต้อง map เป็น HTTP ที่สื่อความหมาย** — อย่าปล่อยเป็น 500 หมด
6. **ตัวเลข stock/วันลาใช้ `Decimal`** ไม่ใช่ float ในชั้น domain
7. **frontend type ต้องตรง envelope ของ backend** — บาง endpoint คืน array เปล่า ไม่มี `{data:...}`

---

## ภาคผนวก: คำสั่งที่ใช้บ่อย

```bash
# backend
cd rust-backend
CARGO_TARGET_DIR=/home/sandboxuser/workspace/target cargo check --workspace
CARGO_TARGET_DIR=/home/sandboxuser/workspace/target cargo run
cargo run --bin hash-password -- 'MyPassword'
psql "$DATABASE_URL" -c '\dt'                    # ดูตารางทั้งหมด
psql "$DATABASE_URL" -f scripts/seed_demo.sql    # seed ซ้ำได้ (idempotent)

# frontend
cd ../central-api-frontend
npx tsc -b
npm run build
npm run dev

# smoke (ต้องมี DB + API รันอยู่)
./scripts/smoke_auth.sh
./scripts/smoke_inventory.sh
./scripts/smoke_hrm.sh

# login เร็ว ๆ เพื่อ debug
TOKEN=$(curl -s -X POST localhost:8080/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"admin123"}' | jq -r .token)
curl -s "localhost:8080/api/v1/inventory?page=1&page_size=20" -H "Authorization: Bearer $TOKEN" | jq '.total, .data[0]'
```
