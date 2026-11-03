# Inventory Management System Specification

## 1. โครงสร้างไฟล์ (File Structure)

### Backend - Rust (DDD Architecture)

```text
inventory-service/
├── migration/                      # SeaORM Migration Crate
│   ├── src/
│   │   ├── m20240101_000001_create_warehouse_table.rs
│   │   ├── m20240101_000002_create_sku_table.rs
│   │   ├── m20240101_000003_create_inventory_level_table.rs
│   │   ├── m20240101_000004_create_pr_table.rs
│   │   ├── m20240101_000005_create_po_table.rs
│   │   ├── m20240101_000006_create_goods_receipt_table.rs
│   │   ├── m20240101_000007_create_inventory_transaction_table.rs
│   │   └── lib.rs
│   └── Cargo.toml
├── src/
│   ├── main.rs                     # Entry point, DI wiring, migration runner
│   ├── config.rs                   # Environment variables & app config
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── sku/
│   │   │   ├── mod.rs
│   │   │   ├── entity.rs           # SKU struct, SKUCode value object
│   │   │   ├── error.rs            # SkuDomainError enum
│   │   │   └── repository.rs       # SkuRepository trait
│   │   ├── warehouse/
│   │   │   ├── mod.rs
│   │   │   ├── entity.rs           # Warehouse struct
│   │   │   ├── error.rs            # WarehouseDomainError enum
│   │   │   └── repository.rs      # WarehouseRepository trait
│   │   ├── inventory/
│   │   │   ├── mod.rs
│   │   │   ├── entity.rs           # InventoryLevel, InventoryTransaction structs
│   │   │   ├── value_objects.rs    # Quantity, TransactionType enums
│   │   │   ├── error.rs            # InventoryDomainError enum
│   │   │   └── repository.rs       # InventoryRepository trait
│   │   ├── purchase/
│   │   │   ├── mod.rs
│   │   │   ├── entity.rs           # PurchaseRequisition, PurchaseOrder, GoodsReceipt structs
│   │   │   ├── value_objects.rs    # PRStatus, POStatus, GRStatus enums
│   │   │   ├── error.rs            # PurchaseDomainError enum
│   │   │   └── repository.rs       # PurchaseRepository trait
│   │   └── events/
│   │       ├── mod.rs
│   │       ├── inventory_events.rs # Domain events (StockAdjusted, GoodsReceived, etc.)
│   │       └── purchase_events.rs  # Domain events (PRCreated, POCreated, etc.)
│   ├── application/
│   │   ├── mod.rs
│   │   ├── sku/
│   │   │   ├── commands.rs         # CreateSkuCommand, UpdateSkuCommand
│   │   │   ├── queries.rs          # GetSkuQuery, ListSkusQuery
│   │   │   └── services.rs         # SkuService (use cases)
│   │   ├── warehouse/
│   │   │   ├── commands.rs         # CreateWarehouseCommand
│   │   │   ├── queries.rs          # GetWarehouseQuery, ListWarehousesQuery
│   │   │   └── services.rs         # WarehouseService (use cases)
│   │   ├── inventory/
│   │   │   ├── commands.rs         # AdjustStockCommand, TransferStockCommand, ReceiveGoodsCommand, IssueStockCommand
│   │   │   ├── queries.rs          # GetInventoryBalanceQuery, GetInventoryByWarehouseQuery, GetTransactionHistoryQuery
│   │   │   └── services.rs         # InventoryService (use cases)
│   │   └── purchase/
│   │       ├── commands.rs         # CreatePRCommand, ApprovePRCommand, CreatePOCommand, CreateGRCommand
│   │       ├── queries.rs          # GetPRQuery, GetPOQuery, GetGRQuery, ListPRQuery, ListPOQuery
│   │       └── services.rs         # PurchaseService (use cases)
│   ├── infrastructure/
│   │   ├── mod.rs
│   │   ├── db/
│   │   │   ├── mod.rs
│   │   │   ├── entity/             # SeaORM ActiveModel definitions
│   │   │   │   ├── sku_entity.rs
│   │   │   │   ├── warehouse_entity.rs
│   │   │   │   ├── inventory_level_entity.rs
│   │   │   │   ├── pr_entity.rs
│   │   │   │   ├── po_entity.rs
│   │   │   │   ├── goods_receipt_entity.rs
│   │   │   │   └── transaction_entity.rs
│   │   │   ├── repository/         # Repository implementations
│   │   │   │   ├── sku_repo.rs
│   │   │   │   ├── warehouse_repo.rs
│   │   │   │   ├── inventory_repo.rs
│   │   │   │   └── purchase_repo.rs
│   │   │   └── connection.rs       # Database connection setup
│   │   └── event_bus/
│   │       ├── mod.rs
│   │       └── in_memory_event_bus.rs  # Simple in-memory event bus implementation
│   └── presentation/
│       ├── mod.rs
│       ├── rest/
│       │   ├── mod.rs
│       │   ├── sku_handler.rs      # GET/POST /api/v1/skus
│       │   ├── warehouse_handler.rs # GET/POST /api/v1/warehouses
│       │   ├── inventory_handler.rs # GET /api/v1/inventory, POST /api/v1/inventory/adjust
│       │   └── purchase_handler.rs  # POST /api/v1/pr, /api/v1/po, /api/v1/gr
│       └── graphql/
│           ├── mod.rs
│           ├── schema.rs           # GraphQL schema definition
│           ├── sku_resolver.rs
│           ├── warehouse_resolver.rs
│           ├── inventory_resolver.rs
│           └── purchase_resolver.rs
└── Cargo.toml
```

### Frontend - React (Vite + TypeScript)

```text
inventory-frontend/
├── src/
│   ├── index.tsx                   # App router entry point
│   ├── components/
│   │   ├── Inventory/               # Feature Root: Inventory Management
│   │   │   ├── Inventory.tsx        # Main page entry
│   │   │   ├── Dashboard/           # Dashboard overview section
│   │   │   │   └── Dashboard.tsx
│   │   │   ├── Inbound/            # Inbound features section
│   │   │   │   ├── Inbound.tsx
│   │   │   │   ├── ManualAdjustment/
│   │   │   │   │   └── ManualAdjustment.tsx
│   │   │   │   ├── PurchaseRequisition/
│   │   │   │   │   └── PurchaseRequisition.tsx
│   │   │   │   ├── PurchaseOrder/
│   │   │   │   │   └── PurchaseOrder.tsx
│   │   │   │   └── GoodsReceipt/
│   │   │   │       └── GoodsReceipt.tsx
│   │   │   ├── Outbound/           # Outbound features section
│   │   │   │   ├── Outbound.tsx
│   │   │   │   └── StockIssue/
│   │   │   │       └── StockIssue.tsx
│   │   │   ├── InventoryBalance/    # Stock balance section
│   │   │   │   ├── InventoryBalance.tsx
│   │   │   │   └── WarehouseStock/
│   │   │   │       └── WarehouseStock.tsx
│   │   │   └── TransactionLog/      # Transaction history section
│   │   │       └── TransactionLog.tsx
│   │   ├── MasterData/             # Master data management
│   │   │   ├── MasterData.tsx
│   │   │   ├── SKU/
│   │   │   │   └── SKU.tsx
│   │   │   └── Warehouse/
│   │   │       └── Warehouse.tsx
│   │   └── shared/                 # Shared components
│   │       ├── DataTable/
│   │       ├── StockBadge/
│   │       └── WarehouseSelect/
│   ├── layout/
│   │   ├── MainLayout.tsx
│   │   ├── Header.tsx
│   │   └── Sidebar.tsx
│   ├── styles/
│   │   ├── global.css
│   │   ├── theme.ts                # Ant Design tokens
│   │   └── variables.css
│   ├── services/                   # API services
│   │   ├── api.ts                  # Axios instance
│   │   ├── skuService.ts
│   │   ├── warehouseService.ts
│   │   ├── inventoryService.ts
│   │   └── purchaseService.ts
│   ├── hooks/                      # Custom hooks
│   │   ├── useInventory.ts
│   │   ├── useSKU.ts
│   │   ├── useWarehouse.ts
│   │   └── usePurchase.ts
│   └── types/                      # TypeScript types
│       ├── sku.ts
│       ├── warehouse.ts
│       ├── inventory.ts
│       └── purchase.ts
├── package.json
└── vite.config.ts
```

---

## 2. Dependencies

### Backend (Cargo.toml)

```toml
[dependencies]
# Web Framework
axum = "0.7"
tokio = { version = "1", features = ["full"] }
tower = "0.4"
tower-http = { version = "0.5", features = ["cors", "trace"] }

# GraphQL
async-graphql = "7"
async-graphql-axum = "7"

# Database
sea-orm = { version = "0.12", features = ["runtime-tokio-rustls", "macros", "postgres"] }
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono"] }

# Utilities
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
thiserror = "1"
anyhow = "1"
tracing = "0.1"
tracing-subscriber = "0.3"

[dev-dependencies]
tokio-test = "0.4"
mockall = "0.12"
```

### Frontend (package.json)

