//! Users Data Transfer Objects

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::domain::{User, KNOWN_MODULES, KNOWN_ROLES};

/// ข้อมูลผู้ใช้ที่ส่งออก API — **ไม่รวม** `password_hash`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub username: String,
    pub role: String,
    pub modules: Vec<String>,
    pub employee_id: Option<Uuid>,
    pub is_active: bool,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            role: user.role,
            modules: user.modules,
            employee_id: user.employee_id,
            is_active: user.is_active,
            last_login_at: user.last_login_at,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

/// ตัวเลือก module ให้ UI สร้าง checkbox/select โดยไม่ต้อง hardcode
#[derive(Debug, Clone, Serialize)]
pub struct ModuleOption {
    pub key: &'static str,
    pub label: &'static str,
}

/// `GET /api/users/meta` — รายการ role/module ที่ระบบรองรับ
#[derive(Debug, Clone, Serialize)]
pub struct UserMetaResponse {
    pub roles: Vec<&'static str>,
    pub modules: Vec<ModuleOption>,
}

fn module_label(key: &str) -> &'static str {
    match key {
        "inventory" => "คลังสินค้า",
        "purchase" => "จัดซื้อ (PR/PO/GR)",
        "supplier" => "ผู้ขาย",
        "warehouse" => "คลัง",
        "sku" => "สินค้า (SKU)",
        "hrm" => "HRM / ลาหยุด",
        "job_order" => "ใบสั่งงาน",
        "data_center" => "ศูนย์ข้อมูล",
        _ => "ไม่ทราบ",
    }
}

impl UserMetaResponse {
    pub fn new() -> Self {
        Self {
            roles: KNOWN_ROLES.to_vec(),
            modules: KNOWN_MODULES
                .iter()
                .map(|key| ModuleOption {
                    key,
                    label: module_label(key),
                })
                .collect(),
        }
    }
}

impl Default for UserMetaResponse {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_lists_every_module() {
        let meta = UserMetaResponse::new();
        assert_eq!(meta.modules.len(), KNOWN_MODULES.len());
        assert_eq!(meta.roles, KNOWN_ROLES.to_vec());
        assert!(meta.modules.iter().all(|m| m.label != "ไม่ทราบ"));
    }
}
