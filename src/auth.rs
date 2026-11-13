//! Authentication Module - JWT + axum middleware
//!
//! * Tokens are issued by `POST /api/auth/login` (see `main.rs`).
//! * [`require_auth`] validates the `Authorization: Bearer <token>` header and
//!   stores the decoded [`Claims`] in the request extensions as [`AuthUser`].
//! * [`require_module`] must run *after* `require_auth`; it maps the request path
//!   to an application module and rejects the request when the caller has no
//!   access (admins always pass, `readonly` may only perform safe methods).

use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid token")]
    InvalidToken,
    #[error("Token expired")]
    ExpiredToken,
    #[error("Token creation failed")]
    TokenCreationFailed,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub role: String,
    pub modules: Vec<String>,
    pub warehouse_access: Vec<String>,
    /// HRM employee bound to this login (resolved from `employees` at login).
    #[serde(default)]
    pub employee_id: Option<Uuid>,
}

impl Claims {
    pub fn new(
        user_id: &str,
        role: &str,
        modules: Vec<String>,
        warehouse_access: Vec<String>,
        expiration_hours: i64,
    ) -> Self {
        let now = Utc::now();
        Self {
            sub: user_id.to_string(),
            exp: (now + Duration::hours(expiration_hours)).timestamp(),
            iat: now.timestamp(),
            role: role.to_string(),
            modules,
            warehouse_access,
            employee_id: None,
        }
    }

    pub fn with_employee(mut self, employee_id: Option<Uuid>) -> Self {
        self.employee_id = employee_id;
        self
    }

    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn is_readonly(&self) -> bool {
        self.role == "readonly"
    }

    pub fn can_access(&self, module: &str) -> bool {
        self.is_admin() || self.modules.iter().any(|item| item == module)
    }

    /// ยังไม่ถูกใช้ (Claims.warehouse_access ว่างเสมอ) แต่คงไว้สำหรับ multi-warehouse scope
    #[allow(dead_code)]
    pub fn can_access_warehouse(&self, warehouse_id: &str) -> bool {
        self.is_admin()
            || self
                .warehouse_access
                .iter()
                .any(|item| item == warehouse_id)
    }
}

/// Decoded claims attached to the request by [`require_auth`].
#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl AuthUser {
    pub fn claims(&self) -> &Claims {
        &self.0
    }
}

/// Create JWT token with configurable secret (ไม่มี employee binding)
#[allow(dead_code)]
pub fn create_token(
    user_id: &str,
    role: &str,
    modules: Vec<String>,
    warehouse_access: Vec<String>,
    secret: &str,
    expiration_hours: i64,
) -> Result<String, AuthError> {
    create_token_with_employee(
        user_id,
        role,
        modules,
        warehouse_access,
        None,
        secret,
        expiration_hours,
    )
}

/// Create JWT token that also carries the HRM employee id.
pub fn create_token_with_employee(
    user_id: &str,
    role: &str,
    modules: Vec<String>,
    warehouse_access: Vec<String>,
    employee_id: Option<Uuid>,
    secret: &str,
    expiration_hours: i64,
) -> Result<String, AuthError> {
    let claims = Claims::new(user_id, role, modules, warehouse_access, expiration_hours)
        .with_employee(employee_id);
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AuthError::TokenCreationFailed)
}

/// Validate JWT token with configurable secret
pub fn validate_token(token: &str, secret: &str) -> Result<Claims, AuthError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::ExpiredToken,
        _ => AuthError::InvalidToken,
    })
}

// ============================================================================
// Middleware
// ============================================================================

/// Shared state for the auth middleware.
#[derive(Clone)]
pub struct AuthState {
    pub secret: Arc<String>,
}

impl AuthState {
    pub fn new(secret: String) -> Self {
        Self {
            secret: Arc::new(secret),
        }
    }
}

fn error_response(status: StatusCode, code: &str, message: &str) -> Response {
    (status, Json(json!({ "error": message, "code": code }))).into_response()
}

