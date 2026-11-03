# HRM Leave Management System Specification

## 1. โครงสร้างไฟล์ (File Structure)

### Backend (Rust DDD) - `/home/sandboxuser/workspace/rust-backend/src/modules/hrm/`

```
hrm/
├── src/
│   ├── lib.rs                     # Module exports
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── entity/
│   │   │   ├── mod.rs
│   │   │   ├── employee.rs        # Employee entity (existing)
│   │   │   ├── leave_type.rs      # LeaveType entity
│   │   │   ├── leave_balance.rs   # LeaveBalance entity
│   │   │   ├── leave_request.rs   # LeaveRequest entity
│   │   │   ├── leave_approval.rs  # LeaveApproval entity
│   │   │   ├── notification.rs     # Notification entity
│   │   │   └── approval_chain.rs   # *** NEW: ApprovalChain entity
│   │   ├── value_objects/
│   │   │   ├── mod.rs
│   │   │   ├── leave_status.rs    # Pending/Approved/Rejected/Cancelled
│   │   │   ├── approval_status.rs # Pending/Approved/Rejected
│   │   │   └── date_range.rs      # Value object for leave period
│   │   ├── repository/
│   │   │   ├── mod.rs
│   │   │   ├── leave_type_repo.rs    # LeaveTypeRepository trait
│   │   │   ├── leave_balance_repo.rs  # LeaveBalanceRepository trait
│   │   │   ├── leave_request_repo.rs  # LeaveRequestRepository trait
│   │   │   ├── leave_approval_repo.rs # LeaveApprovalRepository trait
│   │   │   ├── notification_repo.rs   # NotificationRepository trait
│   │   │   └── approval_chain_repo.rs # *** NEW: ApprovalChainRepository trait
│   │   ├── error.rs              # Domain errors (thiserror)
│   │   └── domain_service.rs      # Leave balance calculation logic
│   ├── application/
│   │   ├── mod.rs
│   │   ├── services/
│   │   │   ├── mod.rs
│   │   │   ├── leave_type_service.rs   # CRUD for leave types
│   │   │   ├── leave_balance_service.rs  # Manage leave quotas
│   │   │   ├── leave_request_service.rs  # Submit & manage requests
│   │   │   ├── approval_service.rs       # Approve/Reject workflow *** ปรับปรุง ***
│   │   │   ├── notification_service.rs   # Notification creation
│   │   │   └── approver_service.rs       # *** NEW: Approver determination
│   │   └── dto/
│   │       ├── mod.rs
│   │       ├── leave_type_dto.rs
│   │       ├── leave_balance_dto.rs
│   │       ├── leave_request_dto.rs
│   │       ├── approval_dto.rs
│   │       └── notification_dto.rs
│   ├── infrastructure/
│   │   ├── mod.rs
│   │   └── db/
│   │       ├── mod.rs
│   │       ├── entity/
│   │       │   ├── mod.rs
│   │       │   ├── leave_type_entity.rs  # SeaORM entity
│   │       │   ├── leave_balance_entity.rs
│   │       │   ├── leave_request_entity.rs
│   │       │   ├── leave_approval_entity.rs
│   │       │   ├── notification_entity.rs
│   │       │   └── approval_chain_entity.rs # *** NEW
│   │       ├── repository/
│   │       │   ├── mod.rs
│   │       │   ├── leave_type_repo_impl.rs
│   │       │   ├── leave_balance_repo_impl.rs
│   │       │   ├── leave_request_repo_impl.rs
│   │       │   ├── leave_approval_repo_impl.rs
│   │       │   ├── notification_repo_impl.rs
│   │       │   └── approval_chain_repo_impl.rs # *** NEW
│   │       └── mapper.rs           # Entity <-> Domain mapper
│   └── presentation/
│       ├── mod.rs
│       └── rest/
│           ├── mod.rs
│           ├── handlers/
│           │   ├── mod.rs
│           │   ├── leave_type_handler.rs
│           │   ├── leave_balance_handler.rs
│           │   ├── leave_request_handler.rs
│           │   ├── approval_handler.rs
│           │   └── notification_handler.rs
│           └── routes.rs          # Route definitions
├── Cargo.toml
└── migration/
    └── src/
        ├── m20240101_000010_create_leave_tables.rs  # Leave tables
        ├── m20240101_000011_create_notification_table.rs
        ├── m20240101_000012_create_approval_chain_table.rs  # *** NEW
        └── lib.rs
```

### Frontend (React) - `/home/sandboxuser/workspace/central-api-frontend/src/`

