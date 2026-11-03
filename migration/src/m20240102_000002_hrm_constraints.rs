//! Integrity constraints for the HRM leave tables.
//!
//! Without these the leave workflow can silently corrupt itself:
//!   * two balance rows for the same (employee, leave type, year) make
//!     `find_by_employee_leave_type_year(...).one()` non-deterministic
//!   * two approval rows for the same (request, approver) make
//!     `find_by_request_and_approver(...).one()` non-deterministic
//!   * two chain entries at the same level for one employee/leave type make the
//!     resolved approval order ambiguous

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240102_000002_hrm_constraints"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE UNIQUE INDEX IF NOT EXISTS uq_leave_balances_employee_type_year
                    ON leave_balances (employee_id, leave_type_id, year);

                CREATE UNIQUE INDEX IF NOT EXISTS uq_leave_approvals_request_level
                    ON leave_approvals (leave_request_id, level);

                CREATE UNIQUE INDEX IF NOT EXISTS uq_leave_approvals_request_approver
                    ON leave_approvals (leave_request_id, approver_id);

                CREATE UNIQUE INDEX IF NOT EXISTS uq_approval_chains_employee_type_level
                    ON approval_chains (employee_id, leave_type_id, level);

                CREATE INDEX IF NOT EXISTS idx_notifications_recipient_unread
                    ON notifications (recipient_id, is_read, created_at DESC);

                CREATE INDEX IF NOT EXISTS idx_leave_requests_employee_status
                    ON leave_requests (employee_id, status, start_date DESC);

                CREATE INDEX IF NOT EXISTS idx_leave_approvals_approver_status
                    ON leave_approvals (approver_id, status);
                "#,
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                DROP INDEX IF EXISTS idx_leave_approvals_approver_status;
                DROP INDEX IF EXISTS idx_leave_requests_employee_status;
                DROP INDEX IF EXISTS idx_notifications_recipient_unread;
                DROP INDEX IF EXISTS uq_approval_chains_employee_type_level;
                DROP INDEX IF EXISTS uq_leave_approvals_request_approver;
                DROP INDEX IF EXISTS uq_leave_approvals_request_level;
                DROP INDEX IF EXISTS uq_leave_balances_employee_type_year;
                "#,
            )
            .await?;

        Ok(())
    }
}