fn bearer_token(request: &Request<Body>) -> Option<String> {
    request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// `/health`, `/api`, `/api/auth/login` and CORS preflights stay public.
pub fn is_public_path(path: &str, method: &Method) -> bool {
    if method == Method::OPTIONS {
        return true;
    }
    matches!(
        path,
        "/health" | "/api" | "/api/" | "/api/auth/login" | "/api/auth/login/"
    )
}

/// Validate the bearer token and attach [`AuthUser`] to the request.
pub async fn require_auth(
    State(state): State<AuthState>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    if is_public_path(request.uri().path(), request.method()) {
        return next.run(request).await;
    }

    let Some(token) = bearer_token(&request) else {
        return error_response(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Missing or malformed Authorization header",
        );
    };

    match validate_token(&token, &state.secret) {
        Ok(claims) => {
            // Module handlers read `common::RequestUser`; the binary keeps the
            // richer `AuthUser` for its own handlers (`/api/auth/me`).
            let request_user = common::RequestUser {
                username: claims.sub.clone(),
                role: claims.role.clone(),
                modules: claims.modules.clone(),
                employee_id: claims.employee_id,
            };
            request.extensions_mut().insert(request_user);
            request.extensions_mut().insert(AuthUser(claims));
            next.run(request).await
        }
        Err(AuthError::ExpiredToken) => error_response(
            StatusCode::UNAUTHORIZED,
            "TOKEN_EXPIRED",
            "Access token has expired",
        ),
        Err(_) => error_response(
            StatusCode::UNAUTHORIZED,
            "INVALID_TOKEN",
            "Access token is invalid",
        ),
    }
}

/// module สมมติสำหรับรายงาน: อนุญาตถ้ามี module ใดก็ได้ หรือเป็น admin/readonly
pub const REPORTS_MODULE: &str = "_reports";

/// บัญชีผู้ใช้/สิทธิ์ (`/api/users`) — admin เท่านั้น
pub const USERS_MODULE: &str = "_users";

/// Map a request path to the module that owns it.
///
/// Returns `None` for endpoints that any authenticated user may call.
pub fn module_for_path(path: &str) -> Option<&'static str> {
    let path = path.trim_end_matches('/');

    if path.starts_with("/api/v1/purchase") {
        return Some("purchase");
    }
    if path.starts_with("/api/v1/suppliers") {
        return Some("supplier");
    }
    if path.starts_with("/api/v1/warehouses") {
        return Some("warehouse");
    }
    if path.starts_with("/api/v1/skus") {
        return Some("sku");
    }
    if path.starts_with("/api/v1/inventory")
        || path.starts_with("/api/v1/transfers")
        // ทะเบียน SN เป็นข้อมูลของคลัง (สต็อก/เบิก/ติดตั้ง/ตัดจำหน่าย) — Job Order
        // เรียกใช้ผ่าน service ภายในเท่านั้น ไม่ได้ถือสิทธิ์แทนคลัง
        || path.starts_with("/api/v1/serials")
    {
        return Some("inventory");
    }
    // legacy CRUD ของ inventory (mounted ที่ /api/modules/inventory) — ต้อง
    // guard ด้วย module เดียวกับ /api/v1/inventory ไม่อย่างนั้นจะกลายเป็น
    // ช่องทางเขียนข้อมูลโดยไม่ต้องมีสิทธิ์
    if path.starts_with("/api/modules/inventory") || path.starts_with("/api/v1/inventory") {
        return Some("inventory");
    }
    if path.starts_with("/api/modules/hrm") {
        return Some("hrm");
    }
    // Service Job Order v2 (Working Tree / Calendar / Process board)
    if path.starts_with("/api/v1/job-orders")
        || path.starts_with("/api/v1/groups")
        || path.starts_with("/api/v1/companies")
        || path.starts_with("/api/v1/vessels")
        || path.starts_with("/api/v1/contacts")
        || path.starts_with("/api/v1/provinces")
        || path.starts_with("/api/v1/ports")
        || path.starts_with("/api/v1/products")
    {
        return Some("job_order");
    }
    if path.starts_with("/api/modules/data-centers") {
        return Some("data_center");
    }
    // รายงานสรุปข้าม module (คลัง/ใบงาน/ศูนย์ข้อมูล/HRM) — ใช้ guard พิเศษใน
    // `require_module` แทนการผูกรวมกับ module เดียว
    if path.starts_with("/api/reports") {
        return Some(REPORTS_MODULE);
    }
    // จัดการผู้ใช้/สิทธิ์ — admin เท่านั้น (ดู guard พิเศษใน `require_module`)
    if path.starts_with("/api/users") {
        return Some(USERS_MODULE);
    }
    None
}

