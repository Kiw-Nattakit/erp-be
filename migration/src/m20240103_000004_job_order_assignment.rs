//! เพิ่มผู้รับผิดชอบและกำหนดเสร็จให้ใบสั่งงาน
//!
//! เดิมใบสั่งงานไม่มี `assignee_id` / `due_date` ทำให้ไม่รู้ว่าใครทำและต้องเสร็จเมื่อไร
//! - `assignee_id` อ้าง `employees` (ON DELETE SET NULL: พนักงานลาออกไม่ควรพาใบงานหาย)
//! - `due_date` เป็นวันที่ (ไม่ใช้ timestamp เพราะกำหนดเสร็จระดับวัน)

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240103_000004_job_order_assignment"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                ALTER TABLE job_orders
                    ADD COLUMN IF NOT EXISTS assignee_id UUID,
                    ADD COLUMN IF NOT EXISTS due_date DATE;

                DO $$
                BEGIN
                    IF NOT EXISTS (
                        SELECT 1 FROM pg_constraint WHERE conname = 'fk_job_orders_assignee'
                    ) THEN
                        ALTER TABLE job_orders
                            ADD CONSTRAINT fk_job_orders_assignee
                            FOREIGN KEY (assignee_id) REFERENCES employees (id)
                            ON DELETE SET NULL;
                    END IF;
                END
                $$;

                CREATE INDEX IF NOT EXISTS idx_job_orders_assignee
                    ON job_orders (assignee_id);

                CREATE INDEX IF NOT EXISTS idx_job_orders_due_date
                    ON job_orders (due_date);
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
                DROP INDEX IF EXISTS idx_job_orders_due_date;
                DROP INDEX IF EXISTS idx_job_orders_assignee;
                ALTER TABLE job_orders DROP CONSTRAINT IF EXISTS fk_job_orders_assignee;
                ALTER TABLE job_orders
                    DROP COLUMN IF EXISTS due_date,
                    DROP COLUMN IF EXISTS assignee_id;
                "#,
            )
            .await?;

        Ok(())
    }
}
