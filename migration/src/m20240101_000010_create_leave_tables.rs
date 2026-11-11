//! Create leave management tables
//!
//! This migration creates:
//! - leave_types: Types of leave (sick, personal, vacation, etc.)
//! - leave_balances: Employee leave quotas per year
//! - leave_requests: Leave request records
//! - leave_approvals: Approval records per request

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Create leave_types table
        manager
            .create_table(
                Table::create()
                    .table(LeaveType::Table)
                    .col(
                        ColumnDef::new(LeaveType::Id)
                            .uuid()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(LeaveType::Code)
                            .string()
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(LeaveType::Name).string().not_null())
                    .col(ColumnDef::new(LeaveType::Description).text().null())
                    .col(
                        ColumnDef::new(LeaveType::DefaultDays)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(LeaveType::IsPaid)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .col(
                        ColumnDef::new(LeaveType::IsActive)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .col(
                        ColumnDef::new(LeaveType::RequiresApproval)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .col(
                        ColumnDef::new(LeaveType::MinDaysNotice)
                            .integer()
                            .default(1),
                    )
                    .col(
                        ColumnDef::new(LeaveType::MaxConsecutiveDays)
                            .integer()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(LeaveType::CarryForward)
                            .boolean()
                            .default(false),
                    )
                    .col(
                        ColumnDef::new(LeaveType::MaxCarryForwardDays)
                            .integer()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(LeaveType::ApprovalLevels)
                            .integer()
                            .not_null()
                            .default(1),
                    )
                    .col(
                        ColumnDef::new(LeaveType::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(LeaveType::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        // Create indexes for leave_types
        manager
            .create_index(
                Index::create()
                    .name("idx_leave_types_code")
                    .table(LeaveType::Table)
                    .col(LeaveType::Code)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_leave_types_is_active")
                    .table(LeaveType::Table)
                    .col(LeaveType::IsActive)
                    .to_owned(),
            )
            .await?;

        // Create leave_balances table
        manager
            .create_table(
                Table::create()
                    .table(LeaveBalance::Table)
                    .col(
                        ColumnDef::new(LeaveBalance::Id)
                            .uuid()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(ColumnDef::new(LeaveBalance::EmployeeId).uuid().not_null())
                    .col(ColumnDef::new(LeaveBalance::LeaveTypeId).uuid().not_null())
                    .col(ColumnDef::new(LeaveBalance::Year).integer().not_null())
                    .col(
                        ColumnDef::new(LeaveBalance::EntitledDays)
                            .decimal()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(LeaveBalance::UsedDays)
                            .decimal()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(LeaveBalance::PendingDays)
                            .decimal()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(LeaveBalance::CarriedForwardDays)
                            .decimal()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(LeaveBalance::Version)
                            .integer()
                            .not_null()
                            .default(1),
                    )
                    .col(
                        ColumnDef::new(LeaveBalance::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(LeaveBalance::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_leave_balance_employee")
                            .from(LeaveBalance::Table, LeaveBalance::EmployeeId)
                            .to(Employee::Table, Employee::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_leave_balance_leave_type")
                            .from(LeaveBalance::Table, LeaveBalance::LeaveTypeId)
                            .to(LeaveType::Table, LeaveType::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // Create unique index for employee, leave_type, year
        manager
            .create_index(
                Index::create()
                    .name("idx_leave_balances_unique_employee_year_type")
                    .table(LeaveBalance::Table)
                    .col(LeaveBalance::EmployeeId)
                    .col(LeaveBalance::LeaveTypeId)
                    .col(LeaveBalance::Year)
                    .unique()
                    .to_owned(),
            )
            .await?;

        // Create indexes for leave_balances
        manager
            .create_index(
                Index::create()
                    .name("idx_leave_balances_employee_year")
                    .table(LeaveBalance::Table)
                    .col(LeaveBalance::EmployeeId)
                    .col(LeaveBalance::Year)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_leave_balances_leave_type")
                    .table(LeaveBalance::Table)
                    .col(LeaveBalance::LeaveTypeId)
                    .to_owned(),
            )
            .await?;

        // Create leave_requests table
        manager
            .create_table(
                Table::create()
                    .table(LeaveRequest::Table)
                    .col(
                        ColumnDef::new(LeaveRequest::Id)
                            .uuid()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(ColumnDef::new(LeaveRequest::EmployeeId).uuid().not_null())
                    .col(ColumnDef::new(LeaveRequest::LeaveTypeId).uuid().not_null())
                    .col(ColumnDef::new(LeaveRequest::StartDate).date().not_null())
                    .col(ColumnDef::new(LeaveRequest::EndDate).date().not_null())
                    .col(ColumnDef::new(LeaveRequest::TotalDays).decimal().not_null())
                    .col(ColumnDef::new(LeaveRequest::Reason).text().null())
                    .col(
                        ColumnDef::new(LeaveRequest::Status)
                            .string()
                            .not_null()
                            .default("PENDING"),
                    )
                    .col(ColumnDef::new(LeaveRequest::RejectionReason).text().null())
                    .col(
                        ColumnDef::new(LeaveRequest::ContactPhone)
                            .string_len(20)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(LeaveRequest::ContactEmail)
                            .string_len(255)
                            .null(),
                    )
                    .col(ColumnDef::new(LeaveRequest::AssignedPersonId).uuid().null())
                    .col(
                        ColumnDef::new(LeaveRequest::SubmittedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(ColumnDef::new(LeaveRequest::ProcessedAt).timestamp().null())
                    .col(ColumnDef::new(LeaveRequest::ProcessedBy).uuid().null())
                    .col(
                        ColumnDef::new(LeaveRequest::Version)
                            .integer()
                            .not_null()
                            .default(1),
                    )
                    .col(
                        ColumnDef::new(LeaveRequest::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(LeaveRequest::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_leave_request_employee")
                            .from(LeaveRequest::Table, LeaveRequest::EmployeeId)
                            .to(Employee::Table, Employee::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_leave_request_leave_type")
                            .from(LeaveRequest::Table, LeaveRequest::LeaveTypeId)
                            .to(LeaveType::Table, LeaveType::Id)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_leave_request_assigned_person")
                            .from(LeaveRequest::Table, LeaveRequest::AssignedPersonId)
                            .to(Employee::Table, Employee::Id)
                            .on_delete(ForeignKeyAction::SetNull),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_leave_request_processed_by")
                            .from(LeaveRequest::Table, LeaveRequest::ProcessedBy)
                            .to(Employee::Table, Employee::Id)
                            .on_delete(ForeignKeyAction::SetNull),
                    )
                    .to_owned(),
            )
            .await?;

        // Create indexes for leave_requests
        manager
            .create_index(
                Index::create()
                    .name("idx_leave_requests_employee")
                    .table(LeaveRequest::Table)
                    .col(LeaveRequest::EmployeeId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_leave_requests_status")
                    .table(LeaveRequest::Table)
                    .col(LeaveRequest::Status)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_leave_requests_dates")
                    .table(LeaveRequest::Table)
                    .col(LeaveRequest::StartDate)
                    .col(LeaveRequest::EndDate)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_leave_requests_submitted_at")
                    .table(LeaveRequest::Table)
                    .col(LeaveRequest::SubmittedAt)
                    .to_owned(),
            )
            .await?;

        // Create leave_approvals table
        manager
            .create_table(
                Table::create()
                    .table(LeaveApproval::Table)
                    .col(
                        ColumnDef::new(LeaveApproval::Id)
                            .uuid()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(LeaveApproval::LeaveRequestId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(LeaveApproval::Level)
                            .integer()
                            .not_null()
                            .default(1),
                    )
                    .col(ColumnDef::new(LeaveApproval::ApproverId).uuid().not_null())
                    .col(
                        ColumnDef::new(LeaveApproval::Status)
                            .string()
                            .not_null()
                            .default("PENDING"),
                    )
                    .col(ColumnDef::new(LeaveApproval::DecisionAt).timestamp().null())
                    .col(ColumnDef::new(LeaveApproval::Comments).text().null())
                    .col(
                        ColumnDef::new(LeaveApproval::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(LeaveApproval::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_leave_approval_request")
                            .from(LeaveApproval::Table, LeaveApproval::LeaveRequestId)
                            .to(LeaveRequest::Table, LeaveRequest::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_leave_approval_approver")
                            .from(LeaveApproval::Table, LeaveApproval::ApproverId)
                            .to(Employee::Table, Employee::Id)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .to_owned(),
            )
            .await?;

        // Create indexes for leave_approvals
        manager
            .create_index(
                Index::create()
                    .name("idx_leave_approvals_request")
                    .table(LeaveApproval::Table)
                    .col(LeaveApproval::LeaveRequestId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_leave_approvals_approver")
                    .table(LeaveApproval::Table)
                    .col(LeaveApproval::ApproverId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_leave_approvals_status")
                    .table(LeaveApproval::Table)
                    .col(LeaveApproval::Status)
                    .to_owned(),
            )
            .await?;

        // Note: Default leave types can be inserted via SQL script after migration
        // Example SQL:
        // INSERT INTO leave_types (code, name, description, default_days, is_paid, approval_levels, is_active) VALUES
        // ('SICK', 'ลาป่วย', 'การลาป่วย', 30, true, 1, true),
        // ('PERSONAL', 'ลากิจ', 'การลากิจ', 10, true, 1, true),
        // ('VACATION', 'ลาพักร้อน', 'การลาพักร้อน', 6, true, 1, true),
        // ('MATERNITY', 'ลาคลอด', 'การลาคลอดบุตร', 90, true, 2, true),
        // ('PATERNITY', 'ลาบุพกาล', 'การลาบุพกาล', 15, true, 1, true),
        // ('STUDY', 'ลาศึกษา', 'การลาศึกษา/อบรม', 5, false, 1, true);

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Drop tables in reverse order of creation (respecting foreign keys)
        manager
            .drop_table(Table::drop().table(LeaveApproval::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(LeaveRequest::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(LeaveBalance::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(LeaveType::Table).to_owned())
            .await?;

        Ok(())
    }
}

/// Table definitions
#[derive(Iden)]
#[iden = "leave_types"]
pub enum LeaveType {
    Table,
    Id,
    Code,
    Name,
    Description,
    DefaultDays,
    IsPaid,
    IsActive,
    RequiresApproval,
    MinDaysNotice,
    MaxConsecutiveDays,
    CarryForward,
    MaxCarryForwardDays,
    ApprovalLevels,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
#[iden = "leave_balances"]
pub enum LeaveBalance {
    Table,
    Id,
    EmployeeId,
    LeaveTypeId,
    Year,
    EntitledDays,
    UsedDays,
    PendingDays,
    CarriedForwardDays,
    Version,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
#[iden = "leave_requests"]
pub enum LeaveRequest {
    Table,
    Id,
    EmployeeId,
    LeaveTypeId,
    StartDate,
    EndDate,
    TotalDays,
    Reason,
    Status,
    RejectionReason,
    ContactPhone,
    ContactEmail,
    AssignedPersonId,
    SubmittedAt,
    ProcessedAt,
    ProcessedBy,
    Version,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
#[iden = "leave_approvals"]
pub enum LeaveApproval {
    Table,
    Id,
    LeaveRequestId,
    Level,
    ApproverId,
    Status,
    DecisionAt,
    Comments,
    CreatedAt,
    UpdatedAt,
}

// Reference to Employee table (created in earlier migration)
#[derive(Iden)]
#[iden = "employees"]
pub enum Employee {
    Table,
    Id,
}