```json
{
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "react-router-dom": "^6.22.0",
    "antd": "^5.14.0",
    "@ant-design/icons": "^5.2.6",
    "lucide-react": "^0.330.0",
    "axios": "^1.6.7",
    "dayjs": "^1.11.10"
  },
  "devDependencies": {
    "@types/react": "^18.2.55",
    "@types/react-dom": "^18.2.19",
    "@vitejs/plugin-react": "^4.2.1",
    "typescript": "^5.3.3",
    "vite": "^5.1.0",
    "tailwindcss": "^3.4.1",
    "autoprefixer": "^10.4.17"
  }
}
```

---

## 3. Database Schema (PostgreSQL)

### 3.1 Warehouse Table
```sql
CREATE TABLE warehouses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(50) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    address TEXT,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
```

### 3.2 SKU Table
```sql
CREATE TABLE skus (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sku_code VARCHAR(100) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    unit VARCHAR(50) NOT NULL DEFAULT 'PCS',
    category VARCHAR(100),
    -- ฟิลด์สำหรับ Inventory Management (จาก Feedback #1)
    reorder_point NUMERIC(18, 4) DEFAULT 0,         -- จุดสั่งซื้อใหม่
    safety_stock NUMERIC(18, 4) DEFAULT 0,           -- สต็อกสำรองขั้นต่ำ
    --
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Data Validation Rules for SKU (จาก Feedback #10)
COMMENT ON COLUMN skus.sku_code IS 'Format: ^[A-Z0-9-]{3,20}$ (Uppercase alphanumeric, 3-20 chars)';
COMMENT ON COLUMN skus.reorder_point IS 'Trigger reorder when stock falls below this level';
COMMENT ON COLUMN skus.safety_stock IS 'Minimum stock level to prevent stockout';
```

### 3.3 Inventory Level Table
```sql
CREATE TABLE inventory_levels (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sku_id UUID NOT NULL REFERENCES skus(id),
    warehouse_id UUID NOT NULL REFERENCES warehouses(id),
    quantity NUMERIC(18, 4) NOT NULL DEFAULT 0,
    reserved_quantity NUMERIC(18, 4) NOT NULL DEFAULT 0,
    reorder_point NUMERIC(18, 4) DEFAULT 0,
    version BIGINT NOT NULL DEFAULT 0,  -- Optimistic locking
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(sku_id, warehouse_id),
    -- Schema Constraint: ป้องกัน Negative Stock (จาก Feedback #4)
    CONSTRAINT chk_quantity_non_negative CHECK (quantity >= 0),
    CONSTRAINT chk_reserved_non_negative CHECK (reserved_quantity >= 0),
    CONSTRAINT chk_available_not_exceed CHECK (quantity - reserved_quantity >= 0)
);

-- Data Validation Rules for Inventory Level
COMMENT ON COLUMN inventory_levels.quantity IS 'Must be >= 0 (enforced by CHECK constraint)';
COMMENT ON COLUMN inventory_levels.reserved_quantity IS 'Quantity reserved for pending orders';
COMMENT ON COLUMN inventory_levels.version IS 'Optimistic lock version for concurrent updates';
```

### 3.4 Suppliers Table (จาก Feedback #2)
```sql
CREATE TABLE suppliers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    supplier_code VARCHAR(50) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    contact_person VARCHAR(255),
    email VARCHAR(255),
    phone VARCHAR(50),
    address TEXT,
    tax_id VARCHAR(20),
    payment_terms VARCHAR(100),
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Data Validation Rules for Supplier
COMMENT ON COLUMN suppliers.supplier_code IS 'Format: ^[A-Z0-9-]{3,20}$';
COMMENT ON COLUMN suppliers.email IS 'Must be valid email format';
COMMENT ON COLUMN suppliers.tax_id IS 'Tax identification number (13 digits for Thailand)';
```

### 3.5 Purchase Requisition Table
```sql
CREATE TABLE purchase_requisitions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pr_number VARCHAR(50) UNIQUE NOT NULL,
    requester_id VARCHAR(100) NOT NULL,
    requester_name VARCHAR(255) NOT NULL,
    department VARCHAR(100),
    status VARCHAR(50) NOT NULL DEFAULT 'DRAFT',
    requested_at TIMESTAMPTZ DEFAULT NOW(),
    approved_at TIMESTAMPTZ,
    approved_by VARCHAR(100),
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Data Validation Rules for PR
COMMENT ON COLUMN purchase_requisitions.pr_number IS 'Format: PR-YYYYMMDD-NNNN';
```

### 3.6 Purchase Requisition Line Items Table
```sql
CREATE TABLE pr_line_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pr_id UUID NOT NULL REFERENCES purchase_requisitions(id) ON DELETE CASCADE,
    sku_id UUID NOT NULL REFERENCES skus(id),
    warehouse_id UUID NOT NULL REFERENCES warehouses(id),
    requested_quantity NUMERIC(18, 4) NOT NULL,
    unit VARCHAR(50) NOT NULL DEFAULT 'PCS',
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW()
);
```

### 3.7 Purchase Order Table
```sql
CREATE TABLE purchase_orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    po_number VARCHAR(50) UNIQUE NOT NULL,
    pr_id UUID REFERENCES purchase_requisitions(id),
    supplier_id UUID REFERENCES suppliers(id),  -- เชื่อมกับตาราง suppliers (จาก Feedback #2)
    supplier_name VARCHAR(255) NOT NULL,
    supplier_contact VARCHAR(255),
    warehouse_id UUID NOT NULL REFERENCES warehouses(id),
    status VARCHAR(50) NOT NULL DEFAULT 'DRAFT',
    order_date DATE NOT NULL,
    expected_delivery_date DATE,
    received_at TIMESTAMPTZ,
    total_amount NUMERIC(18, 4) DEFAULT 0,
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Data Validation Rules for PO
COMMENT ON COLUMN purchase_orders.po_number IS 'Format: PO-YYYYMMDD-NNNN';
COMMENT ON COLUMN purchase_orders.expected_delivery_date IS 'Must be >= order_date';
```

### 3.8 Purchase Order Line Items Table
```sql
CREATE TABLE po_line_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    po_id UUID NOT NULL REFERENCES purchase_orders(id) ON DELETE CASCADE,
    sku_id UUID NOT NULL REFERENCES skus(id),
    ordered_quantity NUMERIC(18, 4) NOT NULL,
    received_quantity NUMERIC(18, 4) NOT NULL DEFAULT 0,
    unit_price NUMERIC(18, 4) NOT NULL DEFAULT 0,
    unit VARCHAR(50) NOT NULL DEFAULT 'PCS',
    created_at TIMESTAMPTZ DEFAULT NOW()
);
```

### 3.8 Goods Receipt Table
```sql
CREATE TABLE goods_receipts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    gr_number VARCHAR(50) UNIQUE NOT NULL,
    po_id UUID REFERENCES purchase_orders(id),
    warehouse_id UUID NOT NULL REFERENCES warehouses(id),
    received_by VARCHAR(100) NOT NULL,
    received_at TIMESTAMPTZ DEFAULT NOW(),
    status VARCHAR(50) NOT NULL DEFAULT 'RECEIVED',
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
```

### 3.9 Goods Receipt Line Items Table
```sql
CREATE TABLE gr_line_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    gr_id UUID NOT NULL REFERENCES goods_receipts(id) ON DELETE CASCADE,
    sku_id UUID NOT NULL REFERENCES skus(id),
    received_quantity NUMERIC(18, 4) NOT NULL,
    unit VARCHAR(50) NOT NULL DEFAULT 'PCS',
    condition_notes TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW()
);
```

### 3.10 Inventory Transaction (Ledger) Table
```sql
CREATE TABLE inventory_transactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transaction_number VARCHAR(50) UNIQUE NOT NULL,
    transaction_type VARCHAR(30) NOT NULL,
    sku_id UUID NOT NULL REFERENCES skus(id),
    warehouse_id UUID NOT NULL REFERENCES warehouses(id),
    quantity NUMERIC(18, 4) NOT NULL,
    reference_type VARCHAR(50),
    reference_id UUID,
    reference_number VARCHAR(100),
    notes TEXT,
    created_by VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    -- Idempotency Key: ป้องกัน Duplicate Transactions (จาก Feedback #5)
    idempotency_key VARCHAR(100) UNIQUE,
    related_transaction_id UUID  -- สำหรับ Transfer: ชี้ไปที่ transaction คู่
);
```

### 3.11 Warehouse Transfer Table (จาก Feedback #3)
```sql
CREATE TABLE warehouse_transfers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transfer_number VARCHAR(50) UNIQUE NOT NULL,
    from_warehouse_id UUID NOT NULL REFERENCES warehouses(id),
    to_warehouse_id UUID NOT NULL REFERENCES warehouses(id),
    status VARCHAR(30) NOT NULL DEFAULT 'PENDING',
    -- Status: PENDING, IN_TRANSIT, COMPLETED, CANCELLED
    initiated_by VARCHAR(100) NOT NULL,
    approved_by VARCHAR(100),
    initiated_at TIMESTAMPTZ DEFAULT NOW(),
    approved_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    CONSTRAINT chk_different_warehouses CHECK (from_warehouse_id != to_warehouse_id)
);

CREATE TABLE transfer_line_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transfer_id UUID NOT NULL REFERENCES warehouse_transfers(id) ON DELETE CASCADE,
    sku_id UUID NOT NULL REFERENCES skus(id),
    requested_quantity NUMERIC(18, 4) NOT NULL CHECK (requested_quantity > 0),
    transferred_quantity NUMERIC(18, 4) NOT NULL DEFAULT 0 CHECK (transferred_quantity >= 0),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Data Validation Rules for Transfer
COMMENT ON COLUMN warehouse_transfers.transfer_number IS 'Format: TRF-YYYYMMDD-NNNN';
```

