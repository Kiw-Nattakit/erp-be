//! User aggregate root — บัญชีล็อกอิน + สิทธิ์ระดับ module
//!
//! `modules` คือรายการ module ที่ผู้ใช้คนนี้เข้าถึงได้ (ค่าว่าง = เข้าได้แค่
//! dashboard/reports) และ `role` เป็นตัวกำหนดกติกาพิเศษ:
//! `admin` ผ่านทุกอย่าง, `readonly` อ่านได้ทุก module แต่เขียนไม่ได้

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainError;

/// module ที่ frontend/backend รู้จัก — ใช้ตรวจค่าที่รับเข้ามา
pub const KNOWN_MODULES: &[&str] = &[
    "inventory",
    "purchase",
    "supplier",
    "warehouse",
    "sku",
    "hrm",
    "job_order",
    "data_center",
];

/// role ที่อนุญาตให้สร้าง/แก้ไขผ่าน API (ค่าเก่าใน DB ที่ไม่รู้จักจะไม่ถูกแก้)
pub const KNOWN_ROLES: &[&str] = &["admin", "manager", "user", "readonly"];

pub const ADMIN_ROLE: &str = "admin";
pub const READONLY_ROLE: &str = "readonly";

const USERNAME_MIN: usize = 3;
const USERNAME_MAX: usize = 50;

/// บัญชีผู้ใช้ในตาราง `users`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    /// PBKDF2 hash — ไม่ถูกส่งออกใน DTO
    pub password_hash: String,
    pub role: String,
    pub modules: Vec<String>,
    pub employee_id: Option<Uuid>,
    pub is_active: bool,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// สร้างผู้ใช้ใหม่ (ยังไม่บันทึก) — password_hash ต้อง hash มาแล้ว
    pub fn new(
        username: &str,
        password_hash: &str,
        role: &str,
        modules: Vec<String>,
        employee_id: Option<Uuid>,
    ) -> Result<Self, DomainError> {
        let now = Utc::now();
        let mut user = Self {
            id: Uuid::new_v4(),
            username: normalise_username(username)?,
            password_hash: String::new(),
            role: validate_role(role)?,
            modules: normalise_modules(modules)?,
            employee_id,
            is_active: true,
            last_login_at: None,
            created_at: now,
            updated_at: now,
        };
        user.set_password_hash(password_hash)?;
        Ok(user)
    }

    /// สร้างจากข้อมูลใน DB (ไม่ตรวจ role/modules ซ้ำ เพื่อไม่ให้ข้อมูลเก่าทำให้อ่านไม่ได้)
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        username: String,
        password_hash: String,
        role: String,
        modules: Vec<String>,
        employee_id: Option<Uuid>,
        is_active: bool,
        last_login_at: Option<DateTime<Utc>>,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            username,
            password_hash,
            role,
            modules,
            employee_id,
            is_active,
            last_login_at,
            created_at,
            updated_at,
        }
    }

    pub fn is_admin(&self) -> bool {
        self.role == ADMIN_ROLE
    }

    pub fn has_module(&self, module: &str) -> bool {
        self.is_admin() || self.modules.iter().any(|item| item == module)
    }

    /// เก็บ hash ใหม่ (ผู้เรียกต้อง hash รหัสผ่านมาแล้ว)
    pub fn set_password_hash(&mut self, password_hash: &str) -> Result<(), DomainError> {
        if password_hash.trim().is_empty() {
            return Err(DomainError::InvalidPassword(
                "Password hash must not be empty".to_string(),
            ));
        }
        self.password_hash = password_hash.to_string();
        self.updated_at = Utc::now();
        Ok(())
    }

    /// แทนที่สิทธิ์ทั้งชุด (role / modules / employee / สถานะใช้งาน)
    pub fn update_access(
        &mut self,
        role: &str,
        modules: Vec<String>,
        employee_id: Option<Uuid>,
        is_active: bool,
    ) -> Result<(), DomainError> {
        self.role = validate_role(role)?;
        self.modules = normalise_modules(modules)?;
        self.employee_id = employee_id;
        self.is_active = is_active;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Utc::now();
    }

    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Utc::now();
    }

    /// ใช้ใน `main.rs` ตอน login (เหมือน `Model::modules_list()` เดิม)
    pub fn modules_list(&self) -> Vec<String> {
        self.modules.clone()
    }
}