```
src/
├── api/
│   ├── axiosInstance.ts           # Central Axios instance
│   └── hrm/
│       ├── leaveService.ts        # Leave type, balance, request APIs
│       ├── approvalService.ts     # Approval workflow APIs
│       └── notificationService.ts # Notification APIs
├── hooks/
│   ├── useLeaveType.ts
│   ├── useLeaveBalance.ts
│   ├── useLeaveRequest.ts
│   ├── useApproval.ts
│   └── useNotification.ts
├── types/
│   └── hrm/
│       ├── leave.ts               # Leave type definitions
│       ├── employee.ts            # Employee type (if not existing)
│       └── notification.ts        # Notification type
├── components/
│   └── HRM/
│       ├── HRM.tsx                # Main HRM Layout
│       ├── LeaveManagement/
│       │   ├── LeaveManagement.tsx
│       │   ├── Dashboard/
│       │   │   └── LeaveDashboard.tsx  # Leave overview & stats
│       │   ├── LeaveBalance/
│       │   │   ├── LeaveBalance.tsx     # Employee's leave balances
│       │   │   └── LeaveBalanceCard.tsx
│       │   ├── LeaveRequest/
│       │   │   ├── LeaveRequest.tsx     # Create request form
│       │   │   ├── LeaveRequestList.tsx # My requests list
│       │   │   └── LeaveRequestModal.tsx
│       │   └── LeaveCalendar/
│       │       └── LeaveCalendar.tsx    # Calendar view
│       ├── Approval/
│       │   ├── ApprovalDashboard.tsx   # Manager's approval queue
│       │   ├── ApprovalItem.tsx         # Single approval card
│       │   └── ApprovalModal.tsx        # Approve/Reject modal
│       ├── LeaveType/
│       │   ├── LeaveTypeList.tsx        # Admin: manage leave types
│       │   └── LeaveTypeForm.tsx
│       └── Notification/
│           ├── NotificationBell.tsx      # Top-right notification icon
│           └── NotificationList.tsx      # Notification dropdown
└── pages/
    └── HRM/
        └── LeavePage.tsx           # Main leave management page
```

---

## 2. Dependencies

### Backend (Rust)

```toml
# hrm/Cargo.toml
[dependencies]
# Existing
sea-orm = { version = "0.12", features = ["runtime-tokio-native-tls", "sqlx-postgres", "uuid", "chrono"] }
thiserror = "1"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4", "serde"] }

# New for Leave Management
# (No new crates needed - using existing infrastructure)
```

### Frontend (React)

```json
// package.json
{
  "dependencies": {
    "antd": "^5.x",
    "dayjs": "^1.11.x",
    "@ant-design/icons": "^5.x"
  }
}
```

---

## 3. รายละเอียดการทำงาน (Implementation Details)

### 3.1 Database Schema (SeaORM Migrations)

#### Table: `leave_types`
```sql
CREATE TABLE leave_types (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(50) NOT NULL UNIQUE,          -- e.g., 'SICK', 'PERSONAL', 'VACATION'
    name VARCHAR(255) NOT NULL,                 -- e.g., 'ลาป่วย', 'ลากิจ', 'ลาพักร้อน'
    description TEXT,
    default_days INTEGER NOT NULL DEFAULT 0,   -- Default quota per year
    is_paid BOOLEAN NOT NULL DEFAULT true,     -- ลามีจ่ายหรือไม่
    is_active BOOLEAN NOT NULL DEFAULT true,
    requires_approval BOOLEAN NOT NULL DEFAULT true,
    min_days_notice INTEGER DEFAULT 1,         -- แจ้งล่วงหน้าอย่างน้อยกี่วัน
    max_consecutive_days INTEGER,               -- ลาติดต่อกันได้สูงสุดกี่วัน
    carry_forward BOOLEAN DEFAULT false,        -- ยกยอดไปปีหน้าได้หรือไม่
    max_carry_forward_days INTEGER,             -- ยกยอดได้สูงสุดกี่วัน
    approval_levels INTEGER DEFAULT 1,          -- *** NEW: ต้องอนุมัติกี่ระดับ
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_leave_types_code ON leave_types(code);
CREATE INDEX idx_leave_types_is_active ON leave_types(is_active);
```

#### Table: `leave_balances`
```sql
CREATE TABLE leave_balances (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id),
    leave_type_id UUID NOT NULL REFERENCES leave_types(id),
    year INTEGER NOT NULL,                     -- ปีที่คำนวณโควตา (e.g., 2024)
    entitled_days NUMERIC(5,1) NOT NULL DEFAULT 0,  -- วันลาที่มีสิทธิ์ทั้งหมด
    used_days NUMERIC(5,1) NOT NULL DEFAULT 0,      -- วันลาที่ใช้ไป
    pending_days NUMERIC(5,1) NOT NULL DEFAULT 0,     -- วันลาที่รออนุมัติ
    carried_forward_days NUMERIC(5,1) DEFAULT 0,     -- วันลายกยอดจากปีก่อน
    version INTEGER NOT NULL DEFAULT 1,               -- *** NEW: Optimistic locking
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    UNIQUE(employee_id, leave_type_id, year)
);

CREATE INDEX idx_leave_balances_employee_year ON leave_balances(employee_id, year);
CREATE INDEX idx_leave_balances_leave_type ON leave_balances(leave_type_id);
```