### 3.12 Idempotency Keys Table (จาก Feedback #5)
```sql
CREATE TABLE idempotency_keys (
    key VARCHAR(100) PRIMARY KEY,
    endpoint VARCHAR(100) NOT NULL,
    request_hash VARCHAR(64) NOT NULL,  -- SHA256 of request body
    response_status_code INT,
    response_body JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    expires_at TIMESTAMPTZ DEFAULT NOW() + INTERVAL '24 hours'
);
```

---

### 3.13 Database Indexes (Comprehensive - จาก Feedback #6)

#### Primary & Foreign Key Indexes
```sql
-- warehouses
CREATE UNIQUE INDEX idx_warehouses_code ON warehouses(code);

-- skus
CREATE UNIQUE INDEX idx_skus_code ON skus(sku_code);
CREATE INDEX idx_skus_category ON skus(category) WHERE is_active = true;

-- suppliers
CREATE UNIQUE INDEX idx_suppliers_code ON suppliers(supplier_code);
CREATE INDEX idx_suppliers_name ON suppliers(name) WHERE is_active = true;

-- inventory_levels
CREATE UNIQUE INDEX idx_inventory_levels_sku_warehouse ON inventory_levels(sku_id, warehouse_id);
CREATE INDEX idx_inventory_levels_warehouse ON inventory_levels(warehouse_id);
CREATE INDEX idx_inventory_levels_reorder ON inventory_levels(reorder_point) WHERE quantity < reorder_point;

-- purchase_requisitions
CREATE UNIQUE INDEX idx_pr_number ON purchase_requisitions(pr_number);
CREATE INDEX idx_pr_status ON purchase_requisitions(status);
CREATE INDEX idx_pr_requester ON purchase_requisitions(requester_id);
CREATE INDEX idx_pr_created_at ON purchase_requisitions(created_at DESC);

-- pr_line_items
CREATE INDEX idx_pr_items_pr_id ON pr_line_items(pr_id);
CREATE INDEX idx_pr_items_sku ON pr_line_items(sku_id);

-- purchase_orders
CREATE UNIQUE INDEX idx_po_number ON purchase_orders(po_number);
CREATE INDEX idx_po_supplier ON purchase_orders(supplier_id);
CREATE INDEX idx_po_warehouse ON purchase_orders(warehouse_id);
CREATE INDEX idx_po_status ON purchase_orders(status);
CREATE INDEX idx_po_order_date ON purchase_orders(order_date DESC);

-- po_line_items
CREATE INDEX idx_po_items_po_id ON po_line_items(po_id);
CREATE INDEX idx_po_items_sku ON po_line_items(sku_id);

-- goods_receipts
CREATE UNIQUE INDEX idx_gr_number ON goods_receipts(gr_number);
CREATE INDEX idx_gr_po ON goods_receipts(po_id) WHERE po_id IS NOT NULL;
CREATE INDEX idx_gr_warehouse ON goods_receipts(warehouse_id);
CREATE INDEX idx_gr_status ON goods_receipts(status);

-- gr_line_items
CREATE INDEX idx_gr_items_gr_id ON gr_line_items(gr_id);
CREATE INDEX idx_gr_items_sku ON gr_line_items(sku_id);

-- inventory_transactions
CREATE UNIQUE INDEX idx_tx_number ON inventory_transactions(transaction_number);
CREATE INDEX idx_tx_sku ON inventory_transactions(sku_id);
CREATE INDEX idx_tx_warehouse ON inventory_transactions(warehouse_id);
CREATE INDEX idx_tx_type ON inventory_transactions(transaction_type);
CREATE INDEX idx_tx_created_at ON inventory_transactions(created_at DESC);
CREATE INDEX idx_tx_reference ON inventory_transactions(reference_type, reference_id) WHERE reference_id IS NOT NULL;
CREATE UNIQUE INDEX idx_tx_idempotency ON inventory_transactions(idempotency_key) WHERE idempotency_key IS NOT NULL;

-- warehouse_transfers
CREATE UNIQUE INDEX idx_transfer_number ON warehouse_transfers(transfer_number);
CREATE INDEX idx_transfer_status ON warehouse_transfers(status);
CREATE INDEX idx_transfer_from_warehouse ON warehouse_transfers(from_warehouse_id);
CREATE INDEX idx_transfer_to_warehouse ON warehouse_transfers(to_warehouse_id);
CREATE INDEX idx_transfer_created_at ON warehouse_transfers(created_at DESC);

-- transfer_line_items
CREATE INDEX idx_transfer_items_transfer_id ON transfer_line_items(transfer_id);
CREATE INDEX idx_transfer_items_sku ON transfer_line_items(sku_id);

-- idempotency_keys
CREATE INDEX idx_idempotency_expires ON idempotency_keys(expires_at);
```

#### Composite Indexes (Query Optimization)
```sql
-- Inventory balance queries
CREATE INDEX idx_inv_balance_warehouse_sku ON inventory_levels(warehouse_id, sku_id);

-- Transaction history with filters
CREATE INDEX idx_tx_sku_warehouse_time ON inventory_transactions(sku_id, warehouse_id, created_at DESC);
CREATE INDEX idx_tx_type_time ON inventory_transactions(transaction_type, created_at DESC);

-- PO with supplier filter
CREATE INDEX idx_po_supplier_status ON purchase_orders(supplier_id, status);
```

---

## 4. API Endpoints

### 4.0 API Versioning Strategy (จาก Feedback #8)

**Strategy: URL Path Versioning**
- ทุก API จะมี version prefix ที่ URL: `/api/v1/`
- เมื่อมี breaking changes จะเพิ่ม version: `/api/v2/`
- Version จะถูกระบุใน OpenAPI/Swagger specification

**Headers สำหรับ API Clients:**
```
Accept: application/json
Authorization: Bearer <JWT_TOKEN>
X-Idempotency-Key: <UUID>  (Optional, สำหรับ POST requests)
```

**Version Lifecycle:**
- `v1` (Current): Initial release
- `v2` (Planned): Breaking changes will increment

---

### 4.1 SKU Endpoints (REST)

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/skus` | List all SKUs (paginated) |
| GET | `/api/v1/skus/:id` | Get SKU by ID |
| POST | `/api/v1/skus` | Create new SKU |
| PUT | `/api/v1/skus/:id` | Update SKU |
| DELETE | `/api/v1/skus/:id` | Soft delete SKU |

### 4.2 Warehouse Endpoints (REST)

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/warehouses` | List all warehouses |
| GET | `/api/v1/warehouses/:id` | Get warehouse by ID |
| POST | `/api/v1/warehouses` | Create new warehouse |
| PUT | `/api/v1/warehouses/:id` | Update warehouse |
| DELETE | `/api/v1/warehouses/:id` | Soft delete warehouse |

### 4.3 Inventory Endpoints (REST)

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/inventory` | Get inventory balance (filter by warehouse, SKU) |
| GET | `/api/v1/inventory/balance` | Get balance by warehouse (multi-warehouse view) |
| POST | `/api/v1/inventory/adjust` | Manual stock adjustment |
| POST | `/api/v1/inventory/transfer` | Transfer stock between warehouses |
| GET | `/api/v1/inventory/transactions` | Get transaction history |

### 4.4 Purchase Endpoints (REST)

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/v1/purchase-requisitions` | Create PR |
| GET | `/api/v1/purchase-requisitions` | List PRs |
| GET | `/api/v1/purchase-requisitions/:id` | Get PR by ID |
| PUT | `/api/v1/purchase-requisitions/:id/approve` | Approve PR |
| POST | `/api/v1/purchase-orders` | Create PO |
| GET | `/api/v1/purchase-orders` | List POs |
| GET | `/api/v1/purchase-orders/:id` | Get PO by ID |
| PUT | `/api/v1/purchase-orders/:id/status` | Update PO status |
| POST | `/api/v1/goods-receipts` | Create GR (receiving goods) |
| GET | `/api/v1/goods-receipts` | List GRs |
| GET | `/api/v1/goods-receipts/:id` | Get GR by ID |

### 4.5 Outbound Endpoints (REST)

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/v1/outbound/issue` | Issue stock from warehouse |
| POST | `/api/v1/outbound/sales` | Record sales deduction |

### 4.6 Warehouse Transfer Endpoints (REST - Feature แยก จาก Feedback #3)

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/transfers` | List all transfers (filter by status, warehouse) |
| GET | `/api/v1/transfers/:id` | Get transfer by ID |
| POST | `/api/v1/transfers` | Create new transfer request |
| PUT | `/api/v1/transfers/:id/approve` | Approve transfer |
| PUT | `/api/v1/transfers/:id/complete` | Complete transfer (execute stock move) |
| PUT | `/api/v1/transfers/:id/cancel` | Cancel transfer |