fn normalise_username(username: &str) -> Result<String, DomainError> {
    let username = username.trim().to_lowercase();

    if username.len() < USERNAME_MIN || username.len() > USERNAME_MAX {
        return Err(DomainError::InvalidUsername(format!(
            "Username must be between {USERNAME_MIN} and {USERNAME_MAX} characters"
        )));
    }

    if !username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(DomainError::InvalidUsername(
            "Username may only contain letters, digits, dot, underscore and dash".to_string(),
        ));
    }

    Ok(username)
}

fn validate_role(role: &str) -> Result<String, DomainError> {
    let role = role.trim().to_lowercase();
    if KNOWN_ROLES.contains(&role.as_str()) {
        Ok(role)
    } else {
        Err(DomainError::InvalidRole(format!(
            "Unknown role '{role}'. Use {}",
            KNOWN_ROLES.join(" | ")
        )))
    }
}

/// ตัดช่องว่าง/ตัวพิมพ์เล็ก, ตัดค่าซ้ำ และตรวจว่าอยู่ใน [`KNOWN_MODULES`]
fn normalise_modules(modules: Vec<String>) -> Result<Vec<String>, DomainError> {
    let mut normalised: Vec<String> = Vec::with_capacity(modules.len());

    for module in modules {
        let module = module.trim().to_lowercase();
        if module.is_empty() {
            continue;
        }
        if !KNOWN_MODULES.contains(&module.as_str()) {
            return Err(DomainError::InvalidModule(format!(
                "Unknown module '{module}'. Use {}",
                KNOWN_MODULES.join(" | ")
            )));
        }
        if !normalised.contains(&module) {
            normalised.push(module);
        }
    }

    Ok(normalised)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash() -> &'static str {
        "pbkdf2-sha256$210000$aa$bb"
    }

    #[test]
    fn test_create_normalises_input() {
        let user = User::new(
            "  Inv_Mgr ",
            hash(),
            "Manager",
            vec!["Inventory".into(), "inventory".into(), " sku ".into()],
            None,
        )
        .unwrap();

        assert_eq!(user.username, "inv_mgr");
        assert_eq!(user.role, "manager");
        assert_eq!(user.modules, vec!["inventory", "sku"]);
        assert!(user.is_active);
    }

    #[test]
    fn test_rejects_unknown_module() {
        let error = User::new("user1", hash(), "user", vec!["payroll".into()], None);
        assert!(matches!(error, Err(DomainError::InvalidModule(_))));
    }

    #[test]
    fn test_rejects_unknown_role() {
        let error = User::new("user1", hash(), "root", vec![], None);
        assert!(matches!(error, Err(DomainError::InvalidRole(_))));
    }

    #[test]
    fn test_rejects_bad_username() {
        assert!(User::new("ab", hash(), "user", vec![], None).is_err());
        assert!(User::new("has space", hash(), "user", vec![], None).is_err());
    }

    #[test]
    fn test_admin_sees_every_module() {
        let user = User::new("boss", hash(), "admin", vec![], None).unwrap();
        assert!(user.has_module("hrm"));
        assert!(user.is_admin());
    }

    #[test]
    fn test_update_access_and_deactivate() {
        let mut user = User::new("user1", hash(), "user", vec!["inventory".into()], None).unwrap();

        user.update_access("readonly", vec![], None, true).unwrap();
        assert_eq!(user.role, "readonly");
        assert!(user.modules.is_empty());

        user.deactivate();
        assert!(!user.is_active);
        user.activate();
        assert!(user.is_active);
    }
}