#### Table: `leave_requests`
```sql
CREATE TABLE leave_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id),
    leave_type_id UUID NOT NULL REFERENCES leave_types(id),
    
    -- Leave Period
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    total_days NUMERIC(5,1) NOT NULL,
    reason TEXT,
    
    -- Status
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING',  -- PENDING, APPROVED, REJECTED, CANCELLED
    rejection_reason TEXT,
    
    -- Contact during leave
    contact_phone VARCHAR(20),
    contact_email VARCHAR(255),
    assigned_person_id UUID REFERENCES employees(id),  -- มอบหมายงานให้
    
    -- Timestamps
    submitted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    processed_at TIMESTAMPTZ,
    processed_by UUID REFERENCES employees(id),
    
    -- Optimistic Locking
    version INTEGER NOT NULL DEFAULT 1,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_leave_requests_employee ON leave_requests(employee_id);
CREATE INDEX idx_leave_requests_status ON leave_requests(status);
CREATE INDEX idx_leave_requests_dates ON leave_requests(start_date, end_date);
CREATE INDEX idx_leave_requests_submitted_at ON leave_requests(submitted_at);
```

#### Table: `leave_approvals`
```sql
CREATE TABLE leave_approvals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    leave_request_id UUID NOT NULL REFERENCES leave_requests(id) ON DELETE CASCADE,
    
    -- Approval Chain (Level-based)
    level INTEGER NOT NULL DEFAULT 1,          -- ระดับการอนุมัติ (1 = หัวหน้างาน, 2 = HR)
    approver_id UUID NOT NULL REFERENCES employees(id),
    
    -- Decision
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING',  -- PENDING, APPROVED, REJECTED
    decision_at TIMESTAMPTZ,
    comments TEXT,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_leave_approvals_request ON leave_approvals(leave_request_id);
CREATE INDEX idx_leave_approvals_approver ON leave_approvals(approver_id);
CREATE INDEX idx_leave_approvals_status ON leave_approvals(status);
```

#### *** NEW: Table: `approval_chains` ***
```sql
CREATE TABLE approval_chains (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id),  -- พนักงานที่ต้องการอนุมัติ
    leave_type_id UUID NOT NULL REFERENCES leave_types(id), -- ประเภทการลา
    level INTEGER NOT NULL DEFAULT 1,                     -- ลำดับการอนุมัติ
    approver_id UUID NOT NULL REFERENCES employees(id), -- ผู้อนุมัติระดับนี้
    
    -- Override options
    is_active BOOLEAN NOT NULL DEFAULT true,
    effective_from DATE,                                  -- มีผลตั้งแต่วันที่
    effective_to DATE,                                    -- มีผลถึงวันที่ (NULL = ถาวร)
    reason VARCHAR(255),                                  -- เหตุผลที่ override (เช่น หัวหน้าปกติลาอยู่)
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    UNIQUE(employee_id, leave_type_id, level)
);

CREATE INDEX idx_approval_chains_employee ON approval_chains(employee_id);
CREATE INDEX idx_approval_chains_approver ON approval_chains(approver_id);
CREATE INDEX idx_approval_chains_active ON approval_chains(is_active, effective_from, effective_to);
```

#### Table: `notifications`
```sql
CREATE TABLE notifications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    
    -- Recipient & Sender
    recipient_id UUID NOT NULL REFERENCES employees(id),
    sender_id UUID REFERENCES employees(id),
    
    -- Notification Content
    type VARCHAR(50) NOT NULL,                 -- LEAVE_REQUEST_SUBMITTED, LEAVE_APPROVED, LEAVE_REJECTED, etc.
    title VARCHAR(255) NOT NULL,
    message TEXT NOT NULL,
    
    -- Related Entity Reference
    reference_type VARCHAR(50),                -- 'LEAVE_REQUEST', 'APPROVAL', etc.
    reference_id UUID,
    
    -- Read Status
    is_read BOOLEAN NOT NULL DEFAULT false,
    read_at TIMESTAMPTZ,
    
    -- Delivery
    delivery_method VARCHAR(20) DEFAULT 'SYSTEM',  -- SYSTEM, EMAIL, SMS
    is_delivered BOOLEAN NOT NULL DEFAULT false,
    delivered_at TIMESTAMPTZ,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_notifications_recipient ON notifications(recipient_id);
CREATE INDEX idx_notifications_is_read ON notifications(is_read);
CREATE INDEX idx_notifications_type ON notifications(type);
CREATE INDEX idx_notifications_created_at ON notifications(created_at DESC);
```

---

### 3.2 Domain Entities (Updated)

#### LeaveType Entity
```rust
pub struct LeaveType {
    pub id: Uuid,
    pub code: String,           // "SICK", "PERSONAL", "VACATION"
    pub name: String,           // "ลาป่วย", "ลากิจ", "ลาพักร้อน"
    pub description: Option<String>,
    pub default_days: i32,      // วันลามาตรฐานต่อปี
    pub is_paid: bool,          // ลามีจ่าย
    pub is_active: bool,
    pub requires_approval: bool,
    pub min_days_notice: i32,
    pub max_consecutive_days: Option<i32>,
    pub carry_forward: bool,
    pub max_carry_forward_days: Option<i32>,
    pub approval_levels: i32,   // *** NEW: ต้องอนุมัติกี่ระดับ
}
```

