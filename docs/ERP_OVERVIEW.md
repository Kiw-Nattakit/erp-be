# ERP System Overview - Central API

ระบบ ERP นี้เป็นระบบจัดการธุรกิจครบวงจร พัฒนาด้วย **Rust Backend** + **React Frontend** มีโครงสร้างแบบ Modular DDD (Domain-Driven Design)

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Central API ERP                          │
├─────────────────────────────────────────────────────────────┤
│  Frontend (React + Ant Design + Vite)     Port: 3000        │
│  └── Dashboard, Inventory, HRM, Reports                       │
├─────────────────────────────────────────────────────────────┤
│  Backend (Rust + Axum)                  Port: 8080          │
│  └── Modules: Inventory, Job Order, HRM, Data Center, etc.  │
├─────────────────────────────────────────────────────────────┤
│  PostgreSQL 16                         Port: 5433           │
└─────────────────────────────────────────────────────────────┘
```

---

## 📦 Backend Modules (Rust)

| Module | Description |
|--------|-------------|
| **Inventory** | จัดการสินค้าคงคลัง, SKU, Warehouse, ledger + write-off |
| **Job Order (v2)** | ใบงานบริการ: `Group → Company → Vessel → Project → Job` + master data (จังหวัด/ท่าเรือ/ผลิตภัณฑ์/SN/ผู้ติดต่อ) + report + วัสดุ/ต้นทุน + recurrence · ตาราง `service_*` · path `/api/v1/*` (โมดูล `job_orders` เดิมถูกลบแล้ว) |
| **HRM** | จัดการพนักงาน, วันลา, การอนุมัติ |
| **Data Center** | จัดการศูนย์ข้อมูล |
| **Purchase** | จัดการการซื้อ, ผู้จัดจำหน่าย |
| **Transfer** | จัดการการโอนย้ายสินค้าระหว่างคลัง |
| **Warehouse** | จัดการคลังสินค้า |

### Backend Directory Structure

```
rust-backend/
├── src/
│   ├── main.rs           # Entry point
│   ├── auth.rs           # Authentication
│   ├── config.rs         # Configuration
│   ├── orchestrator.rs   # Module orchestration
│   ├── common/           # Shared utilities
│   └── modules/          # DDD Modules
│       ├── inventory/    # Inventory (application/domain/infrastructure/presentation)
│       ├── job_order/
│       ├── hrm/
│       ├── data_center/
│       ├── purchase/
│       ├── sku/
│       ├── supplier/
│       ├── transfer/
│       └── warehouse/
└── migration/            # Database migrations
```

---

## 🖥️ Frontend Modules (React)

| Component | Description |
|-----------|-------------|
| **Dashboard** | แดชบอร์ดหลัก, Metrics, Activity |
| **Inventory** | จัดการสินค้าคงคลัง |
| **JobOrder** | จัดการใบสั่งงาน |
| **DataCenter** | จัดการศูนย์ข้อมูล |
| **Hrm** | จัดการ HR (พนักงาน, วันลา) |
| **Reports** | รายงานต่างๆ |
| **MasterData** | ข้อมูลหลัก |
| **Login** | ระบบล็อกอิน JWT |

### Frontend Directory Structure

```
central-api-frontend/
├── src/
│   ├── App.tsx           # Main app
│   ├── main.tsx         # Entry point
│   ├── api/             # API services
│   │   ├── axiosInstance.ts
│   │   ├── inventoryService.ts
│   │   ├── purchaseService.ts
│   │   ├── skuService.ts
│   │   ├── supplierService.ts
│   │   ├── transferService.ts
│   │   └── warehouseService.ts
│   ├── components/      # UI Components
│   │   ├── Dashboard/
│   │   ├── DataCenter/
│   │   ├── Hrm/
│   │   ├── Inventory/
│   │   ├── JobOrder/
│   │   ├── Login/
│   │   ├── MasterData/
│   │   ├── Reports/
│   │   └── shared/
│   ├── hooks/            # Custom React hooks
│   ├── layout/            # Layout components
│   ├── types/             # TypeScript types
│   └── styles/            # CSS styles
└── package.json
```

---

## 🗄️ Database Tables

| Table | Description |
|-------|-------------|
| `inventory` | ตารางสินค้าคงคลัง |
| `warehouse` | คลังสินค้า |
| `sku` | รหัสสินค้า |
| `inventory_level` | ระดับสินค้าคงคลัง |
| `job_order` | ใบสั่งงาน |
| `data_center` | ศูนย์ข้อมูล |
| `employee` | พนักงาน |
| `supplier` | ผู้จัดจำหน่าย |
| `purchase_*` | ตารางการซื้อ (purchase_order, purchase_order_item) |
| `goods_receipt` | การรับสินค้า |
| `inventory_transaction` | รายการเคลื่อนไหวสินค้า |
| `warehouse_transfer` | การโอนย้ายสินค้าระหว่างคลัง |
| `leave_*` | ตารางวันลา (leave_request, leave_balance, leave_policy, leave_type) |
| `notification` | การแจ้งเตือน |
| `approval_chain` | สายอนุมัติ |

---

## 🔐 Authentication

ระบบใช้ **JWT Authentication**

### Demo Users

| Username | Password | Role |
|----------|----------|------|
| admin | admin123 | Admin |
| inv_mgr | inv123 | Inventory Manager |
| hrm_mgr | hrm123 | HR Manager |
| readonly | read123 | Read Only |

---

## 🔌 API Endpoints

### Authentication
```
POST /api/auth/login
Body: {"username": "admin", "password": "admin123"}
```

### Inventory
```
GET    /api/inventory          # List items
POST   /api/inventory          # Create item
GET    /api/inventory/{id}     # Get item
PATCH  /api/inventory/{id}     # Update item
DELETE /api/inventory/{id}     # Delete item
```

### Job Orders (v2 — `/api/v1/job-orders`)
```
GET    /api/v1/job-orders/tree         # Working Tree: Group ▸ Company ▸ Vessel ▸ Project ▸ Job
GET    /api/v1/job-orders              # list (paginated)
POST   /api/v1/job-orders              # สร้างใบงาน/แผน
GET    /api/v1/job-orders/:id          # detail + report + materials + cost
POST   /api/v1/job-orders/:id/submit   # (รวม approve/start/complete/suspend/…)
```
> path `/api/modules/job-orders` และ `/api/job-orders` เป็นของโมดูล **legacy ที่ถูกลบแล้ว** — อย่าใช้
> flow เต็มดูที่ [`PROCESS_FLOW.md` §10.1](PROCESS_FLOW.md) และ [`LEGACY_SUPPORT_PROCESS.md`](LEGACY_SUPPORT_PROCESS.md)

### Data Centers
```
GET    /api/data-centers       # List data centers
POST   /api/data-centers       # Create data center
```

### Reports (Read-only)
```
GET /api/reports/system-overview
GET /api/reports/inventory
GET /api/reports/job-orders
GET /api/reports/data-centers
GET /api/reports/hrm
```

---

## 🚀 Quick Start

```bash
# Start all services
docker compose up -d --build

# Check logs
docker compose logs -f

# Stop services
docker compose down
```

### Service URLs

| Service | URL |
|---------|-----|
| Frontend | http://localhost:3000 |
| Backend API | http://localhost:8080 |
| Health Check | http://localhost:8080/health |
| PostgreSQL | localhost:5433 |

---

## ✨ Features

| Feature | Description |
|---------|-------------|
| 🎨 **Luxury Dark Theme** | UI สวยงามระดับพรีเมียม |
| 📊 **Real-time Dashboard** | แดชบอร์ดแสดงผลแบบ Real-time |
| 📦 **Inventory Management** | จัดการสินค้าคงคลังครบวงจร |
| 📋 **Job Orders** | จัดการใบสั่งผลิต/ใบสั่งงาน |
| 🖥️ **Data Centers** | จัดการศูนย์ข้อมูล |
| 👥 **HRM Module** | จัดการทรัพยากรบุคคล, วันลา, การอนุมัติ |
| 📈 **Reports** | รายงานระบบต่างๆ |
| 🔐 **JWT Auth** | ระบบรักษาความปลอดภัย |
| 📱 **Responsive Design** | รองรับทุกอุปกรณ์ |

---

## 🛠️ Tech Stack

### Backend
- **Language**: Rust
- **Framework**: Axum
- **Database**: PostgreSQL 16
- **Architecture**: Domain-Driven Design (DDD)

### Frontend
- **Framework**: React 18 + TypeScript
- **Build Tool**: Vite
- **UI Library**: Ant Design
- **HTTP Client**: Axios

### Infrastructure
- **Container**: Docker & Docker Compose
- **Web Server**: Nginx