**Warehouse Transfer Workflow:**
1. **PENDING**: สร้างคำขอโอนย้าย
2. **IN_TRANSIT**: อนุมัติแล้ว รอดำเนินการ
3. **COMPLETED**: ดำเนินการเสร็จสิ้น (stock ถูกย้ายแล้ว)
4. **CANCELLED**: ยกเลิกคำขอ

### 4.7 Supplier Endpoints (REST)

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/suppliers` | List all suppliers |
| GET | `/api/v1/suppliers/:id` | Get supplier by ID |
| POST | `/api/v1/suppliers` | Create new supplier |
| PUT | `/api/v1/suppliers/:id` | Update supplier |
| DELETE | `/api/v1/suppliers/:id` | Soft delete supplier |

### 4.8 GraphQL Schema (Alternative API)

```graphql
type Query {
  # SKU
  skus(limit: Int, offset: Int): [SKU!]!
  sku(id: ID!): SKU
  
  # Warehouse
  warehouses: [Warehouse!]!
  warehouse(id: ID!): Warehouse
  
  # Inventory
  inventoryBalances(warehouseId: ID, skuId: ID): [InventoryBalance!]!
  inventoryByWarehouse(warehouseId: ID!): [InventoryBalance!]!
  transactionHistory(skuId: ID, warehouseId: ID, limit: Int): [Transaction!]!
  
  # Purchase
  purchaseRequisitions(status: PRStatus): [PurchaseRequisition!]!
  purchaseRequisition(id: ID!): PurchaseRequisition
  purchaseOrders(warehouseId: ID, status: POStatus): [PurchaseOrder!]!
  purchaseOrder(id: ID!): PurchaseOrder
  goodsReceipts(warehouseId: ID): [GoodsReceipt!]!
  goodsReceipt(id: ID!): GoodsReceipt
}

type Mutation {
  # SKU
  createSKU(input: CreateSKUInput!): SKU!
  updateSKU(id: ID!, input: UpdateSKUInput!): SKU!
  
  # Warehouse
  createWarehouse(input: CreateWarehouseInput!): Warehouse!
  updateWarehouse(id: ID!, input: UpdateWarehouseInput!): Warehouse!
  
  # Inventory
  adjustStock(input: AdjustStockInput!): InventoryBalance!
  transferStock(input: TransferStockInput!): [InventoryBalance!]!
  receiveGoods(input: ReceiveGoodsInput!): GoodsReceipt!
  issueStock(input: IssueStockInput!): Transaction!
  
  # Purchase
  createPurchaseRequisition(input: CreatePRInput!): PurchaseRequisition!
  approvePurchaseRequisition(id: ID!): PurchaseRequisition!
  createPurchaseOrder(input: CreatePOInput!): PurchaseOrder!
  updatePurchaseOrderStatus(id: ID!, status: POStatus!): PurchaseOrder!
}
```

---

## 5. Domain Model Design

### 5.1 Domain Entities & Aggregates

#### SKU Entity
```rust
pub struct Sku {
    pub id: Uuid,
    pub sku_code: SkuCode,
    pub name: String,
    pub description: Option<String>,
    pub unit: String,
    pub category: Option<String>,
    // ฟิลด์สำหรับ Inventory Management (จาก Feedback #1)
    pub reorder_point: Quantity,
    pub safety_stock: Quantity,
    //
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Sku {
    pub fn new(sku_code: SkuCode, name: String, unit: String, reorder_point: Quantity, safety_stock: Quantity) -> Result<Self, SkuDomainError>;
    pub fn deactivate(&mut self);
    pub fn update_details(&mut self, name: String, description: Option<String>, category: Option<String>);
    pub fn update_inventory_settings(&mut self, reorder_point: Quantity, safety_stock: Quantity);
    pub fn is_below_reorder_point(&self, current_qty: Quantity) -> bool;
}
```

#### Warehouse Entity
```rust
pub struct Warehouse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Warehouse {
    pub fn new(code: String, name: String, address: Option<String>) -> Result<Self, WarehouseDomainError>;
    pub fn deactivate(&mut self);
}
```

#### InventoryLevel Aggregate
```rust
pub struct InventoryLevel {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: Quantity,
    pub reserved_quantity: Quantity,
    pub reorder_point: Quantity,
    pub updated_at: DateTime<Utc>,
}

impl InventoryLevel {
    pub fn available_quantity(&self) -> Quantity {
        self.quantity - self.reserved_quantity
    }
    
    pub fn can_deduct(&self, qty: Quantity) -> bool {
        self.available_quantity() >= qty
    }
    
    pub fn adjust(&mut self, qty: Quantity, reason: &str) -> Result<(), InventoryDomainError>;
    pub fn reserve(&mut self, qty: Quantity) -> Result<(), InventoryDomainError>;
    pub fn release_reservation(&mut self, qty: Quantity) -> Result<(), InventoryDomainError>;
}
```

#### InventoryTransaction Entity
```rust
pub struct InventoryTransaction {
    pub id: Uuid,
    pub transaction_number: String,
    pub transaction_type: TransactionType,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: Quantity,
    pub reference_type: Option<ReferenceType>,
    pub reference_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionType {
    Inbound,        // รับเข้า (จาก GR)
    Outbound,       // ส่งออก (ขาย/เบิกจ่าย)
    Adjustment,     // ปรับปรุงยอดด้วยตนเอง
    TransferIn,     // โอนเข้า (จาก warehouse อื่น)
    TransferOut,    // โอนออก (ไป warehouse อื่น)
}
```

#### Purchase Requisition Aggregate
```rust
pub struct PurchaseRequisition {
    pub id: Uuid,
    pub pr_number: String,
    pub requester_id: String,
    pub requester_name: String,
    pub department: Option<String>,
    pub status: PRStatus,
    pub line_items: Vec<PRLineItem>,
    pub requested_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub approved_by: Option<String>,
    pub notes: Option<String>,
}

impl PurchaseRequisition {
    pub fn add_line_item(&mut self, item: PRLineItem);
    pub fn remove_line_item(&mut self, item_id: Uuid);
    pub fn submit(&mut self) -> Result<(), PurchaseDomainError>;
    pub fn approve(&mut self, approver_id: String) -> Result<(), PurchaseDomainError>;
    pub fn reject(&mut self, reason: String) -> Result<(), PurchaseDomainError>;
}

pub struct PRLineItem {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub requested_quantity: Quantity,
    pub unit: String,
    pub notes: Option<String>,
}
```

#### Purchase Order Aggregate
```rust
pub struct PurchaseOrder {
    pub id: Uuid,
    pub po_number: String,
    pub pr_id: Option<Uuid>,
    pub supplier_name: String,
    pub supplier_contact: Option<String>,
    pub warehouse_id: Uuid,
    pub status: POStatus,
    pub order_date: NaiveDate,
    pub expected_delivery_date: Option<NaiveDate>,
    pub received_at: Option<DateTime<Utc>>,
    pub line_items: Vec<POLineItem>,
    pub notes: Option<String>,
}

impl PurchaseOrder {
    pub fn add_line_item(&mut self, item: POLineItem);
    pub fn submit(&mut self) -> Result<(), PurchaseDomainError>;
    pub fn receive(&mut self, received_items: Vec<ReceivedItem>) -> Result<GoodsReceipt, PurchaseDomainError>;
    pub fn cancel(&mut self) -> Result<(), PurchaseDomainError>;
}
```

#### Goods Receipt Aggregate
```rust
pub struct GoodsReceipt {
    pub id: Uuid,
    pub gr_number: String,
    pub po_id: Option<Uuid>,
    pub warehouse_id: Uuid,
    pub received_by: String,
    pub received_at: DateTime<Utc>,
    pub status: GRStatus,
    pub line_items: Vec<GRLineItem>,
    pub notes: Option<String>,
}

impl GoodsReceipt {
    pub fn new(po_id: Option<Uuid>, warehouse_id: Uuid, received_by: String) -> Result<Self, PurchaseDomainError>;
    pub fn add_line_item(&mut self, item: GRLineItem);
    pub fn confirm(&mut self) -> Result<Vec<InventoryTransaction>, PurchaseDomainError>;
}
```

### 5.2 Repository Traits

```rust
// SKU Repository
pub trait SkuRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Sku>, RepositoryError>;
    async fn find_by_code(&self, code: &SkuCode) -> Result<Option<Sku>, RepositoryError>;
    async fn find_all(&self, page: Page) -> Result<PaginatedResult<Sku>, RepositoryError>;
    async fn save(&self, sku: &Sku) -> Result<(), RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}

// Warehouse Repository
pub trait WarehouseRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, RepositoryError>;
    async fn find_by_code(&self, code: &str) -> Result<Option<Warehouse>, RepositoryError>;
    async fn find_all(&self) -> Result<Vec<Warehouse>, RepositoryError>;
    async fn save(&self, warehouse: &Warehouse) -> Result<(), RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}

