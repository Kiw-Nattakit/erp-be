//! Users Application Service
//!
//! use case ทั้งหมดของหน้าจัดการผู้ใช้/สิทธิ์ — handler ไม่แตะ repository ตรง
//!
//! กติกาที่บังคับที่นี่ (ไม่ใช่แค่ซ่อนปุ่มบน UI):
//! * ห้ามปิดบัญชี/ถอดสิทธิ์ admin ของตัวเอง
//! * ต้องเหลือ admin ที่ active อย่างน้อย 1 คนเสมอ
//! * role/module ต้องอยู่ในรายการที่ระบบรู้จัก

use std::sync::Arc;
use uuid::Uuid;

use common::password::hash_password;
use common::Page;

use crate::domain::{DomainError, User, UserRepository, ADMIN_ROLE};

use super::{
    CreateUserCommand, ListUsersQuery, ResetPasswordCommand, UpdateUserCommand, UserMetaResponse,
    UserResponse,
};

pub struct UsersService {
    repository: Arc<dyn UserRepository>,
}

impl UsersService {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }

    /// รายการ role/module ที่ระบบรองรับ (ให้ frontend สร้างตัวเลือก)
    pub fn meta(&self) -> UserMetaResponse {
        UserMetaResponse::new()
    }

    pub async fn list(&self, query: ListUsersQuery) -> Result<Page<UserResponse>, DomainError> {
        let pagination = query.page_query().pagination();
        let (users, total) = self
            .repository
            .list(
                query.search_term().as_deref(),
                query.active_only(),
                pagination.offset(),
                pagination.limit(),
            )
            .await?;

        Ok(Page::new(
            users.into_iter().map(UserResponse::from).collect(),
            total,
            pagination,
        ))
    }

    pub async fn get(&self, id: Uuid) -> Result<UserResponse, DomainError> {
        Ok(UserResponse::from(self.find(id).await?))
    }

    pub async fn create(&self, command: CreateUserCommand) -> Result<UserResponse, DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        let username = command.username.trim().to_lowercase();
        if self.repository.find_by_username(&username).await?.is_some() {
            return Err(DomainError::DuplicateUsername(username));
        }

        let password_hash =
            hash_password(&command.password).map_err(DomainError::InvalidPassword)?;

        let user = User::new(
            &command.username,
            &password_hash,
            &command.role,
            command.modules,
            command.employee_id,
        )?;

        self.repository.save(&user).await?;
        Ok(UserResponse::from(user))
    }

    /// แทนที่สิทธิ์ทั้งชุด — `actor` คือ username ของผู้เรียก (จาก token)
    pub async fn update(
        &self,
        actor: &str,
        id: Uuid,
        command: UpdateUserCommand,
    ) -> Result<UserResponse, DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        let mut user = self.find(id).await?;

        let next_role = command.role.trim().to_lowercase();
        let loses_admin = user.is_admin() && (next_role != ADMIN_ROLE || !command.is_active);

        if user.username == actor {
            if !command.is_active {
                return Err(DomainError::CannotModifySelf(
                    "cannot deactivate your own account".to_string(),
                ));
            }
            if loses_admin {
                return Err(DomainError::CannotModifySelf(
                    "cannot remove your own administrator role".to_string(),
                ));
            }
        }

        if loses_admin && self.repository.count_active_admins(Some(user.id)).await? == 0 {
            return Err(DomainError::LastAdmin);
        }

        user.update_access(
            &command.role,
            command.modules,
            command.employee_id,
            command.is_active,
        )?;

        self.repository.update(&user).await?;
        Ok(UserResponse::from(user))
    }

    pub async fn reset_password(
        &self,
        id: Uuid,
        command: ResetPasswordCommand,
    ) -> Result<(), DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        let mut user = self.find(id).await?;
        let password_hash =
            hash_password(&command.password).map_err(DomainError::InvalidPassword)?;
        user.set_password_hash(&password_hash)?;

        self.repository.update(&user).await?;
        Ok(())
    }

    /// ปิดใช้งานบัญชี (soft delete) — ข้อมูลยังอยู่เพื่อ audit
    pub async fn deactivate(&self, actor: &str, id: Uuid) -> Result<(), DomainError> {
        let mut user = self.find(id).await?;

        if user.username == actor {
            return Err(DomainError::CannotModifySelf(
                "cannot deactivate your own account".to_string(),
            ));
        }

        if user.is_admin() && self.repository.count_active_admins(Some(user.id)).await? == 0 {
            return Err(DomainError::LastAdmin);
        }

        user.deactivate();
        self.repository.update(&user).await?;
        Ok(())
    }

    async fn find(&self, id: Uuid) -> Result<User, DomainError> {
        self.repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::UserNotFound(id.to_string()))
    }
}