#### LeaveBalance Entity
```rust
pub struct LeaveBalance {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub year: i32,
    pub entitled_days: Decimal,
    pub used_days: Decimal,
    pub pending_days: Decimal,
    pub carried_forward_days: Decimal,
    pub version: i32,           // *** NEW: Optimistic locking
}

impl LeaveBalance {
    pub fn available_days(&self) -> Decimal {
        self.entitled_days + self.carried_forward_days - self.used_days - self.pending_days
    }
    
    pub fn can_deduct(&self, days: Decimal) -> bool {
        self.available_days() >= days
    }
    
    pub fn deduct(&mut self, days: Decimal) -> Result<(), InsufficientBalanceError> {
        if !self.can_deduct(days) {
            return Err(InsufficientBalanceError {
                requested: days,
                available: self.available_days(),
            });
        }
        self.used_days += days;
        self.version += 1;
        Ok(())
    }
    
    pub fn release_pending(&mut self, days: Decimal) {
        self.pending_days = (self.pending_days - days).max(Decimal::ZERO);
    }
}
```

#### LeaveRequest Entity
```rust
pub struct LeaveRequest {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub total_days: Decimal,
    pub reason: Option<String>,
    pub status: LeaveStatus,
    pub rejection_reason: Option<String>,
    pub contact_phone: Option<String>,
    pub contact_email: Option<String>,
    pub assigned_person_id: Option<Uuid>,
    pub submitted_at: DateTime<Utc>,
    pub processed_at: Option<DateTime<Utc>>,
    pub processed_by: Option<Uuid>,
    pub version: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaveStatus {
    Pending,
    Approved,
    Rejected,
    Cancelled,
}
```

#### *** NEW: ApprovalChain Entity ***
```rust
pub struct ApprovalChain {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub level: i32,
    pub approver_id: Uuid,
    pub is_active: bool,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub reason: Option<String>,
}

impl ApprovalChain {
    pub fn is_effective(&self, date: NaiveDate) -> bool {
        self.is_active
            && self.effective_from.map(|d| date >= d).unwrap_or(true)
            && self.effective_to.map(|d| date <= d).unwrap_or(true)
    }
}
```

#### LeaveApproval Entity
```rust
pub struct LeaveApproval {
    pub id: Uuid,
    pub leave_request_id: Uuid,
    pub level: i32,
    pub approver_id: Uuid,
    pub status: ApprovalStatus,
    pub decision_at: Option<DateTime<Utc>>,
    pub comments: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
}
```

#### Notification Entity
```rust
pub struct Notification {
    pub id: Uuid,
    pub recipient_id: Uuid,
    pub sender_id: Option<Uuid>,
    pub notification_type: NotificationType,
    pub title: String,
    pub message: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub is_read: bool,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub enum NotificationType {
    LeaveRequestSubmitted,
    LeaveApproved,
    LeaveRejected,
    LeaveReminder,
    ApprovalRequired,
}
```

---

### *** NEW: 3.3 Approver Determination Logic ***

#### Logic Flow: หา Approver ของ Employee

```
┌─────────────────────────────────────────────────────────────────┐
│                    APPROVER DETERMINATION FLOW                   │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 1. ดึง Leave Request    │
                    │    ของ Employee        │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 2. ดึง Leave Type      │
                    │    และ approval_levels │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 3. Check ApprovalChain │──────────────────┐
                    │    สำหรับ Employee นั้น │                  │
                    └───────────┬───────────┘                  │
                                │                               │
              ┌─────────────────┼─────────────────┐            │
              │                 │                 │            │
              ▼                 ▼                 ▼            │
     ┌─────────────┐   ┌─────────────┐   ┌─────────────┐       │
     │ Override    │   │ Default     │   │ No Chain    │       │
     │ Exists?     │   │ Manager      │   │ Found?      │       │
     │ (Active &   │   │ (from Dept)  │──────►Fallback │       │
     │ Effective)  │   │              │   │ to HR       │       │
     └──────┬──────┘   └──────┬──────┘   └─────────────┘       │
            │                 │                               │
            ▼                 │                               │
     ┌─────────────┐         │                               │
     │ Use Override │         │                               │
     │ Approver     │         │                               │
     └──────┬──────┘         │                               │
            │                 │                               │
            └────────┬────────┘                               │
                     │                                         │
                     ▼                                         │
            ┌─────────────────┐                                │
            │ Create Approval │                                │
            │ Chain for each  │                                │
            │ Level (1..N)    │                                │
            └─────────────────┘                                │
                                                                  │
                                                                  ▼
                                                    ┌─────────────────────┐
                                                    │ 4. Create NOTIFY to  │
                                                    │    Approver(s)      │
                                                    └─────────────────────┘
```

#### Algorithm: `determine_approvers(employee_id, leave_type_id)`

