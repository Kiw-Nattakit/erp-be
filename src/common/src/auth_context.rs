//! Identity of the caller, shared between the HTTP layer and modules.
//!
//! The auth middleware (in the `central-api` binary) decodes the JWT and inserts
//! a [`RequestUser`] into the request extensions, so module handlers can read the
//! identity without depending on the binary crate.

use uuid::Uuid;

/// Authenticated caller of the current request.
#[derive(Debug, Clone)]
pub struct RequestUser {
    pub username: String,
    pub role: String,
    pub modules: Vec<String>,
    /// HRM employee bound to this login (resolved at login time).
    pub employee_id: Option<Uuid>,
}

impl RequestUser {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn is_readonly(&self) -> bool {
        self.role == "readonly"
    }

    pub fn can_access(&self, module: &str) -> bool {
        self.is_admin() || self.modules.iter().any(|item| item == module)
    }
}
