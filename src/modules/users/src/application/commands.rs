//! Users Commands (input DTOs ของ write operations)

use serde::Deserialize;
use uuid::Uuid;

/// สร้างผู้ใช้ใหม่ — `password` เป็น plain text แล้ว service จะ hash ให้
#[derive(Debug, Clone, Deserialize)]
pub struct CreateUserCommand {
    pub username: String,
    pub password: String,
    pub role: String,
    #[serde(default)]
    pub modules: Vec<String>,
    #[serde(default)]
    pub employee_id: Option<Uuid>,
}

/// แทนที่สิทธิ์ทั้งชุดของผู้ใช้ (แบบ full replace เพื่อให้ UI ส่งค่าที่เห็นทั้งหมด)
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateUserCommand {
    pub role: String,
    #[serde(default)]
    pub modules: Vec<String>,
    #[serde(default)]
    pub employee_id: Option<Uuid>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

/// ตั้งรหัสผ่านใหม่
#[derive(Debug, Clone, Deserialize)]
pub struct ResetPasswordCommand {
    pub password: String,
}

fn default_true() -> bool {
    true
}

impl CreateUserCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.username.trim().is_empty() {
            return Err("Username is required".to_string());
        }
        if self.password.is_empty() {
            return Err("Password is required".to_string());
        }
        Ok(())
    }
}

impl UpdateUserCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.role.trim().is_empty() {
            return Err("Role is required".to_string());
        }
        Ok(())
    }
}

impl ResetPasswordCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.password.is_empty() {
            return Err("Password is required".to_string());
        }
        Ok(())
    }
}
