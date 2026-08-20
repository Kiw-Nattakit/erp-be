//! Central API - Modular Rust Backend with DDD
//!
//! Architecture:
//! - Modules: inventory, job_order, data_center, hrm, warehouse, sku, supplier, purchase
//! - Central API: Read-only reports
//! - JWT Authentication
//! - CORS Configuration for frontend access
//! - Swagger UI at /api-docs

mod config;
mod auth;
mod orchestrator;

use axum::{
    Router,
    routing::{get, post},
    http::{StatusCode, header::HeaderValue, Method, HeaderName},
    response::IntoResponse,
    Json,
};
use sea_orm::Database;
use std::net::SocketAddr;
use tower_http::cors::{CorsLayer, AllowOrigin, AllowMethods, AllowHeaders};
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use migration::{Migrator, MigratorTrait};

use inventory::infrastructure::PostgresInventoryRepository;
use inventory::presentation::create_router as inventory_router;

use job_order::infrastructure::PostgresJobOrderRepository;
use job_order::presentation::create_router as job_order_router;

use data_center::infrastructure::PostgresDataCenterRepository;
use data_center::presentation::create_router as data_center_router;

use hrm::infrastructure::{
    PostgresEmployeeRepository,
    PostgresLeaveTypeRepository,
    PostgresLeaveBalanceRepository,
    PostgresLeaveRequestRepository,
    PostgresLeaveApprovalRepository,
    PostgresApprovalChainRepository,
    PostgresNotificationRepository,
};
use hrm::application::ApprovalService;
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

use orchestrator::AppState as ReportState;
use orchestrator::create_router as report_router;
use auth::create_token;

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
    let job_order_repo = PostgresJobOrderRepository::new(db.clone());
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
        approval_chain_repo.clone(),
    ));
    
    // New repositories
    let warehouse_repo = std::sync::Arc::new(PostgresWarehouseRepository::new(db.clone()));
    let sku_repo = std::sync::Arc::new(PostgresSkuRepository::new(db.clone()));
    let supplier_repo = std::sync::Arc::new(PostgresSupplierRepository::new(db.clone()));
    let purchase_repo = std::sync::Arc::new(PostgresPurchaseRepository::new(db.clone()));
    
    // Create services
    let warehouse_service = std::sync::Arc::new(WarehouseService::new(warehouse_repo.clone()));
    let sku_service = std::sync::Arc::new(SkuService::new(sku_repo.clone()));
    let supplier_service = std::sync::Arc::new(SupplierService::new(supplier_repo.clone()));
    let purchase_service = std::sync::Arc::new(PurchaseService::new(purchase_repo.clone()));
    
    // Routes
    let inventory_routes = inventory_router(inventory_repo.clone());
    let job_order_routes = job_order_router(job_order_repo.clone());
    let data_center_routes = data_center_router(data_center_repo.clone());
    let hrm_routes = hrm_router(db.clone(), approval_service);
    
    // New routes
    let warehouse_routes = warehouse_router(warehouse_service);
    let sku_routes = sku_router(sku_service);
    let supplier_routes = supplier_router(supplier_service);
    let purchase_routes = purchase_router(purchase_service);
    
    let report_state = ReportState {
        inventory_repo,
        job_order_repo,
        data_center_repo,
        hrm_repo: hrm_employee_repo,
    };
    let report_routes = report_router(report_state);
    
    // Build CORS layer from config
    let cors_origins: Vec<&str> = config.cors.allowed_origins.iter().map(|s| s.as_str()).collect();
    let cors_methods: Vec<&str> = config.cors.allowed_methods.iter().map(|s| s.as_str()).collect();
    let cors_headers: Vec<&str> = config.cors.allowed_headers.iter().map(|s| s.as_str()).collect();
    
    let allow_origin: AllowOrigin = if cors_origins.iter().any(|o| *o == "*") {
        tower_http::cors::AllowOrigin::any()
    } else {
        let origin_values: Vec<HeaderValue> = cors_origins
            .iter()
            .map(|o| o.parse().unwrap())
            .collect();
        tower_http::cors::AllowOrigin::list(origin_values)
    };
    
    let method_values: Vec<Method> = cors_methods
        .iter()
        .map(|m| m.parse().unwrap())
        .collect();
    let allow_methods: AllowMethods = AllowMethods::list(method_values);
    
    let header_values: Vec<HeaderName> = cors_headers
        .iter()
        .map(|h| h.parse().unwrap())
        .collect();
    let allow_headers: AllowHeaders = AllowHeaders::list(header_values);
    
    let cors_layer = CorsLayer::new()
        .allow_origin(allow_origin)
        .allow_methods(allow_methods)
        .allow_headers(allow_headers)
        .allow_credentials(config.cors.allow_credentials)
        .max_age(std::time::Duration::from_secs(config.cors.max_age_secs));
    
    info!("CORS configured with {} allowed origins", cors_origins.len());
    
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/auth/login", post(login))
        .route("/api", get(api_info))
        .nest("/api/modules/inventory", inventory_routes)
        .nest("/api/modules/job-orders", job_order_routes)
        .nest("/api/modules/data-centers", data_center_routes)
        .nest("/api/modules/hrm", hrm_routes)
        // New API v1 routes
        .nest("/api/v1/warehouses", warehouse_routes)
        .nest("/api/v1/skus", sku_routes)
        .nest("/api/v1/suppliers", supplier_routes)
        .nest("/api/v1/purchase", purchase_routes)
        .nest("/api/reports", report_routes)
        .layer(TraceLayer::new_for_http())
        .layer(cors_layer);
    
    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    info!("Server listening on {}", addr);
    info!("Swagger: http://localhost:{}/swagger-ui/", config.server.port);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({"status": "healthy"})))
}

async fn api_info() -> impl IntoResponse {
    (StatusCode::OK, Json(ApiInfo {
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
    }))
}

async fn login(Json(body): Json<LoginRequest>) -> Result<Json<LoginResponse>, StatusCode> {
    let (role, modules) = match (body.username.as_str(), body.password.as_str()) {
        ("admin", "admin123") => (
            "admin".to_string(),
            vec![
                "inventory".to_string(), 
                "job_order".to_string(), 
                "data_center".to_string(), 
                "hrm".to_string(),
                "warehouse".to_string(),
                "sku".to_string(),
                "supplier".to_string(),
                "purchase".to_string(),
            ],
        ),
        ("inv_mgr", "inv123") => (
            "manager".to_string(),
            vec!["inventory".to_string(), "warehouse".to_string(), "sku".to_string()],
        ),
        ("purchase_mgr", "purchase123") => (
            "manager".to_string(),
            vec!["purchase".to_string(), "supplier".to_string()],
        ),
        ("hrm_mgr", "hrm123") => (
            "manager".to_string(),
            vec!["hrm".to_string(), "job_order".to_string()],
        ),
        ("readonly", "read123") => (
            "readonly".to_string(),
            vec![],
        ),
        _ => return Err(StatusCode::UNAUTHORIZED),
    };
    
    let token = create_token(
        &body.username, 
        &role, 
        modules, 
        vec![], 
        &std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev_secret_key".to_string()),
        24
    )
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(LoginResponse {
        token,
        token_type: "Bearer".to_string(),
        expires_in: 86400,
    }))
}
