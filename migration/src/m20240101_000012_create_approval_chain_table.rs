//! Create approval chain table
//!
//! This migration creates the approval_chains table for managing
//! custom approval hierarchies for specific employees or leave types.
//! This allows overriding the default manager-based approval flow.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(ApprovalChain::Table)
                    .col(
                        ColumnDef::new(ApprovalChain::Id)
                            .uuid()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(ColumnDef::new(ApprovalChain::EmployeeId).uuid().not_null())
                    .col(ColumnDef::new(ApprovalChain::LeaveTypeId).uuid().not_null())
                    .col(
                        ColumnDef::new(ApprovalChain::Level)
                            .integer()
                            .not_null()
                            .default(1),
                    )
                    .col(ColumnDef::new(ApprovalChain::ApproverId).uuid().not_null())
                    .col(
                        ColumnDef::new(ApprovalChain::IsActive)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .col(ColumnDef::new(ApprovalChain::EffectiveFrom).date().null())
                    .col(ColumnDef::new(ApprovalChain::EffectiveTo).date().null())
                    .col(ColumnDef::new(ApprovalChain::Reason).string_len(255).null())
                    .col(
                        ColumnDef::new(ApprovalChain::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(ApprovalChain::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_approval_chain_employee")
                            .from(ApprovalChain::Table, ApprovalChain::EmployeeId)
                            .to(Employee::Table, Employee::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_approval_chain_leave_type")
                            .from(ApprovalChain::Table, ApprovalChain::LeaveTypeId)
                            .to(LeaveType::Table, LeaveType::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_approval_chain_approver")
                            .from(ApprovalChain::Table, ApprovalChain::ApproverId)
                            .to(Employee::Table, Employee::Id)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .to_owned(),
            )
            .await?;

        // Create unique index for employee, leave_type, level
        manager
            .create_index(
                Index::create()
                    .name("idx_approval_chains_unique_employee_type_level")
                    .table(ApprovalChain::Table)
                    .col(ApprovalChain::EmployeeId)
                    .col(ApprovalChain::LeaveTypeId)
                    .col(ApprovalChain::Level)
                    .unique()
                    .to_owned(),
            )
            .await?;

        // Create indexes for approval_chains
        manager
            .create_index(
                Index::create()
                    .name("idx_approval_chains_employee")
                    .table(ApprovalChain::Table)
                    .col(ApprovalChain::EmployeeId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_approval_chains_approver")
                    .table(ApprovalChain::Table)
                    .col(ApprovalChain::ApproverId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_approval_chains_active")
                    .table(ApprovalChain::Table)
                    .col(ApprovalChain::IsActive)
                    .col(ApprovalChain::EffectiveFrom)
                    .col(ApprovalChain::EffectiveTo)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(ApprovalChain::Table).to_owned())
            .await?;

        Ok(())
    }
}

/// Table definitions
#[derive(Iden)]
#[iden = "approval_chains"]
pub enum ApprovalChain {
    Table,
    Id,
    EmployeeId,
    LeaveTypeId,
    Level,
    ApproverId,
    IsActive,
    EffectiveFrom,
    EffectiveTo,
    Reason,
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

// Reference to LeaveType table (created in earlier migration)
#[derive(Iden)]
#[iden = "leave_types"]
pub enum LeaveType {
    Table,
    Id,
}