```rust
/// หา list ของ approvers ตามลำดับ approval_levels
async fn determine_approvers(
    &self,
    employee_id: Uuid,
    leave_type_id: Uuid,
) -> Result<Vec<Uuid>, DomainError> {
    // 1. ดึง leave_type เพื่อรู้ approval_levels
    let leave_type = self.leave_type_repo.find_by_id(leave_type_id).await?;
    if leave_type.approval_levels == 0 {
        return Ok(vec![]); // ไม่ต้องอนุมัติ
    }
    
    // 2. หา default manager จาก employee.department.manager_id
    let employee = self.employee_repo.find_by_id(employee_id).await?;
    let default_manager = employee.manager_id;
    
    // 3. Check for override chains (custom approvers)
    let override_chains = self.approval_chain_repo
        .find_active_for_employee(employee_id, leave_type_id)
        .await?;
    
    let mut approvers: Vec<Uuid> = vec![];
    let today = Utc::now().date_naive();
    
    // 4. Build approval chain based on levels
    for level in 1..=leave_type.approval_levels {
        let approver_id = match override_chains.iter().find(|c| c.level == level) {
            Some(chain) if chain.is_effective(today) => {
                // Use custom approver from override
                chain.approver_id
            }
            _ => {
                // Use default manager/HR based on level
                match level {
                    1 => default_manager,                    // Level 1 = Direct Manager
                    2 => self.get_hr_approver().await?,      // Level 2 = HR
                    _ => self.get_director_approver().await?, // Level 3+ = Director
                }
            }
        };
        
        // Skip if approver == employee (no self-approval)
        if approver_id != employee_id {
            approvers.push(approver_id);
        } else {
            // Find alternate approver
            let alternate = self.find_alternate_approver(approver_id).await?;
            approvers.push(alternate);
        }
    }
    
    Ok(approvers)
}
```

---

### *** NEW: 3.4 Balance Update Flow (เมื่อ Approve) ***

#### Transaction Flow: Approve → Deduct Balance

```
┌─────────────────────────────────────────────────────────────────┐
│                    APPROVAL & BALANCE UPDATE FLOW                │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 1. Approver clicks     │
                    │    "Approve"           │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 2. Start Transaction   │
                    │    (Database Lock)     │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 3. Lock LeaveBalance   │
                    │    with version check  │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 4. Check Balance       │──────────────────┐
                    │    available >= total  │                  │
                    └───────────┬───────────┘                  │
                                │                               │
              ┌─────────────────┴─────────────────┐             │
              │                                   │             │
              ▼                                   ▼             │
     ┌─────────────────┐                 ┌─────────────────┐     │
     │ Sufficient?    │                 │ Insufficient?   │     │
     │ YES            │                 │ Return Error    │     │
     └────────┬────────┘                 │ with available │     │
              │                           │ balance        │     │
              │                           └─────────────────┘     │
              │                                                       │
              ▼                                                       │
     ┌─────────────────────┐                                          │
     │ 5. Update LeaveBalance │                                      │
     │    used_days += total  │                                      │
     │    pending_days -= total│                                     │
     │    version += 1         │                                      │
     │    (Optimistic Lock)   │                                      │
     └───────────┬───────────┘                                      │
                 │                                                   │
                 ▼                                                   │
     ┌─────────────────────┐                                          │
     │ 6. Update LeaveRequest │                                      │
     │    status = APPROVED  │                                      │
     │    processed_at = now │                                      │
     │    processed_by = uid │                                      │
     └───────────┬───────────┘                                      │
                 │                                                   │
                 ▼                                                   │
     ┌─────────────────────┐                                          │
     │ 7. Create NOTIFY to  │────────────────────────────────────────►│
     │    Employee          │  Notify employee of approval          │
     └───────────┬───────────┘                                       │
                 │                                                   │
                 ▼                                                   │
     ┌─────────────────────┐                                          │
     │ 8. COMMIT Transaction│                                          │
     └─────────────────────┘                                          │
```

#### Transaction Flow: Reject → Release Pending

```
┌─────────────────────────────────────────────────────────────────┐
│                    REJECTION & PENDING RELEASE FLOW              │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 1. Approver clicks     │
                    │    "Reject" + reason   │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 2. Start Transaction   │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 3. Lock LeaveBalance   │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 4. Update LeaveBalance │
                    │    pending_days -= total│                                     │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 5. Update LeaveRequest │
                    │    status = REJECTED   │
                    │    rejection_reason=.. │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 6. Create NOTIFY to    │
                    │    Employee            │
                    └───────────┬───────────┘
                                │
                                ▼
                    ┌───────────────────────┐
                    │ 7. COMMIT Transaction  │
                    └───────────────────────┘
```

#### Application Service: ApprovalService

