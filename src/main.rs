//! Central API - Modular Rust Backend with DDD
//!
//! Architecture:
//! - Modules: inventory, service_job, data_center, hrm, warehouse, sku, supplier, purchase
//! - Central API: Read-only reports
//! - JWT Authentication
//! - CORS Configuration for frontend access
//! - Swagger UI at /api-docs

mod auth;
mod config;
mod orchestrator;

use axum::{
    extract::{Extension, State},
    http::{header::HeaderValue, HeaderName, Method, StatusCode},
    middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use sea_orm::Database;
use std::net::SocketAddr;
use tower_http::cors::{AllowHeaders, AllowMethods, AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use migration::{Migrator, MigratorTrait};

use inventory::infrastructure::PostgresInventoryRepository;
use inventory::presentation::create_router as inventory_router;
use inventory::presentation::create_v1_router as inventory_v1_router;

use service_job::infrastructure::PostgresServiceJobRepository;
use service_job::presentation::create_router as service_job_router;
use service_job::ServiceJobService;

use data_center::infrastructure::PostgresDataCenterRepository;
use data_center::presentation::create_router as data_center_router;

use hrm::application::{ApprovalService, LeaveService};
use hrm::infrastructure::{
    PostgresApprovalChainRepository, PostgresEmployeeRepository, PostgresLeaveApprovalRepository,
    PostgresLeaveBalanceRepository, PostgresLeaveRequestRepository, PostgresLeaveTypeRepository,
    PostgresNotificationRepository,
};
use hrm::presentation::create_router as hrm_router;

// New modules
use warehouse::infrastructure::PostgresWarehouseRepository;
use warehouse::presentation::create_router as warehouse_router;
use warehouse::WarehouseService;

use sku::infrastructure::PostgresSkuRepository;
use sku::presentation::create_router as sku_router;
use sku::SkuService;

use supplier::infrastructure::PostgresSupplierRepository;
use supplier::presentation::create_router as supplier_router;
use supplier::SupplierService;

use purchase::infrastructure::PostgresPurchaseRepository;
use purchase::presentation::create_router as purchase_router;
use purchase::PurchaseService;

use transfer::infrastructure::PostgresTransferRepository;
use transfer::presentation::create_router as transfer_router;
use transfer::TransferService;

use users::infrastructure::PostgresUserRepository;
use users::presentation::create_router as users_router;
use users::UsersService;

use auth::{
    create_token_with_employee, require_auth, require_module, AuthState as AuthMidState, AuthUser,
};
use orchestrator::create_router as report_router;

#[derive(serde::Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(serde::Serialize)]
struct LoginResponse {
    token: String,
    token_type: String,
    expires_in: i64,
    username: String,
    role: String,
    modules: Vec<String>,
    employee_id: Option<uuid::Uuid>,
}

#[derive(serde::Serialize)]
struct MeResponse {
    username: String,
    role: String,
    modules: Vec<String>,
    employee_id: Option<uuid::Uuid>,
}

/// State needed by `POST /api/auth/login`.
#[derive(Clone)]
struct LoginState {
    db: sea_orm::DatabaseConnection,
    employee_repo: std::sync::Arc<hrm::infrastructure::PostgresEmployeeRepository>,
    secret: String,
    expiration_hours: i64,
}

#[derive(serde::Serialize)]
struct ApiInfo {
    status: String,
    service: String,
    modules: Vec<String>,
    version: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if exists
    dotenvy::dotenv().ok();

    let config = Config::default();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| config.logging.level.parse().unwrap()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting Central API...");
    info!("Database: {}", config.database.url);

    // P1.4: refuse to start with a missing/weak JWT secret so deployments can
    // never silently run on the old `dev_secret_key` fallback.
    validate_jwt_secret(&config.jwt.secret)?;
    info!("JWT secret loaded ({} chars)", config.jwt.secret.len());

    let db = Database::connect(&config.database.url)
        .await
        .expect("Failed to connect to database");

    info!("Database connected");

    Migrator::up(&db, None)
        .await
        .expect("Failed to run migrations");
    info!("Migrations completed");

    // Existing repositories
    let inventory_repo = PostgresInventoryRepository::new(db.clone());
    let service_job_repo = PostgresServiceJobRepository::new(db.clone());
    let data_center_repo = PostgresDataCenterRepository::new(db.clone());
    let hrm_employee_repo = PostgresEmployeeRepository::new(db.clone());

    // HR Leave Management repositories
    let leave_type_repo = std::sync::Arc::new(PostgresLeaveTypeRepository::new(db.clone()));
    let leave_balance_repo = std::sync::Arc::new(PostgresLeaveBalanceRepository::new(db.clone()));
    let leave_request_repo = std::sync::Arc::new(PostgresLeaveRequestRepository::new(db.clone()));
    let leave_approval_repo = std::sync::Arc::new(PostgresLeaveApprovalRepository::new(db.clone()));
    let approval_chain_repo = std::sync::Arc::new(PostgresApprovalChainRepository::new(db.clone()));
    let notification_repo = std::sync::Arc::new(PostgresNotificationRepository::new(db.clone()));

    // Create ApprovalService for Leave Management
    let approval_service = std::sync::Arc::new(ApprovalService::new(
        db.clone(),
        leave_type_repo.clone(),
        leave_balance_repo.clone(),
        leave_request_repo.clone(),
        leave_approval_repo.clone(),
        notification_repo.clone(),
        std::sync::Arc::new(hrm_employee_repo.clone()),
    ));

    // Leave management use cases (leave types, balances, requests, notifications)
    let leave_service = std::sync::Arc::new(LeaveService::new(
        db.clone(),
        leave_type_repo.clone(),
        leave_balance_repo.clone(),
        leave_request_repo.clone(),
        leave_approval_repo.clone(),
        approval_chain_repo.clone(),
        notification_repo.clone(),
        std::sync::Arc::new(hrm_employee_repo.clone()),
    ));

    // New repositories
    let warehouse_repo = std::sync::Arc::new(PostgresWarehouseRepository::new(db.clone()));
    let sku_repo = std::sync::Arc::new(PostgresSkuRepository::new(db.clone()));
    let supplier_repo = std::sync::Arc::new(PostgresSupplierRepository::new(db.clone()));
    let purchase_repo = std::sync::Arc::new(PostgresPurchaseRepository::new(db.clone()));
    let transfer_repo = std::sync::Arc::new(PostgresTransferRepository::new(db.clone()));

    // Create services
    let warehouse_service = std::sync::Arc::new(WarehouseService::new(warehouse_repo.clone()));
    let sku_service = std::sync::Arc::new(SkuService::new(sku_repo.clone()));
    let supplier_service = std::sync::Arc::new(SupplierService::new(supplier_repo.clone()));
    let purchase_service = std::sync::Arc::new(PurchaseService::with_stock(
        purchase_repo.clone(),
        db.clone(),
    ));
    let transfer_service = std::sync::Arc::new(TransferService::new(transfer_repo.clone()));

    // Routes
    let inventory_routes = inventory_router(inventory_repo.clone());
    let service_job_service = std::sync::Arc::new(ServiceJobService::new(std::sync::Arc::new(
        service_job_repo.clone(),
    )));
    let service_job_routes = service_job_router(service_job_service.clone());

    // การระงับบริการอยู่ที่ระดับ "เรือ" — scheduler อัปเดต scheduled→active→ended
    // ทุก 60 วินาที (ของเดิมใช้ cron `Schedule::check_suspend`); สถานะที่แสดงจริง
    // ยังคำนวณจากวันที่อีกชั้นเพื่อไม่ให้ค้างค่า
    {
        let scheduler = service_job_service.clone();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(std::time::Duration::from_secs(60));
            loop {
                ticker.tick().await;
                match scheduler.run_suspension_scheduler().await {
                    Ok((started, ended)) if started + ended > 0 => {
                        info!("vessel suspension: started={started} ended={ended}");
                    }
                    Ok(_) => {}
                    Err(error) => {
                        tracing::warn!("vessel suspension scheduler failed: {error}");
                    }
                }
            }
        });
    }
    let data_center_routes = data_center_router(data_center_repo.clone());
    let hrm_routes = hrm_router(
        db.clone(),
        approval_service,
        leave_service,
        std::sync::Arc::new(hrm_employee_repo.clone()),
    );

    // New routes
    let warehouse_routes = warehouse_router(warehouse_service);
    let sku_routes = sku_router(sku_service);
    let supplier_routes = supplier_router(supplier_service);
    let purchase_routes = purchase_router(purchase_service);
    let transfer_routes = transfer_router(transfer_service);
    let inventory_v1_routes = inventory_v1_router(db.clone());

    let report_routes = report_router(db.clone());

    let users_service = std::sync::Arc::new(UsersService::new(std::sync::Arc::new(
        PostgresUserRepository::new(db.clone()),
    )));
    let users_routes = users_router(users_service);

    // Build CORS layer from config
    let cors_origins: Vec<&str> = config
        .cors
        .allowed_origins
        .iter()
        .map(|s| s.as_str())
        .collect();
    let cors_methods: Vec<&str> = config
        .cors
        .allowed_methods
        .iter()
        .map(|s| s.as_str())
        .collect();
    let cors_headers: Vec<&str> = config
        .cors
        .allowed_headers
        .iter()
        .map(|s| s.as_str())
        .collect();

    let allow_origin: AllowOrigin = if cors_origins.contains(&"*") {
        tower_http::cors::AllowOrigin::any()
    } else {
        let origin_values: Vec<HeaderValue> =
            cors_origins.iter().map(|o| o.parse().unwrap()).collect();
        tower_http::cors::AllowOrigin::list(origin_values)
    };

    let method_values: Vec<Method> = cors_methods.iter().map(|m| m.parse().unwrap()).collect();
    let allow_methods: AllowMethods = AllowMethods::list(method_values);

    let header_values: Vec<HeaderName> = cors_headers.iter().map(|h| h.parse().unwrap()).collect();
    let allow_headers: AllowHeaders = AllowHeaders::list(header_values);

    let cors_layer = CorsLayer::new()
        .allow_origin(allow_origin)
        .allow_methods(allow_methods)
        .allow_headers(allow_headers)
        .allow_credentials(config.cors.allow_credentials)
        .max_age(std::time::Duration::from_secs(config.cors.max_age_secs));

    info!(
        "CORS configured with {} allowed origins",
        cors_origins.len()
    );

    // --- Authentication: public vs protected ---------------------------------
    let login_state = LoginState {
        db: db.clone(),
        employee_repo: std::sync::Arc::new(hrm_employee_repo.clone()),
        secret: config.jwt.secret.clone(),
        expiration_hours: config.jwt.expiration_hours,
    };

    let public_routes = Router::new()
        .route("/health", get(health))
        .route("/api", get(api_info))
        .route("/api/auth/login", post(login))
        .with_state(login_state);

    let auth_state = AuthMidState::new(config.jwt.secret.clone());

    // Middleware order: `require_auth` is layered last so it runs first, then
    // `require_module` checks the module the caller is trying to reach.
    let protected_routes = Router::new()
        .route("/api/auth/me", get(me))
        .nest("/api/modules/inventory", inventory_routes)
        .nest("/api/modules/data-centers", data_center_routes)
        .nest("/api/modules/hrm", hrm_routes)
        // New API v1 routes
        .nest("/api/v1/warehouses", warehouse_routes)
        .nest("/api/v1/skus", sku_routes)
        .nest("/api/v1/suppliers", supplier_routes)
        .nest("/api/v1/purchase", purchase_routes)
        .nest("/api/v1/transfers", transfer_routes)
        .nest("/api/v1/inventory", inventory_v1_routes)
        // Service Job Order v2 (Working Tree + Calendar + Process board)
        .nest("/api/v1", service_job_routes)
        .nest("/api/reports", report_routes)
        // จัดการผู้ใช้/สิทธิ์ — admin เท่านั้น (guard ใน auth::require_module)
        .nest("/api/users", users_routes)
        .layer(middleware::from_fn(require_module))
        .layer(middleware::from_fn_with_state(auth_state, require_auth));

    let app = public_routes
        .merge(protected_routes)
        .layer(TraceLayer::new_for_http())
        .layer(cors_layer);

    // เคารพ SERVER_HOST ที่ตั้งใน env (เดิม hard-code 0.0.0.0 ทำให้ตั้งค่าไม่ได้)
    let host: std::net::IpAddr = config
        .server
        .host
        .parse()
        .unwrap_or(std::net::IpAddr::from([0, 0, 0, 0]));
    let addr = SocketAddr::new(host, config.server.port);
    info!("Listening on http://{addr}");
    info!("Server listening on {}", addr);
    info!(
        "Swagger: http://localhost:{}/swagger-ui/",
        config.server.port
    );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// GET /api/auth/me - resolve the caller from the Bearer token.
async fn me(Extension(auth): Extension<AuthUser>) -> Result<Json<MeResponse>, StatusCode> {
    let claims = auth.claims();

    Ok(Json(MeResponse {
        username: claims.sub.clone(),
        role: claims.role.clone(),
        modules: claims.modules.clone(),
        employee_id: claims.employee_id,
    }))
}

/// Fail fast when the JWT secret is missing or too weak.
///
/// Set `JWT_SECRET` to a random value of at least 32 characters, e.g.
/// `JWT_SECRET=$(openssl rand -hex 32)`.
fn validate_jwt_secret(secret: &str) -> anyhow::Result<()> {
    const MIN_LEN: usize = 32;
    let lowered = secret.to_lowercase();
    let is_placeholder = lowered.contains("dev_secret_key")
        || lowered.contains("dev-only")
        || lowered.contains("dev_only")
        || lowered.contains("change-me")
        || lowered.contains("change_me")
        || lowered.contains("changeme")
        || lowered.contains("secret_key_for");

    if secret.trim().is_empty() {
        anyhow::bail!(
            "JWT_SECRET is not set. Generate one with `openssl rand -hex 32` and export it before starting the API."
        );
    }

    if secret.len() < MIN_LEN {
        anyhow::bail!(
            "JWT_SECRET is too short ({} chars, minimum {}). Generate one with `openssl rand -hex 32`.",
            secret.len(),
            MIN_LEN
        );
    }

    if is_placeholder {
        anyhow::bail!(
            "JWT_SECRET still uses the insecure default value. Set a unique secret via the JWT_SECRET environment variable."
        );
    }

    Ok(())
}

async fn health() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(serde_json::json!({"status": "healthy"})),
    )
}