/// Enforce module access. Must be layered **after** [`require_auth`].
pub async fn require_module(request: Request<Body>, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let method = request.method().clone();

    if is_public_path(&path, &method) {
        return next.run(request).await;
    }

    let Some(module) = module_for_path(&path) else {
        return next.run(request).await;
    };

    let Some(AuthUser(claims)) = request.extensions().get::<AuthUser>().cloned() else {
        // require_auth did not run - fail closed instead of quietly allowing.
        return error_response(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Authentication context missing",
        );
    };

    if module == USERS_MODULE {
        // จัดการบัญชี/สิทธิ์เป็นงานของผู้ดูแลระบบเท่านั้น
        if claims.is_admin() {
            return next.run(request).await;
        }
        return error_response(
            StatusCode::FORBIDDEN,
            "MODULE_ACCESS_DENIED",
            "Only administrators may manage users",
        );
    }

    if module == REPORTS_MODULE {
        // รายงานเป็นข้อมูลสรุป: ให้ผ่านถ้ามีสิทธิ์อย่างน้อย 1 module
        if claims.is_admin() || claims.is_readonly() || !claims.modules.is_empty() {
            return next.run(request).await;
        }
        return error_response(
            StatusCode::FORBIDDEN,
            "MODULE_ACCESS_DENIED",
            "This role has no access to reports",
        );
    }

    if claims.can_access(module) {
        return next.run(request).await;
    }

    // `readonly` may read every module but never write.
    if claims.is_readonly() && method == Method::GET {
        return next.run(request).await;
    }

    error_response(
        StatusCode::FORBIDDEN,
        "MODULE_ACCESS_DENIED",
        &format!(
            "Role '{}' has no access to module '{}'",
            claims.role, module
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SECRET: &str = "test_secret_key_for_unit_tests_only";

    #[test]
    fn test_token_roundtrip() {
        let token = create_token(
            "user1",
            "admin",
            vec!["inventory".to_string()],
            vec![],
            TEST_SECRET,
            24,
        )
        .unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.sub, "user1");
        assert!(claims.is_admin());
    }

    #[test]
    fn test_module_access() {
        let claims = Claims::new("user1", "user", vec!["inventory".to_string()], vec![], 24);
        assert!(claims.can_access("inventory"));
        assert!(!claims.can_access("hrm"));
    }

    #[test]
    fn test_warehouse_access() {
        let claims = Claims::new(
            "user1",
            "user",
            vec![],
            vec!["wh-001".to_string(), "wh-002".to_string()],
            24,
        );
        assert!(claims.can_access_warehouse("wh-001"));
        assert!(!claims.can_access_warehouse("wh-003"));
    }

    #[test]
    fn test_employee_claim_survives_roundtrip() {
        let employee_id = Uuid::new_v4();
        let token = create_token_with_employee(
            "user1",
            "manager",
            vec!["hrm".to_string()],
            vec![],
            Some(employee_id),
            TEST_SECRET,
            24,
        )
        .unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.employee_id, Some(employee_id));
    }

    #[test]
    fn test_reports_guard() {
        let manager = Claims::new("u", "manager", vec!["hrm".to_string()], vec![], 24);
        assert_eq!(module_for_path("/api/reports/hrm"), Some(REPORTS_MODULE));
        assert!(!manager.modules.is_empty());

        let empty = Claims::new("u", "user", vec![], vec![], 24);
        assert!(empty.modules.is_empty());
    }

    #[test]
    fn test_legacy_inventory_path_is_guarded() {
        // เดิม path นี้ไม่ถูกแมป → require_module ปล่อยผ่าน (เขียนได้โดยไม่มีสิทธิ์)
        assert_eq!(module_for_path("/api/modules/inventory"), Some("inventory"));
        assert_eq!(
            module_for_path("/api/modules/inventory/items/123"),
            Some("inventory")
        );
    }

    #[test]
    fn test_users_path_is_admin_only_module() {
        assert_eq!(module_for_path("/api/users"), Some(USERS_MODULE));
        assert_eq!(module_for_path("/api/users/meta"), Some(USERS_MODULE));

        let manager = Claims::new("u", "manager", vec!["hrm".to_string()], vec![], 24);
        assert!(!manager.is_admin());
        let admin = Claims::new("a", "admin", vec![], vec![], 24);
        assert!(admin.is_admin());
    }

    #[test]
    fn test_service_job_master_paths_are_guarded() {
        // Group / Company / Vessel ทั้งหมดอยู่ใต้ module job_order
        assert_eq!(module_for_path("/api/v1/groups"), Some("job_order"));
        assert_eq!(
            module_for_path("/api/v1/groups/123/companies"),
            Some("job_order")
        );
        assert_eq!(module_for_path("/api/v1/companies"), Some("job_order"));
        assert_eq!(
            module_for_path("/api/v1/companies/123/vessels"),
            Some("job_order")
        );
        assert_eq!(module_for_path("/api/v1/vessels/123"), Some("job_order"));
        // master data config
        assert_eq!(module_for_path("/api/v1/ports"), Some("job_order"));
        assert_eq!(module_for_path("/api/v1/provinces"), Some("job_order"));
        assert_eq!(module_for_path("/api/v1/products"), Some("job_order"));
        assert_eq!(module_for_path("/api/v1/contacts"), Some("job_order"));
    }

    #[test]
    fn test_serial_registry_belongs_to_inventory() {
        // registry ของ SN เป็นของคลัง — job_order เรียกผ่าน service ภายใน
        assert_eq!(module_for_path("/api/v1/serials"), Some("inventory"));
        assert_eq!(module_for_path("/api/v1/serials/123"), Some("inventory"));
        assert_eq!(
            module_for_path("/api/v1/serials/123/write-off"),
            Some("inventory")
        );
        assert_eq!(
            module_for_path("/api/v1/inventory/write-off"),
            Some("inventory")
        );
        assert_ne!(module_for_path("/api/v1/serials"), Some("job_order"));
    }

    #[test]
    fn test_module_for_path() {
        assert_eq!(module_for_path("/api/v1/purchase/orders"), Some("purchase"));
        assert_eq!(
            module_for_path("/api/modules/hrm/leave-requests"),
            Some("hrm")
        );
        assert_eq!(
            module_for_path("/api/v1/inventory/balance"),
            Some("inventory")
        );
        assert_eq!(module_for_path("/api/auth/me"), None);
    }

    #[test]
    fn test_public_paths() {
        assert!(is_public_path("/health", &Method::GET));
        assert!(is_public_path("/api/auth/login", &Method::POST));
        assert!(!is_public_path("/api/v1/inventory", &Method::GET));
    }
}