```rust
pub struct ApprovalService {
    leave_request_repo: Arc<dyn LeaveRequestRepository>,
    leave_balance_repo: Arc<dyn LeaveBalanceRepository>,
    approval_repo: Arc<dyn LeaveApprovalRepository>,
    notification_service: Arc<NotificationService>,
    employee_repo: Arc<dyn EmployeeRepository>,
}

impl ApprovalService {
    /// อนุมัติคำขอลา - พร้อม update balance
    pub async fn approve(
        &self,
        request_id: Uuid,
        approver_id: Uuid,
        comments: Option<String>,
    ) -> Result<LeaveRequest, ApprovalError> {
        // 1. Start transaction
        let mut tx = self.db.begin().await?;
        
        // 2. ดึง leave request + lock
        let request = self.leave_request_repo
            .find_by_id_with_lock(&mut tx, request_id)
            .await?
            .ok_or(ApprovalError::RequestNotFound)?;
        
        // 3. Validate: เฉพาะ Pending เท่านั้น
        if request.status != LeaveStatus::Pending {
            return Err(ApprovalError::InvalidStatus(request.status.clone()));
        }
        
        // 4. Validate: approver มีสิทธิ์หรือไม่
        let approval = self.approval_repo
            .find_pending_for(request_id, approver_id)
            .await?
            .ok_or(ApprovalError::NotAuthorized)?;
        
        // 5. Find & lock balance
        let year = request.start_date.year();
        let mut balance = self.leave_balance_repo
            .find_by_employee_leave_type_year(&mut tx, request.employee_id, request.leave_type_id, year)
            .await?
            .ok_or(ApprovalError::BalanceNotFound)?;
        
        // 6. Check sufficient balance
        if !balance.can_deduct(request.total_days) {
            return Err(ApprovalError::InsufficientBalance {
                requested: request.total_days,
                available: balance.available_days(),
            });
        }
        
        // 7. Update balance: เพิ่ม used_days, ลด pending_days
        balance.deduct(request.total_days)?;  // used_days += total
        balance.release_pending(request.total_days); // pending_days -= total
        self.leave_balance_repo.update(&mut tx, &balance).await?;
        
        // 8. Update approval record
        let mut approval = approval;
        approval.status = ApprovalStatus::Approved;
        approval.decision_at = Some(Utc::now());
        approval.comments = comments;
        self.approval_repo.update(&mut tx, &approval).await?;
        
        // 9. Check if all approvals complete
        let all_approved = self.approval_repo
            .are_all_approved(&mut tx, request_id)
            .await?;
        
        if all_approved {
            // 10. Update request status to APPROVED
            let mut request = request;
            request.status = LeaveStatus::Approved;
            request.processed_at = Some(Utc::now());
            request.processed_by = Some(approver_id);
            self.leave_request_repo.update(&mut tx, &request).await?;
            
            // 11. Create notification to employee
            self.notification_service.create(
                &mut tx,
                request.employee_id,
                Some(approver_id),
                NotificationType::LeaveApproved,
                "คำขอลาได้รับการอนุมัติ",
                &format!("คำขอลาของคุณ {} ถึง {} ได้รับการอนุมัติแล้ว", 
                    request.start_date, request.end_date),
                Some("LEAVE_REQUEST".to_string()),
                Some(request_id),
            ).await?;
        } else {
            // ยังมี level อื่นต้อง approve -> แจ้ง approver ถัดไป
            let next_approver = self.approval_repo
                .get_next_pending_approver(&mut tx, request_id)
                .await?;
            
            if let Some(next) = next_approver {
                self.notification_service.create(
                    &mut tx,
                    next,
                    Some(approver_id),
                    NotificationType::ApprovalRequired,
                    "มีคำขอลารอการอนุมัติ",
                    &format!("มีคำขอลารอการอนุมัติจากพนักงาน กรุณาตรวจสอบ"),
                    Some("LEAVE_REQUEST".to_string()),
                    Some(request_id),
                ).await?;
            }
        }
        
        // 12. Commit
        tx.commit().await?;
        
        Ok(request)
    }
    
    /// ปฏิเสธคำขอลา - release pending balance
    pub async fn reject(
        &self,
        request_id: Uuid,
        approver_id: Uuid,
        reason: String,
        comments: Option<String>,
    ) -> Result<LeaveRequest, ApprovalError> {
        let mut tx = self.db.begin().await?;
        
        // 1. ดึง + lock request
        let request = self.leave_request_repo
            .find_by_id_with_lock(&mut tx, request_id)
            .await?
            .ok_or(ApprovalError::RequestNotFound)?;
        
        if request.status != LeaveStatus::Pending {
            return Err(ApprovalError::InvalidStatus(request.status.clone()));
        }
        
        // 2. Update approval record
        let approval = self.approval_repo
            .find_pending_for(request_id, approver_id)
            .await?
            .ok_or(ApprovalError::NotAuthorized)?;
        
        let mut approval = approval;
        approval.status = ApprovalStatus::Rejected;
        approval.decision_at = Some(Utc::now());
        approval.comments = comments;
        self.approval_repo.update(&mut tx, &approval).await?;
        
        // 3. Release pending balance
        let year = request.start_date.year();
        if let Some(mut balance) = self.leave_balance_repo
            .find_by_employee_leave_type_year(&mut tx, request.employee_id, request.leave_type_id, year)
            .await?
        {
            balance.release_pending(request.total_days);
            self.leave_balance_repo.update(&mut tx, &balance).await?;
        }
        
        // 4. Update request status to REJECTED
        let mut request = request;
        request.status = LeaveStatus::Rejected;
        request.rejection_reason = Some(reason);
        request.processed_at = Some(Utc::now());
        request.processed_by = Some(approver_id);
        self.leave_request_repo.update(&mut tx, &request).await?;
        
        // 5. Notify employee
        self.notification_service.create(
            &mut tx,
            request.employee_id,
            Some(approver_id),
            NotificationType::LeaveRejected,
            "คำขอลาถูกปฏิเสธ",
            &format!("คำขอลาของคุณถูกปฏิเสธ: {}", reason),
            Some("LEAVE_REQUEST".to_string()),
            Some(request_id),
        ).await?;
        
        tx.commit().await?;
        
        Ok(request)
    }
}
```