// Inventory Repository
pub trait InventoryRepository: Send + Sync {
    async fn find_by_sku_and_warehouse(&self, sku_id: Uuid, warehouse_id: Uuid) -> Result<Option<InventoryLevel>, RepositoryError>;
    async fn find_by_sku(&self, sku_id: Uuid) -> Result<Vec<InventoryLevel>, RepositoryError>;
    async fn find_by_warehouse(&self, warehouse_id: Uuid) -> Result<Vec<InventoryLevel>, RepositoryError>;
    async fn save(&self, level: &InventoryLevel) -> Result<(), RepositoryError>;
    async fn save_transaction(&self, tx: &InventoryTransaction) -> Result<(), RepositoryError>;
    async fn find_transactions(&self, filter: TransactionFilter) -> Result<PaginatedResult<InventoryTransaction>, RepositoryError>;
    async fn get_total_balance(&self, sku_id: Uuid) -> Result<Quantity, RepositoryError>;
}

// Purchase Repository
pub trait PurchaseRepository: Send + Sync {
    // PR
    async fn save_pr(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError>;
    async fn find_pr_by_id(&self, id: Uuid) -> Result<Option<PurchaseRequisition>, RepositoryError>;
    async fn find_prs(&self, filter: PRFilter) -> Result<PaginatedResult<PurchaseRequisition>, RepositoryError>;
    
    // PO
    async fn save_po(&self, po: &PurchaseOrder) -> Result<(), RepositoryError>;
    async fn find_po_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrder>, RepositoryError>;
    async fn find_pos(&self, filter: POFilter) -> Result<PaginatedResult<PurchaseOrder>, RepositoryError>;
    
    // GR
    async fn save_gr(&self, gr: &GoodsReceipt) -> Result<(), RepositoryError>;
    async fn find_gr_by_id(&self, id: Uuid) -> Result<Option<GoodsReceipt>, RepositoryError>;
    async fn find_grs(&self, filter: GRFilter) -> Result<PaginatedResult<GoodsReceipt>, RepositoryError>;
}
```

### 5.3 Domain Events (ขยายจาก Feedback #7)

#### Event Types ที่ชัดเจน

| Event | Trigger | Payload |
|-------|---------|--------|
| `StockReceived` | GR ถูกยืนยัน | sku_id, warehouse_id, quantity, gr_id |
| `StockAdjusted` | Manual adjustment | sku_id, warehouse_id, old/new quantity, reason |
| `StockIssued` | Outbound/Sale | sku_id, warehouse_id, quantity, issue_type |
| `TransferInitiated` | Transfer ถูกสร้าง | transfer_id, from/to warehouse, items |
| `TransferApproved` | Transfer ถูกอนุมัติ | transfer_id, approver |
| `TransferCompleted` | Transfer ถูกดำเนินการ | transfer_id, transactions |
| `TransferCancelled` | Transfer ถูกยกเลิก | transfer_id, reason |
| `LowStockAlert` | qty < reorder_point | sku_id, warehouse_id, current, reorder_point |
| `SafetyStockBreach` | qty < safety_stock | sku_id, warehouse_id, current, safety_stock |

```rust
// Inventory Domain Events (Event Types ที่ชัดเจน)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InventoryDomainEvent {
    // Inbound Events
    StockReceived {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        sku_id: Uuid,
        warehouse_id: Uuid,
        quantity: Quantity,
        gr_id: Uuid,
        gr_number: String,
        received_by: String,
    },
    
    // Adjustment Events
    StockAdjusted {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        sku_id: Uuid,
        warehouse_id: Uuid,
        old_quantity: Quantity,
        new_quantity: Quantity,
        adjustment_type: AdjustmentType,
        reason: String,
        transaction_id: Uuid,
        adjusted_by: String,
    },
    
    // Outbound Events
    StockIssued {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        sku_id: Uuid,
        warehouse_id: Uuid,
        quantity: Quantity,
        issue_type: IssueType,
        reference_number: Option<String>,
        issued_by: String,
    },
    
    // Transfer Events
    TransferInitiated {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        transfer_id: Uuid,
        transfer_number: String,
        from_warehouse_id: Uuid,
        to_warehouse_id: Uuid,
        items: Vec<TransferItem>,
        initiated_by: String,
    },
    TransferApproved {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        transfer_id: Uuid,
        transfer_number: String,
        approved_by: String,
    },
    TransferCompleted {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        transfer_id: Uuid,
        transfer_number: String,
        outbound_tx_id: Uuid,
        inbound_tx_ids: Vec<Uuid>,
    },
    TransferCancelled {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        transfer_id: Uuid,
        transfer_number: String,
        reason: String,
        cancelled_by: String,
    },
    
    // Alert Events
    LowStockAlert {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        sku_id: Uuid,
        sku_code: String,
        warehouse_id: Uuid,
        warehouse_name: String,
        current_quantity: Quantity,
        reorder_point: Quantity,
    },
    SafetyStockBreach {
        event_id: Uuid,
        occurred_at: DateTime<Utc>,
        sku_id: Uuid,
        sku_code: String,
        warehouse_id: Uuid,
        warehouse_name: String,
        current_quantity: Quantity,
        safety_stock: Quantity,
        severity: AlertSeverity,
    },
}

// Supporting Enums
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdjustmentType {
    CycleCount,
    Damage,
    Loss,
    Found,
    Correction,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueType {
    Sale,
    Consumption,
    Scrap,
    Return,
    Sample,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertSeverity {
    Warning,    // Below reorder_point
    Critical,   // Below safety_stock
    Emergency,  // Stock = 0
}

// Purchase Domain Events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PurchaseDomainEvent {
    PRCreated { event_id: Uuid, pr_id: Uuid, pr_number: String, requester: String },
    PRApproved { event_id: Uuid, pr_id: Uuid, pr_number: String, approver: String },
    PRRejected { event_id: Uuid, pr_id: Uuid, pr_number: String, reason: String },
    POCreated { event_id: Uuid, po_id: Uuid, po_number: String, supplier_id: Uuid },
    POApproved { event_id: Uuid, po_id: Uuid, po_number: String },
    POCompleted { event_id: Uuid, po_id: Uuid, po_number: String },
    PODelivered { event_id: Uuid, po_id: Uuid, gr_id: Uuid },
    GoodsReceived { event_id: Uuid, gr_id: Uuid, gr_number: String, warehouse_id: Uuid },
}

// Supplier Domain Events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SupplierDomainEvent {
    SupplierCreated { event_id: Uuid, supplier_id: Uuid, supplier_code: String },
    SupplierUpdated { event_id: Uuid, supplier_id: Uuid },
    SupplierDeactivated { event_id: Uuid, supplier_id: Uuid },
}
```

---

## 6. Authentication & Authorization (จาก Feedback #9)

### 6.0.1 Authentication Strategy

**Method: JWT (JSON Web Token)**
- Access Token: อายุ 15 นาที
- Refresh Token: อายุ 7 วัน (เก็บใน HTTP-only cookie)

**Token Structure:**
```json
{
  "sub": "user-uuid",
  "email": "user@example.com",
  "roles": ["INVENTORY_MANAGER"],
  "permissions": ["inventory:read", "inventory:write", "inventory:adjust"],
  "warehouse_access": ["warehouse-uuid-1", "warehouse-uuid-2"],
  "exp": 1234567890,
  "iat": 1234567800
}
```

### 6.0.2 Role-Based Access Control (RBAC)

#### Roles & Permissions

| Role | Description | Permissions |
|------|-------------|------------|
| `ADMIN` | System Administrator | เข้าถึงทุกฟังก์ชัน |
| `INVENTORY_MANAGER` | ผู้จัดการคลังสินค้า | inventory:*, purchase:read, transfer:*, supplier:read |
| `WAREHOUSE_CLERK` | เจ้าหน้าที่คลัง | inventory:read, inventory:adjust, transfer:read |
| `PURCHASE_OFFICER` | เจ้าหน้าที่จัดซื้อ | purchase:*, supplier:* |
| `VIEWER` | ผู้ชม | inventory:read, purchase:read |

#### Permission Matrix

| Endpoint | ADMIN | INVENTORY_MANAGER | WAREHOUSE_CLERK | PURCHASE_OFFICER | VIEWER |
|----------|-------|-------------------|-----------------|------------------|--------|
| GET /inventory | ✅ | ✅ | ✅ | ❌ | ✅ |
| POST /inventory/adjust | ✅ | ✅ | ✅ | ❌ | ❌ |
| POST /inventory/transfer | ✅ | ✅ | ❌ | ❌ | ❌ |
| POST /pr, /po, /gr | ✅ | ❌ | ❌ | ✅ | ❌ |
| POST /suppliers | ✅ | ❌ | ❌ | ✅ | ❌ |
| GET /suppliers | ✅ | ✅ | ❌ | ✅ | ❌ |

### 6.0.3 Warehouse-Level Access Control

ผู้ใช้สามารถเข้าถึงได้เฉพาะ warehouse ที่ได้รับอนุญาต:

```rust
// Middleware: WarehouseAccessMiddleware
async fn check_warehouse_access(
    claims: &JwtClaims,
    warehouse_id: Uuid,
) -> Result<(), AppError> {
    // Admin มีสิทธิ์ทุก warehouse
    if claims.roles.contains(&"ADMIN".to_string()) {
        return Ok(());
    }
    
    // ตรวจสอบ warehouse_access claim
    if claims.warehouse_access.contains(&warehouse_id) {
        return Ok(());
    }
    
    Err(AppError::Forbidden(
        format!("No access to warehouse {}", warehouse_id)
    ))
}
```

### 6.0.4 API Security Implementation

```rust
// Axum Middleware for JWT Authentication
async fn auth_layer(
    State(state): State<AppState>,
    TypedHeader(auth_header): TypedHeader<Authorization<Bearer>>,
) -> Result<JwtClaims, AppError> {
    let token = auth_header.token();
    let claims = state.jwt_service.verify(token)?;
    Ok(claims)
}

