//! User Repository Trait
//!
//! สัญญาการเก็บข้อมูลผู้ใช้ — implement จริงอยู่ที่ infrastructure layer

use async_trait::async_trait;
use uuid::Uuid;

use super::error::RepositoryError;
use super::User;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, RepositoryError>;

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, RepositoryError>;

    /// ค้นหาแบบแบ่งหน้า: `search` จับกับ username (ILIKE), `active_only` กรองสถานะ
    async fn list(
        &self,
        search: Option<&str>,
        active_only: bool,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<User>, i64), RepositoryError>;

    async fn save(&self, user: &User) -> Result<(), RepositoryError>;

    async fn update(&self, user: &User) -> Result<(), RepositoryError>;

    /// นับ admin ที่ยัง active — `excluding` ใช้ตอนจะลดสิทธิ์/ปิดบัญชีตัวเอง
    async fn count_active_admins(&self, excluding: Option<Uuid>) -> Result<i64, RepositoryError>;
}