---

### 3.5 Domain Events

```rust
// Emitted when a leave request is submitted
pub struct LeaveRequestSubmitted {
    pub request_id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub total_days: Decimal,
    pub submitted_at: DateTime<Utc>,
}

// Emitted when a leave request is approved
pub struct LeaveRequestApproved {
    pub request_id: Uuid,
    pub employee_id: Uuid,
    pub approved_by: Uuid,
    pub approved_at: DateTime<Utc>,
}

// Emitted when a leave request is rejected
pub struct LeaveRequestRejected {
    pub request_id: Uuid,
    pub employee_id: Uuid,
    pub rejected_by: Uuid,
    pub reason: String,
    pub rejected_at: DateTime<Utc>,
}
```

---

### 3.6 API Endpoints

#### Leave Types
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/leave-types` | List all active leave types |
| GET | `/api/v1/leave-types/{id}` | Get leave type by ID |
| POST | `/api/v1/leave-types` | Create new leave type (Admin) |
| PUT | `/api/v1/leave-types/{id}` | Update leave type (Admin) |
| DELETE | `/api/v1/leave-types/{id}` | Soft delete leave type (Admin) |

#### Leave Balances
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/leave-balances` | Get my leave balances |
| GET | `/api/v1/leave-balances/{employee_id}` | Get employee's balances (Manager/HR) |
| POST | `/api/v1/leave-balances/initialize` | Initialize balances for new year |
| PUT | `/api/v1/leave-balances/{id}/adjust` | Manual adjustment (Admin) |

#### Leave Requests
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/leave-requests` | List my leave requests |
| GET | `/api/v1/leave-requests/{id}` | Get leave request details |
| POST | `/api/v1/leave-requests` | Submit new leave request |
| PUT | `/api/v1/leave-requests/{id}` | Update pending request |
| DELETE | `/api/v1/leave-requests/{id}` | Cancel pending request |
| GET | `/api/v1/leave-requests/calendar` | Get calendar view data |

#### Approval Workflow
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/approvals/pending` | Get pending approvals for current user |
| GET | `/api/v1/approvals/history` | Get approval history |
| POST | `/api/v1/approvals/{request_id}/approve` | Approve leave request |
| POST | `/api/v1/approvals/{request_id}/reject` | Reject leave request |

#### *** NEW: Approval Chain Management ***
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/approval-chains/{employee_id}` | Get approval chains for employee |
| POST | `/api/v1/approval-chains` | Create/override approver |
| DELETE | `/api/v1/approval-chains/{id}` | Remove override |

#### Notifications
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/notifications` | Get my notifications |
| GET | `/api/v1/notifications/unread-count` | Get unread count |
| PUT | `/api/v1/notifications/{id}/read` | Mark as read |
| PUT | `/api/v1/notifications/read-all` | Mark all as read |

---

### 3.7 Frontend Components

#### LeaveDashboard.tsx
```
Features:
- Leave balance cards showing available days per type
- Recent requests summary
- Quick action buttons (New Request)
- Calendar preview
- Notification bell (unread count)

State:
- leaveBalances: LeaveBalance[]
- recentRequests: LeaveRequest[]
- unreadCount: number
```

#### LeaveRequest.tsx
```
Features:
- Leave type dropdown (fetched from API)
- Date range picker with disabled dates
- Auto-calculate total days
- Show remaining balance before submission
- Validation: min notice days, max consecutive days
- Assign person dropdown
- Contact info fields

Validation:
- Cannot exceed available balance
- Must respect min_days_notice
- Cannot exceed max_consecutive_days
- Cannot overlap with existing approved leaves
```

#### LeaveBalance.tsx
```
Features:
- Grid of balance cards (one per leave type)
- Show: entitled, used, pending, available
- Progress bar visualization
- Year selector dropdown

Balance Card:
- Leave type name & icon
- Circular progress for usage
- "Used X of Y days"
- Available: Z days
```

#### ApprovalDashboard.tsx
```
Features:
- Tabs: Pending / History
- Filter by date range, employee
- Sort by submission date, urgency

ApprovalItem.tsx:
- Employee info
- Leave type & dates
- Total days
- Reason preview
- Action buttons: View Details, Approve, Reject

ApprovalModal.tsx:
- Full request details
- Approve/Reject toggle
- Comments textarea (required for rejection)
- Confirm button
```