// Permission Check Middleware
fn require_permission(permission: &str) -> impl Layer<AuthLayer> {
    // Check if user has required permission
}

// Usage in routes
Router::new()
    .route("/inventory", GET)
    .layer(auth_layer)
    .layer(require_permission("inventory:read"))
```

---

## 6. Edge Cases & Business Rules

### 6.1 Negative Stock Prevention
```rust
// Business Rule: Stock cannot go negative
impl InventoryLevel {
    pub fn adjust(&mut self, qty: Quantity, reason: &str) -> Result<(), InventoryDomainError> {
        let new_quantity = self.quantity + qty;
        
        if new_quantity < Quantity::zero() {
            return Err(InventoryDomainError::InsufficientStock {
                available: self.quantity,
                requested: qty.abs(),
                sku_id: self.sku_id,
                warehouse_id: self.warehouse_id,
            });
        }
        
        self.quantity = new_quantity;
        Ok(())
    }
    
    pub fn can_deduct(&self, qty: Quantity) -> bool {
        self.available_quantity() >= qty
    }
}
```

### 6.2 Warehouse Transfer Logic (Feature แยก - จาก Feedback #3)

#### Transfer Entity
```rust
pub struct WarehouseTransfer {
    pub id: Uuid,
    pub transfer_number: String,
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    pub status: TransferStatus,
    pub line_items: Vec<TransferLineItem>,
    pub initiated_by: String,
    pub approved_by: Option<String>,
    pub initiated_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferStatus {
    Pending,      // รอดำเนินการ
    InTransit,    // กำลังดำเนินการ
    Completed,    // เสร็จสิ้น
    Cancelled,    // ยกเลิก
}
```

#### Transfer Workflow

```
┌─────────┐     ┌───────────┐     ┌───────────┐     ┌───────────┐
│ PENDING │────▶│ IN_TRANSIT│────▶│ COMPLETED │     │ CANCELLED │
└─────────┘     └───────────┘     └───────────┘     └───────────┘
     │                │
     │                ▼
     │          (Stock ถูกย้าย)
     │                │
     └────────────────┘
          (Cancel)
```

#### Transfer Use Cases

```rust
// Create Transfer Use Case
pub struct CreateTransferUseCase {
    warehouse_repo: Arc<dyn WarehouseRepository>,
    inventory_repo: Arc<dyn InventoryRepository>,
    transfer_repo: Arc<dyn TransferRepository>,
}

pub struct CreateTransferCommand {
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    pub items: Vec<TransferItemInput>,
    pub notes: Option<String>,
    pub initiated_by: String,
}

impl CreateTransferUseCase {
    pub async fn execute(&self, cmd: CreateTransferCommand) -> Result<WarehouseTransfer, TransferError> {
        // 1. Validate warehouses exist and are different
        if cmd.from_warehouse_id == cmd.to_warehouse_id {
            return Err(TransferError::SameWarehouse);
        }
        
        // 2. Validate all items have sufficient stock
        for item in &cmd.items {
            let source = self.inventory_repo
                .find_by_sku_and_warehouse(item.sku_id, cmd.from_warehouse_id)
                .await?
                .ok_or(TransferError::InventoryNotFound)?;
                
            if !source.can_deduct(item.quantity) {
                return Err(TransferError::InsufficientStock {
                    sku_id: item.sku_id,
                    available: source.available_quantity(),
                    requested: item.quantity,
                });
            }
        }
        
        // 3. Create transfer record
        let transfer = WarehouseTransfer::new(
            cmd.from_warehouse_id,
            cmd.to_warehouse_id,
            cmd.items,
            cmd.initiated_by,
        )?;
        
        self.transfer_repo.save(&transfer).await?;
        
        Ok(transfer)
    }
}

// Complete Transfer Use Case (Execute Stock Move)
pub struct CompleteTransferUseCase {
    inventory_repo: Arc<dyn InventoryRepository>,
    transfer_repo: Arc<dyn TransferRepository>,
}

impl CompleteTransferUseCase {
    pub async fn execute(&self, transfer_id: Uuid, completed_by: String) 
        -> Result<WarehouseTransfer, TransferError> 
    {
        // 1. Get transfer
        let mut transfer = self.transfer_repo.find_by_id(transfer_id).await?
            .ok_or(TransferError::NotFound)?;
            
        if transfer.status != TransferStatus::InTransit {
            return Err(TransferError::InvalidStatus(transfer.status));
        }
        
        // 2. Execute stock moves for each item
        let mut outbound_txs = Vec::new();
        let mut inbound_txs = Vec::new();
        
        for item in &transfer.line_items {
            // Deduct from source
            let mut source = self.inventory_repo
                .find_by_sku_and_warehouse(item.sku_id, transfer.from_warehouse_id)
                .await?
                .ok_or(TransferError::InventoryNotFound)?;
                
            source.adjust(-item.quantity, "Transfer Out")?;
            self.inventory_repo.save(&source).await?;
            
            // Create outbound transaction
            let tx_out = InventoryTransaction::new(
                TransactionType::TransferOut,
                item.sku_id,
                transfer.from_warehouse_id,
                -item.quantity,
                Some("TRANSFER"),
                Some(transfer.id),
                Some(transfer.transfer_number.clone()),
                None,
                completed_by.clone(),
            )?;
            
            self.inventory_repo.save_transaction(&tx_out).await?;
            outbound_txs.push(tx_out);
            
            // Add to destination
            let mut dest = self.inventory_repo
                .find_by_sku_and_warehouse(item.sku_id, transfer.to_warehouse_id)
                .await?
                .unwrap_or_else(|| InventoryLevel::new(item.sku_id, transfer.to_warehouse_id));
                
            dest.adjust(item.quantity, "Transfer In")?;
            self.inventory_repo.save(&dest).await?;
            
            // Create inbound transaction
            let tx_in = InventoryTransaction::new(
                TransactionType::TransferIn,
                item.sku_id,
                transfer.to_warehouse_id,
                item.quantity,
                Some("TRANSFER"),
                Some(transfer.id),
                Some(transfer.transfer_number.clone()),
                None,
                completed_by.clone(),
            )?;
            
            self.inventory_repo.save_transaction(&tx_in).await?;
            inbound_txs.push(tx_in);
        }
        
        // 3. Update transfer status
        transfer.complete(outbound_txs, inbound_txs, completed_by)?;
        self.transfer_repo.save(&transfer).await?;
        
        Ok(transfer)
    }
}
```
```

### 6.3 Transaction Idempotency (จาก Feedback #5)

**Mechanism:**
- Client ส่ง `X-Idempotency-Key` header (UUID format)
- Server ตรวจสอบ key ใน idempotency_keys table
- ถ้ามี response แล้ว ส่ง response เดิมกลับ
- ถ้ายังไม่มี ดำเนินการและ cache response
- Key หมดอายุหลัง 24 ชั่วโมง

```rust
// Idempotency Key for preventing duplicate transactions
#[derive(Debug, Clone)]
pub struct IdempotencyKey {
    pub key: String,
    pub endpoint: String,
    pub request_hash: String,
    pub created_at: DateTime<Utc>,
    pub response_status_code: Option<i32>,
    pub response_body: Option<serde_json::Value>,
    pub expires_at: DateTime<Utc>,
}

pub trait IdempotencyRepository: Send + Sync {
    async fn get(&self, key: &str) -> Result<Option<IdempotencyKey>, RepositoryError>;
    async fn save(&self, key: &IdempotencyKey) -> Result<(), RepositoryError>;
    async fn update_response(&self, key: &str, status: i32, body: serde_json::Value) -> Result<(), RepositoryError>;
    async fn cleanup_expired(&self) -> Result<u64, RepositoryError>;  // Cleanup expired keys
}

// Usage in handler
pub async fn adjust_stock_handler(
    State(state): State<AppState>,
    Json(cmd): Json<AdjustStockCommand>,
    HeaderMap(headers): HeaderMap,
) -> Result<Json<InventoryBalanceResponse>, AppError> {
    // Extract or generate idempotency key
    let idempotency_key = headers
        .get("X-Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .map(String::from)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    
    // Check if already processed
    if let Some(cached) = state.idempotency_repo.get(&idempotency_key).await? {
        if let Some(response) = cached.response_body {
            return Ok(Json(response));
        }
        return Err(AppError::ProcessingInProgress);
    }
    
    // Save pending state
    let key = IdempotencyKey::pending(
        &idempotency_key,
        "/api/v1/inventory/adjust",
        &cmd,
    )?;
    state.idempotency_repo.save(&key).await?;
    
    // Process the request
    let result = state.inventory_service.adjust_stock(cmd).await?;
    
    // Update with response
    let response: serde_json::Value = serde_json::to_value(&result)?;
    state.idempotency_repo.update_response(&idempotency_key, 200, response.clone()).await?;
    
    Ok(Json(result))
}
```

### 6.4 Data Validation Rules (จาก Feedback #10)

#### SKU Validation
```rust
pub struct SkuCode(String);

impl SkuCode {
    pub fn new(code: String) -> Result<Self, SkuDomainError> {
        // Format: ^[A-Z0-9-]{3,20}$
        if code.len() < 3 || code.len() > 20 {
            return Err(SkuDomainError::InvalidCodeFormat(
                "SKU code must be 3-20 characters".into()
            ));
        }
        if !code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(SkuDomainError::InvalidCodeFormat(
                "SKU code must be alphanumeric or hyphen only".into()
            ));
        }
        Ok(Self(code.to_uppercase()))
    }
}

pub struct SkuValidator;

impl Validator<CreateSkuCommand> for SkuValidator {
    fn validate(&self, cmd: &CreateSkuCommand) -> Result<(), ValidationError> {
        // SKU Code
        validate_code_format(&cmd.sku_code, 3, 20)?;
        
        // Name
        if cmd.name.is_empty() {
            return Err(ValidationError::new("name", "Name cannot be empty"));
        }
        if cmd.name.len() > 255 {
            return Err(ValidationError::new("name", "Name must not exceed 255 characters"));
        }
        
        // Unit
        if cmd.unit.is_empty() {
            return Err(ValidationError::new("unit", "Unit cannot be empty"));
        }
        
        // Reorder Point (>= 0)
        if cmd.reorder_point < Quantity::zero() {
            return Err(ValidationError::new("reorder_point", "Must be >= 0"));
        }
        
        // Safety Stock (>= 0)
        if cmd.safety_stock < Quantity::zero() {
            return Err(ValidationError::new("safety_stock", "Must be >= 0"));
        }
        
        // Safety Stock <= Reorder Point
        if cmd.safety_stock > cmd.reorder_point {
            return Err(ValidationError::new("safety_stock", 
                "Safety stock should not exceed reorder point"));
        }
        
        Ok(())
    }
}
```

#### Inventory Validation
```rust
pub struct InventoryValidator;

impl Validator<AdjustStockCommand> for InventoryValidator {
    fn validate(&self, cmd: &AdjustStockCommand) -> Result<(), ValidationError> {
        // Quantity must not exceed 4 decimal places
        if cmd.adjustment.scale() > 4 {
            return Err(ValidationError::new("adjustment", 
                "Quantity cannot exceed 4 decimal places"));
        }
        
        // Reason required for negative adjustments
        if cmd.adjustment < Quantity::zero() && cmd.reason.is_empty() {
            return Err(ValidationError::new("reason", 
                "Reason required for stock deduction"));
        }
        
        Ok(())
    }
}

impl Validator<IssueStockCommand> for InventoryValidator {
    fn validate(&self, cmd: &IssueStockCommand) -> Result<(), ValidationError> {
        // Quantity must be positive
        if cmd.quantity <= Quantity::zero() {
            return Err(ValidationError::new("quantity", "Must be > 0"));
        }
        
        // Scale check
        if cmd.quantity.scale() > 4 {
            return Err(ValidationError::new("quantity", 
                "Quantity cannot exceed 4 decimal places"));
        }
        
        Ok(())
    }
}
```

#### Purchase Validation
```rust
pub struct PurchaseValidator;

impl Validator<CreatePOCommand> for PurchaseValidator {
    fn validate(&self, cmd: &CreatePOCommand) -> Result<(), ValidationError> {
        // PO Number Format: PO-YYYYMMDD-NNNN
        if !cmd.po_number.starts_with("PO-") {
            return Err(ValidationError::new("po_number", 
                "PO number must start with 'PO-'"));
        }
        
        // Expected delivery >= Order date
        if cmd.expected_delivery_date < cmd.order_date {
            return Err(ValidationError::new("expected_delivery_date",
                "Expected delivery must be on or after order date"));
        }
        
        // Line items
        if cmd.line_items.is_empty() {
            return Err(ValidationError::new("line_items",
                "PO must have at least one line item"));
        }
        
        // Unit price >= 0
        for item in &cmd.line_items {
            if item.unit_price < Quantity::zero() {
                return Err(ValidationError::new("unit_price",
                    "Unit price cannot be negative"));
            }
        }
        
        Ok(())
    }
}
```

#### Transfer Validation
```rust
pub struct TransferValidator;

impl Validator<CreateTransferCommand> for TransferValidator {
    fn validate(&self, cmd: &CreateTransferCommand) -> Result<(), ValidationError> {
        // Different warehouses
        if cmd.from_warehouse_id == cmd.to_warehouse_id {
            return Err(ValidationError::new("warehouses",
                "Source and destination warehouse must be different"));
        }
        
        // Line items
        if cmd.items.is_empty() {
            return Err(ValidationError::new("items",
                "Transfer must have at least one item"));
        }
        
        // Each item quantity > 0
        for item in &cmd.items {
            if item.quantity <= Quantity::zero() {
                return Err(ValidationError::new("quantity",
                    "Transfer quantity must be > 0"));
            }
        }
        
        Ok(())
    }
}
```

### 6.4 Goods Receipt -> Inventory Auto-Update
```rust
// When GR is confirmed, automatically update inventory
impl GoodsReceipt {
    pub fn confirm(&mut self, inventory_repo: &Arc<dyn InventoryRepository>) 
        -> Result<Vec<InventoryTransaction>, PurchaseDomainError> 
    {
        let mut transactions = Vec::new();
        
        for item in &self.line_items {
            // Get or create inventory level
            let mut level = inventory_repo
                .find_by_sku_and_warehouse(item.sku_id, self.warehouse_id)
                .await?
                .unwrap_or_else(|| InventoryLevel::new(item.sku_id, self.warehouse_id));
            
            // Add stock
            level.adjust(item.received_quantity, "Goods Receipt")?;
            inventory_repo.save(&level).await?;
            
            // Create transaction
            let tx = InventoryTransaction::new(
                TransactionType::Inbound,
                item.sku_id,
                self.warehouse_id,
                item.received_quantity,
                Some("GOODS_RECEIPT"),
                Some(self.id),
                Some(self.gr_number.clone()),
                None,
                self.received_by.clone(),
            )?;
            
            transactions.push(tx);
        }
        
        self.status = GRStatus::Confirmed;
        Ok(transactions)
    }
}
```

### 6.5 Concurrency Control with Optimistic Locking
```rust
// Version field for optimistic locking
#[derive(Debug, Clone)]
pub struct InventoryLevel {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: Quantity,
    pub version: i64,  // Optimistic lock version
    pub updated_at: DateTime<Utc>,
}

impl InventoryLevel {
    pub fn update_quantity(&mut self, new_qty: Quantity, expected_version: i64) 
        -> Result<(), InventoryDomainError> 
    {
        if self.version != expected_version {
            return Err(InventoryDomainError::ConcurrentModification {
                expected: expected_version,
                actual: self.version,
            });
        }
        
        self.quantity = new_qty;
        self.version += 1;
        Ok(())
    }
}
```

---

## 7. Implementation Details

### 7.1 Use Case: Manual Stock Adjustment

```rust
// Command
pub struct AdjustStockCommand {
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub adjustment: Quantity,  // Positive = add, Negative = deduct
    pub reason: String,
    pub notes: Option<String>,
    pub created_by: String,
}

// Use Case
pub struct AdjustStockUseCase {
    inventory_repo: Arc<dyn InventoryRepository>,
    sku_repo: Arc<dyn SkuRepository>,
    warehouse_repo: Arc<dyn WarehouseRepository>,
}

impl AdjustStockUseCase {
    pub async fn execute(&self, cmd: AdjustStockCommand) -> Result<InventoryBalanceResponse, InventoryDomainError> {
        // Validate SKU exists
        let sku = self.sku_repo.find_by_id(cmd.sku_id).await?
            .ok_or(InventoryDomainError::SkuNotFound(cmd.sku_id))?;
        
        // Validate Warehouse exists
        let warehouse = self.warehouse_repo.find_by_id(cmd.warehouse_id).await?
            .ok_or(InventoryDomainError::WarehouseNotFound(cmd.warehouse_id))?;
        
        // Get or create inventory level
        let mut level = self.inventory_repo
            .find_by_sku_and_warehouse(cmd.sku_id, cmd.warehouse_id)
            .await?
            .unwrap_or_else(|| InventoryLevel::new(cmd.sku_id, cmd.warehouse_id));
        
        // Apply adjustment
        level.adjust(cmd.adjustment, &cmd.reason)?;
        
        // Save
        self.inventory_repo.save(&level).await?;
        
        // Record transaction
        let tx = InventoryTransaction::new(
            TransactionType::Adjustment,
            cmd.sku_id,
            cmd.warehouse_id,
            cmd.adjustment,
            None,
            None,
            cmd.notes,
            cmd.created_by,
        )?;
        self.inventory_repo.save_transaction(&tx).await?;
        
        Ok(InventoryBalanceResponse::from(&level))
    }
}
```

### 7.2 Use Case: Issue Stock (Outbound)

```rust
pub struct IssueStockCommand {
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: Quantity,
    pub issue_type: IssueType,  // SALE, CONSUMPTION, SCRAP, etc.
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub created_by: String,
}

pub enum IssueType {
    Sale,
    Consumption,
    Scrap,
    Return,
    Other,
}

pub struct IssueStockUseCase {
    inventory_repo: Arc<dyn InventoryRepository>,
}

impl IssueStockUseCase {
    pub async fn execute(&self, cmd: IssueStockCommand) -> Result<TransactionResponse, InventoryDomainError> {
        // Get inventory level
        let mut level = self.inventory_repo
            .find_by_sku_and_warehouse(cmd.sku_id, cmd.warehouse_id)
            .await?
            .ok_or(InventoryDomainError::InventoryNotFound)?;
        
        // Check available quantity
        if !level.can_deduct(cmd.quantity) {
            return Err(InventoryDomainError::InsufficientStock {
                available: level.available_quantity(),
                requested: cmd.quantity,
                sku_id: cmd.sku_id,
                warehouse_id: cmd.warehouse_id,
            });
        }
        
        // Deduct stock (negative adjustment)
        level.adjust(-cmd.quantity, &format!("{:?}", cmd.issue_type))?;
        self.inventory_repo.save(&level).await?;
        
        // Record transaction
        let tx = InventoryTransaction::new(
            TransactionType::Outbound,
            cmd.sku_id,
            cmd.warehouse_id,
            -cmd.quantity,
            Some("ISSUE"),
            None,
            cmd.reference_number,
            cmd.notes,
            cmd.created_by,
        )?;
        self.inventory_repo.save_transaction(&tx).await?;
        
        Ok(TransactionResponse::from(&tx))
    }
}
```

### 7.3 State Management (Frontend)

```typescript
// src/hooks/useInventory.ts
import { useState, useCallback } from 'react';
import { inventoryService } from '../services/inventoryService';
import type { InventoryBalance, AdjustStockCommand } from '../types/inventory';

interface InventoryState {
  balances: InventoryBalance[];
  loading: boolean;
  error: string | null;
  pagination: {
    page: number;
    pageSize: number;
    total: number;
  };
}

export const useInventory = () => {
  const [state, setState] = useState<InventoryState>({
    balances: [],
    loading: false,
    error: null,
    pagination: { page: 1, pageSize: 20, total: 0 },
  });

  const fetchBalances = useCallback(async (filters?: {
    warehouseId?: string;
    skuId?: string;
    page?: number;
  }) => {
    setState(prev => ({ ...prev, loading: true, error: null }));
    try {
      const response = await inventoryService.getBalances(filters);
      setState(prev => ({
        ...prev,
        balances: response.data,
        loading: false,
        pagination: response.pagination,
      }));
    } catch (error) {
      setState(prev => ({
        ...prev,
        loading: false,
        error: error instanceof Error ? error.message : 'Failed to fetch inventory',
      }));
    }
  }, []);

  const adjustStock = useCallback(async (command: AdjustStockCommand) => {
    setState(prev => ({ ...prev, loading: true, error: null }));
    try {
      await inventoryService.adjustStock(command);
      await fetchBalances();
    } catch (error) {
      setState(prev => ({
        ...prev,
        loading: false,
        error: error instanceof Error ? error.message : 'Failed to adjust stock',
      }));
      throw error;
    }
  }, [fetchBalances]);

  const issueStock = useCallback(async (command: IssueStockCommand) => {
    setState(prev => ({ ...prev, loading: true, error: null }));
    try {
      await inventoryService.issueStock(command);
      await fetchBalances();
    } catch (error) {
      setState(prev => ({
        ...prev,
        loading: false,
        error: error instanceof Error ? error.message : 'Failed to issue stock',
      }));
      throw error;
    }
  }, [fetchBalances]);

  return {
    ...state,
    fetchBalances,
    adjustStock,
    issueStock,
  };
};
```

### 7.4 Error Handling Strategy

```rust
// Domain Errors
#[derive(Debug, Error)]
pub enum InventoryDomainError {
    #[error("SKU not found: {0}")]
    SkuNotFound(Uuid),
    
    #[error("Warehouse not found: {0}")]
    WarehouseNotFound(Uuid),
    
    #[error("Inventory record not found")]
    InventoryNotFound,
    
    #[error("Insufficient stock: available {available}, requested {requested}")]
    InsufficientStock {
        available: Quantity,
        requested: Quantity,
        sku_id: Uuid,
        warehouse_id: Uuid,
    },
    
    #[error("Cannot transfer to the same warehouse")]
    SameWarehouseTransfer,
    
    #[error("Concurrent modification detected: expected v{expected}, found v{actual}")]
    ConcurrentModification {
        expected: i64,
        actual: i64,
    },
    
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),
}

// Application Errors (includes infrastructure errors)
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Domain error: {0}")]
    Domain(#[from] InventoryDomainError),
    
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Unauthorized")]
    Unauthorized,
}
```

---

## 8. ข้อควรระวัง / Edge Cases

### 8.1 Loading States
- **SKU/Warehouse List**: แสดง Skeleton loaders ขณะโหลดข้อมูล
- **Inventory Balance**: ใช้ Pagination เสมอ อย่าโหลดทั้งหมดในครั้งเดียว
- **Adjust/Issue Actions**: แสดง loading indicator บนปุ่ม และ disable ปุ่มจนกว่าจะเสร็จ

### 8.2 Error Handling
- **Network Error**: แสดง toast notification พร้อมปุ่ม retry
- **Validation Error**: แสดง inline error ในฟอร์ม
- **Business Rule Violation**: แสดง modal อธิบายข้อผิดพลาด (เช่น "ไม่สามารถตัดสต็อกได้ เนื่องจากสต็อกคงเหลือไม่เพียงพอ")
- **Concurrent Update**: แสดงข้อความให้ user refresh ข้อมูลแล้วลองใหม่

### 8.3 Validation Rules
- **Quantity**: ต้องเป็นตัวเลขบวก, ไม่เกิน 4 ทศนิยม
- **SKU Code**: ต้อง unique, ไม่ว่าง, ความยาว 1-100 ตัวอักษร
- **Warehouse Code**: ต้อง unique, ไม่ว่าง, ความยาว 1-50 ตัวอักษร
- **PR/PO Number**: Auto-generated แต่สามารถ override ได้ถ้าต้องการ

### 8.4 Optimistic UI Updates
- สำหรับ action ที่สำคัญ (เช่น adjust stock) ควรรอ response จาก server ก่อน update UI
- สำหรับ action ที่เล็กน้อย (เช่น toggle active) สามารถใช้ optimistic update ได้

### 8.5 Audit Trail
- ทุก transaction ต้องมี `created_by` และ `created_at`
- ไม่ลบข้อมูลจริง (soft delete) สำหรับ SKU และ Warehouse
- Transaction log เป็น append-only ไม่แก้ไขย้อนหลัง

---

## 9. Testing Strategy

### 9.1 Unit Tests (Domain Layer)
```rust
#[cfg(test)]
mod inventory_level_tests {
    use super::*;
    
    #[test]
    fn test_adjust_positive_quantity() {
        let mut level = InventoryLevel::new(sku_id, warehouse_id);
        level.quantity = Quantity::new(100);
        
        level.adjust(Quantity::new(50), "Test").unwrap();
        assert_eq!(level.quantity, Quantity::new(150));
    }
    
    #[test]
    fn test_adjust_negative_quantity() {
        let mut level = InventoryLevel::new(sku_id, warehouse_id);
        level.quantity = Quantity::new(100);
        
        level.adjust(Quantity::new(-30), "Test").unwrap();
        assert_eq!(level.quantity, Quantity::new(70));
    }
    
    #[test]
    fn test_cannot_go_negative() {
        let mut level = InventoryLevel::new(sku_id, warehouse_id);
        level.quantity = Quantity::new(50);
        
        let result = level.adjust(Quantity::new(-100), "Test");
        assert!(result.is_err());
    }
    
    #[test]
    fn test_reservation() {
        let mut level = InventoryLevel::new(sku_id, warehouse_id);
        level.quantity = Quantity::new(100);
        
        level.reserve(Quantity::new(20)).unwrap();
        assert_eq!(level.available_quantity(), Quantity::new(80));
    }
}
```

### 9.2 Integration Tests (Application Layer)
```rust
#[tokio::test]
async fn test_adjust_stock_use_case() {
    let (repo, _) = setup_mock_inventory_repo().await;
    let use_case = AdjustStockUseCase::new(repo);
    
    let cmd = AdjustStockCommand {
        sku_id,
        warehouse_id,
        adjustment: Quantity::new(50),
        reason: "Initial stock".to_string(),
        notes: None,
        created_by: "test_user".to_string(),
    };
    
    let result = use_case.execute(cmd).await;
    assert!(result.is_ok());
}
```

---

## 10. Deployment Considerations

### 10.1 Environment Variables
```bash
# Backend
DATABASE_URL=postgresql://user:pass@localhost:5432/inventory_db
RUST_LOG=info
APP_HOST=0.0.0.0
APP_PORT=8080

# Frontend
VITE_API_BASE_URL=http://localhost:8080/api/v1
```

### 10.2 Database Migrations
```bash
# Generate new migration
sea-orm-cli migrate generate add_reorder_point

# Run migrations
cargo run -- migrate
```

### 10.3 Health Check Endpoint
```rust
async fn health_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": chrono::Utc::now().to_rfc3339(),
    }))
}
```
