//! Bootstrap the first administrator so a freshly migrated database is usable.
//!
//! `m20240103_000001_create_users_table` only creates the table - it inserts no
//! rows - and `scripts/seed_demo.sql` is demo data, so on a new database nobody
//! could log in (`POST /api/auth/login` -> 401) until someone hand-inserted a
//! user with a PBKDF2 hash from `cargo run --bin hash-password`.
//!
//! This migration inserts one `admin` account, but only when the `users` table is
//! still **empty**, so it never touches a database that already has accounts.
//! The credentials can be overridden for a real deployment:
//!
//! ```text
//! BOOTSTRAP_ADMIN_USERNAME=admin          # default: admin
//! BOOTSTRAP_ADMIN_PASSWORD=admin123       # default: admin123 (change it!)
//! ```
//!
//! The password is hashed at migration time with `common::password`
//! (PBKDF2-HMAC-SHA256, 210k iterations, random salt) - nothing is hard-coded.

use sea_orm::{DatabaseBackend, Statement};
use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240104_000002_seed_bootstrap_admin"
    }
}

/// Fixed id so `down()` can remove exactly the row this migration created.
const ADMIN_ID: &str = "00000000-0000-4000-8000-000000000001";
const DEFAULT_USERNAME: &str = "admin";
const DEFAULT_PASSWORD: &str = "admin123";
/// Same module set the demo seed gives `admin`.
const ADMIN_MODULES: &str =
    r#"["inventory","job_order","data_center","hrm","warehouse","sku","supplier","purchase"]"#;

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let username = env_or("BOOTSTRAP_ADMIN_USERNAME", DEFAULT_USERNAME);
        let password = env_or("BOOTSTRAP_ADMIN_PASSWORD", DEFAULT_PASSWORD);

        let password_hash = common::password::hash_password(&password).map_err(|err| {
            DbErr::Custom(format!(
                "BOOTSTRAP_ADMIN_PASSWORD is not usable: {err} \
                 (at least {} characters required)",
                common::password::MIN_PASSWORD_LEN
            ))
        })?;

        manager
            .get_connection()
            .execute(Statement::from_sql_and_values(
                DatabaseBackend::Postgres,
                r#"
                INSERT INTO users (id, username, password_hash, role, modules, is_active)
                SELECT CAST($1 AS uuid), $2, $3, 'admin', CAST($4 AS jsonb), TRUE
                WHERE NOT EXISTS (SELECT 1 FROM users)
                ON CONFLICT (username) DO NOTHING
                "#,
                vec![
                    ADMIN_ID.into(),
                    username.into(),
                    password_hash.into(),
                    ADMIN_MODULES.into(),
                ],
            ))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Only the row this migration owns; real accounts are left alone.
        manager
            .get_connection()
            .execute(Statement::from_sql_and_values(
                DatabaseBackend::Postgres,
                "DELETE FROM users WHERE id = CAST($1 AS uuid)",
                vec![ADMIN_ID.into()],
            ))
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        // The default hash must satisfy the hasher, otherwise a fresh database
        // would fail to migrate.
        assert!(common::password::hash_password(DEFAULT_PASSWORD).is_ok());
        assert!(DEFAULT_PASSWORD.len() >= common::password::MIN_PASSWORD_LEN);
        assert!(!DEFAULT_USERNAME.is_empty());
    }

    #[test]
    fn env_override_is_trimmed_and_never_empty() {
        std::env::set_var("BOOTSTRAP_ADMIN_USERNAME", "  root  ");
        assert_eq!(env_or("BOOTSTRAP_ADMIN_USERNAME", DEFAULT_USERNAME), "root");

        std::env::set_var("BOOTSTRAP_ADMIN_USERNAME", "   ");
        assert_eq!(
            env_or("BOOTSTRAP_ADMIN_USERNAME", DEFAULT_USERNAME),
            DEFAULT_USERNAME
        );
        std::env::remove_var("BOOTSTRAP_ADMIN_USERNAME");
    }
}