#### NotificationBell.tsx
```
Features:
- Badge with unread count
- Dropdown on click showing recent 5
- Click to navigate to related page
- Mark all read action
```

---

## 4. ข้อควรระวัง / Edge Cases

### 4.1 Leave Balance Calculation
- **Overlap Prevention**: When approving, check if dates overlap with existing approved leaves
- **Carry Forward**: Only apply if `carry_forward = true` and within `max_carry_forward_days`
- **Year Rollover**: Balance calculation must consider `year` parameter
- **Partial Days**: Handle half-day leaves (0.5 days)

### 4.2 *** UPDATED: Approval Workflow ***
- **Multi-level Approval**: Based on `leave_type.approval_levels` (e.g., 1=Manager only, 2=Manager+HR, 3+=Manager+HR+Director)
- **Approver Absence**: 
  - Check if approver is on leave → find alternate
  - Use `approval_chain` override for custom approver assignment
- **Self-Approval Prevention**: System MUST reject if `approver_id == employee_id`
- **Concurrent Requests**: Handle pending requests properly when calculating available balance
- **Approver Determination Priority**:
  1. Override chain (approval_chains) if active & effective
  2. Default manager (employee.manager_id)
  3. Fallback to HR approver

### 4.3 *** NEW: Balance Update Edge Cases ***
- **Insufficient Balance at Approval Time**:
  - Return error with current available balance
  - Employee must cancel or reduce days
  - Balance may have changed between request and approval
  
- **Race Condition Prevention**:
  - Use optimistic locking with `version` field
  - Transaction isolation level: SERIALIZABLE for balance updates
  
- **Partial Approval** (Multi-level):
  - Balance deducted only when ALL levels approved
  - Pending days released if rejected at any level

- **Undo/Rollback After Rejection**:
  - `pending_days` automatically released on rejection
  - No manual intervention needed

### 4.4 Validation Rules
- **Minimum Notice**: Must submit at least `min_days_notice` days before
- **Maximum Consecutive**: Cannot exceed `max_consecutive_days`
- **Balance Check**: 
  - At request time: `total_days` must not exceed `available_days - pending_days`
  - At approval time: Re-check balance (may have changed)
- **Date Range**: `end_date` must be >= `start_date`

### 4.5 Error Handling
- **Insufficient Balance**: Show error with current available balance
- **Overlap Conflict**: Show conflicting leave dates
- **Past Date**: Cannot apply for past dates
- **Weekend/Holiday**: Exclude weekends from day calculation (configurable)
- **Concurrent Modification**: Optimistic lock failure → retry or show conflict

### 4.6 Notifications
- **Batch Notification**: When leave approved, notify employee + next-level approver
- **Unread Cleanup**: Archive old read notifications (older than 90 days)
- **Real-time**: Consider WebSocket/SSE for live updates (optional)

### 4.7 Concurrency
- **Optimistic Locking**: Use `version` field to prevent concurrent modifications
- **Race Condition**: Handle simultaneous approval/rejection attempts

---

## 5. Implementation Sequence

### Phase 1: Database & Domain
1. Create SeaORM migrations for all 6 tables (including approval_chains)
2. Define domain entities and value objects
3. Define repository traits (including ApprovalChainRepository)
4. Implement domain service for balance calculation

### Phase 2: Application Layer
1. LeaveTypeService - CRUD operations
2. LeaveBalanceService - Balance management
3. LeaveRequestService - Submit/update/cancel requests
4. **ApproverService** - *** NEW: Approver determination logic ***
5. **ApprovalService** - *** ENHANCED: Approve/reject with balance update ***
6. NotificationService - Create notifications

### Phase 3: Infrastructure
1. SeaORM entity definitions (including approval_chain_entity)
2. Repository implementations
3. Entity <-> Domain mappers

### Phase 4: Presentation (Backend)
1. REST handlers for all endpoints
2. Route registration in main.rs
3. Error mapping (DomainError -> HTTP Status)

### Phase 5: Frontend
1. TypeScript types/interfaces
2. API service functions
3. Custom hooks
4. UI Components (Dashboard, Request Form, Approval, etc.)
5. Integration with existing auth flow

---

## 6. Existing Integration Points

### With Existing HRM Module
- Reuse `Employee` entity from `hrm::domain::entity::Employee`
- Reuse `EmployeeRepository` trait
- Share employee data across leave management
- **NEW**: Use `manager_id` from Employee for default approver

### With Authentication
- JWT token contains `employee_id`
- Role-based access: `ADMIN`, `MANAGER`, `HR`, `EMPLOYEE`
- Manager sees only their subordinates' requests
- HR sees all requests

### With Notification System
- Extend existing `Notification` entity if exists
- Notification types: `LEAVE_REQUEST_SUBMITTED`, `LEAVE_APPROVED`, `LEAVE_REJECTED`, `LEAVE_REMINDER`, `APPROVAL_REQUIRED`