async fn api_info() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(ApiInfo {
            status: "running".to_string(),
            service: "Central API".to_string(),
            modules: vec![
                "inventory".to_string(),
                "job_order".to_string(),
                "data_center".to_string(),
                "hrm".to_string(),
                "warehouse".to_string(),
                "sku".to_string(),
                "supplier".to_string(),
                "purchase".to_string(),
            ],
            version: "1.0.0".to_string(),
        }),
    )
}

async fn login(
    State(state): State<LoginState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    let username = body.username.trim().to_lowercase();

    // Credentials live in the `users` table with PBKDF2 hashes (no more
    // hard-coded accounts in code).
    let user = users::find_active_by_username(&state.db, &username)
        .await
        .map_err(|error| {
            tracing::error!("Login lookup failed: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if !common::password::verify_password(&body.password, &user.password_hash) {
        tracing::warn!("Rejected login for user '{username}' - wrong password");
        return Err(StatusCode::UNAUTHORIZED);
    }

    let modules = user.modules_list();

    // The user row may pin an employee; otherwise try to match one by name so
    // the leave API can use the identity from the token.
    let employee_id = match user.employee_id {
        Some(id) => Some(id),
        None => resolve_employee_for_login(&state.employee_repo, &user.username).await,
    };

    let token = create_token_with_employee(
        &user.username,
        &user.role,
        modules.clone(),
        vec![],
        employee_id,
        &state.secret,
        state.expiration_hours,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Err(error) = users::touch_last_login(&state.db, &user).await {
        tracing::warn!(
            "Could not update last_login_at for '{}': {error}",
            user.username
        );
    }

    Ok(Json(LoginResponse {
        token,
        token_type: "Bearer".to_string(),
        expires_in: state.expiration_hours * 3600,
        username: user.username,
        role: user.role,
        modules,
        employee_id,
    }))
}

/// Match a login name to an employee: `employee_number`, then exact e-mail, then
/// the e-mail local part (e.g. `somchai.j` -> `somchai.j@example.co.th`).
async fn resolve_employee_for_login(
    employees: &hrm::infrastructure::PostgresEmployeeRepository,
    username: &str,
) -> Option<uuid::Uuid> {
    use hrm::domain::repository::EmployeeRepository;

    if let Ok(Some(employee)) = employees.find_by_employee_number(username).await {
        return Some(employee.id);
    }

    let all = employees.find_all().await.ok()?;
    all.iter()
        .find(|employee| {
            employee.email.eq_ignore_ascii_case(username)
                || employee
                    .email
                    .split('@')
                    .next()
                    .map(|local| local.eq_ignore_ascii_case(username))
                    .unwrap_or(false)
        })
        .map(|employee| employee.id)
}
