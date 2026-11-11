//! Heal databases that were migrated **before** `be6ac96` ("plural table names").
//!
//! That commit added `#[iden = "..."]` container attributes to the *existing*
//! migrations (i.e. it changed the table names they create in place) without
//! adding a new migration. Databases created before it therefore have the
//! singular tables (`warehouse`, `sku`, `inventory_level`, `employee`, …) while
//! `seaql_migrations` already records those versions as applied, so the plural
//! names are never created. The next migration that refers to them blows up:
//!
//! ```text
//! Failed to run migrations: ... relation "inventory_levels" does not exist
//! ```
//!
//! This migration renames whatever legacy singular table is still around. It is
//! idempotent and a no-op on a database created after `be6ac96`, and it runs
//! *before* `m20240102_000001_stock_constraints` so an old database can keep its
//! data instead of having to be dropped and recreated.
//!
//! Note: `goods_receipt`, `gr_line_item`, `transfer_line_item`,
//! `purchase_requisition`, `purchase_order`, … were never renamed and are
//! intentionally absent from this list.

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240102_000000_repair_legacy_table_names"
    }
}

/// (legacy singular name, current plural name)
const RENAMES: &[(&str, &str)] = &[
    ("inventory_item", "inventory_items"),
    ("warehouse", "warehouses"),
    ("job_order", "job_orders"),
    ("sku", "skus"),
    ("data_center", "data_centers"),
    ("inventory_level", "inventory_levels"),
    ("employee", "employees"),
    ("supplier", "suppliers"),
    ("inventory_transaction", "inventory_transactions"),
    ("warehouse_transfer", "warehouse_transfers"),
    ("leave_type", "leave_types"),
    ("leave_balance", "leave_balances"),
    ("leave_request", "leave_requests"),
    ("leave_approval", "leave_approvals"),
    ("notification", "notifications"),
    ("approval_chain", "approval_chains"),
];

fn repair_sql() -> String {
    let mut sql = String::from("DO $$\nBEGIN\n");
    for (old, new) in RENAMES {
        // Rename only when the legacy table exists and the target does not, so
        // re-running (or running on a fresh DB) changes nothing.
        sql.push_str(&format!(
            "  IF to_regclass('public.{old}') IS NOT NULL\n     \
                AND to_regclass('public.{new}') IS NULL THEN\n    \
                ALTER TABLE \"{old}\" RENAME TO \"{new}\";\n  \
             END IF;\n",
        ));
    }
    sql.push_str("END\n$$;\n");
    sql
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(&repair_sql())
            .await?;

        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Deliberately irreversible: undoing it would break the plural schema
        // that every entity depends on.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_sql_is_guarded_and_covers_every_renamed_table() {
        let sql = repair_sql();
        for (old, new) in RENAMES {
            assert!(sql.contains(&format!("public.{old}'")));
            assert!(sql.contains(&format!("public.{new}'")));
        }
        // every rename must be conditional -> idempotent
        assert_eq!(sql.matches("IF to_regclass").count(), RENAMES.len());
        assert!(!sql.contains("DROP"));
    }
}
