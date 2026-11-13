//! Service Job REST API
//!
//! `/api/v1/groups` · `/api/v1/vessels` · `/api/v1/projects` · `/api/v1/job-orders`
//! (Working Tree, Calendar, Process board ใช้ endpoint ชุดเดียวกัน)

use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;

use axum::{
    extract::{Extension, Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
    Json, Router,
};
use common::auth_context::RequestUser;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::dto::*;
use crate::application::ServiceJobService;
use crate::domain::{DomainError, JobAction};

/// 15 MB ต่อไฟล์
const MAX_UPLOAD_BYTES: usize = 15 * 1024 * 1024;
const ALLOWED_EXT: &[&str] = &["jpg", "jpeg", "png", "webp", "pdf"];

#[derive(Clone)]
pub struct AppState {
    pub service: Arc<ServiceJobService>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
}

pub struct AppError(DomainError);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self.0 {
            DomainError::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            DomainError::Duplicate(_) => (StatusCode::CONFLICT, "DUPLICATE"),
            DomainError::InvalidTransition { .. } => (StatusCode::CONFLICT, "INVALID_TRANSITION"),
            DomainError::SurveyRequired { .. } => (StatusCode::CONFLICT, "SURVEY_REQUIRED"),
            DomainError::VesselSuspended { .. } => (StatusCode::CONFLICT, "VESSEL_SUSPENDED"),
            DomainError::AttachmentRequired => {
                (StatusCode::UNPROCESSABLE_ENTITY, "ATTACHMENT_REQUIRED")
            }
            DomainError::ReportIncomplete { .. } => {
                (StatusCode::UNPROCESSABLE_ENTITY, "REPORT_INCOMPLETE")
            }
            DomainError::ReportAlreadySubmitted => {
                (StatusCode::CONFLICT, "REPORT_ALREADY_SUBMITTED")
            }
            DomainError::Validation(_) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR"),
        };

        let body = Json(ErrorResponse {
            error: self.0.to_string(),
            code: code.to_string(),
        });
        (status, body).into_response()
    }
}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        AppError(err)
    }
}

// ==================================================================== router

pub fn create_router(service: Arc<ServiceJobService>) -> Router {
    let state = AppState { service };

    Router::new()
        // Working tree + process board + calendar
        .route("/job-orders", get(list_jobs))
        .route("/job-orders/stats", get(stats))
        .route("/job-orders/calendar", get(calendar))
        .route("/job-orders/tree", get(tree))
        .route("/job-orders/notifications", get(list_notifications))
        .route(
            "/job-orders/notifications/:notification_id/read",
            post(mark_notification_read),
        )
        .route("/job-orders/:id", get(get_job).put(update_job))
        // Calendar drag & drop (§10.2)
        .route("/job-orders/:id/schedule", put(schedule_job))
        // F2 — report engine (checklist ต่อระบบ)
        .route("/report-templates", get(list_report_templates))
        .route("/job-orders/:id/report", get(get_report).put(save_report))
        .route("/job-orders/:id/report/submit", post(submit_report))
        // รายละเอียดใบงาน: อุปกรณ์+serial และเอกสารอ้างอิง
        .route("/job-orders/:id/equipment", post(add_equipment))
        .route(
            "/job-orders/:id/equipment/:equipment_id",
            delete(remove_equipment),
        )
        .route("/job-orders/:id/documents", post(add_document))
        .route(
            "/job-orders/:id/documents/:document_id",
            delete(remove_document),
        )
        // F3 — วัสดุ/อะไหล่ผูกใบงาน (ตัดสต็อกจริงผ่าน inventory)
        .route(
            "/job-orders/:id/materials",
            get(list_materials).post(issue_materials),
        )
        .route("/job-orders/:id/materials/returns", post(return_materials))
        // lifecycle
        .route("/job-orders/:id/convert", post(convert_plan))
        .route("/job-orders/:id/submit", post(submit))
        .route("/job-orders/:id/verify", post(verify))
        .route("/job-orders/:id/approve", post(approve))
        .route("/job-orders/:id/complete", post(complete))
        .route("/job-orders/:id/cancel", post(cancel))
        .route("/job-orders/:id/return", post(return_job))
        .route("/job-orders/:id/waivers", post(add_waiver))
        // attachments
        .route(
            "/job-orders/:id/attachments",
            get(list_attachments).post(upload_attachment),
        )
        .route(
            "/job-orders/:id/attachments/:attachment_id",
            get(download_attachment).delete(delete_attachment),
        )
        // master data
        .route("/groups", get(list_groups).post(create_group))
        .route("/groups/:id", get(get_group).put(update_group))
        .route(
            "/groups/:id/companies",
            get(list_companies).post(create_company),
        )
        .route("/companies/:id", get(get_company).put(update_company))
        .route(
            "/companies/:id/vessels",
            get(list_company_vessels).post(create_company_vessel),
        )
        .route("/groups/:id/vessels", get(list_vessels).post(create_vessel))
        .route("/vessels/:id", get(get_vessel).put(update_vessel))
        .route(
            "/vessels/:id/projects",
            get(list_projects).post(create_project),
        )
        .route(
            "/vessels/:id/job-orders",
            get(list_vessel_jobs).post(create_job),
        )
        .route("/vessels/:id/plans", post(create_plan))
        // ผู้ติดต่อบนเรือ (ของเดิม con_name/tel/email)
        .route(
            "/vessels/:id/contacts",
            get(list_contacts).post(create_contact),
        )
        .route(
            "/vessels/:id/contacts/:contact_id",
            put(update_contact).delete(delete_contact),
        )
        // ===== master data (Config: ข้อมูลที่ใช้ซ้ำหลายรอบ) =====
        .route("/provinces", get(list_provinces).post(create_province))
        .route(
            "/provinces/:id",
            put(update_province).delete(delete_province),
        )
        .route("/ports", get(list_ports).post(create_port))
        .route("/ports/:id", put(update_port).delete(delete_port))
        .route("/products", get(list_products).post(create_product))
        .route(
            "/products/:code",
            put(update_product).delete(delete_product),
        )
        .route("/serials", get(list_serials).post(create_serial))
        .route("/serials/:id", put(update_serial).delete(delete_serial))
        .route("/serials/:id/assign", post(assign_serial))
        .route("/serials/:id/return", post(return_serial))
        .route("/serials/:id/write-off", post(write_off_serial))
        // ยอดคงเหลือบนเรือ (Location = VESSEL) สำหรับหน้าวัสดุของใบงาน
        .route("/vessels/:id/on-vessel", get(vessel_on_vessel_stock))
        .route("/contacts", get(list_contact_summaries))
        // ทะเบียนอุปกรณ์บนเรือ (แทน old_equipment)
        .route(
            "/vessels/:id/equipment",
            get(list_vessel_equipment).post(add_vessel_equipment),
        )
        .route(
            "/vessels/:id/equipment/:equipment_id",
            delete(delete_vessel_equipment),
        )
        .route(
            "/vessels/:id/suspensions",
            get(list_suspensions).post(create_suspension),
        )
        .route(
            "/vessels/:id/suspensions/:suspension_id",
            delete(cancel_suspension),
        )
        .route(
            "/vessels/:id/suspensions/:suspension_id/end",
            post(end_suspension),
        )
        .with_state(state)
}

// ==================================================================== groups

async fn list_groups(
    State(state): State<AppState>,
    Query(query): Query<TreeQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_groups(query.q.as_deref()).await?))
}

async fn create_group(
    State(state): State<AppState>,
    Json(cmd): Json<CreateGroupCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_group(cmd).await?),
    ))
}

// ================================================================ companies

async fn get_group(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.get_group(id).await?))
}

async fn update_group(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateGroupCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.update_group(id, cmd).await?))
}

async fn list_companies(
    State(state): State<AppState>,
    Path(group_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_companies(group_id).await?))
}

async fn create_company(
    State(state): State<AppState>,
    Path(group_id): Path<Uuid>,
    Json(cmd): Json<CreateCompanyCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_company(group_id, cmd).await?),
    ))
}

async fn get_company(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.get_company(id).await?))
}

async fn update_company(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateCompanyCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.update_company(id, cmd).await?))
}

// =================================================================== vessels

async fn list_company_vessels(
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_company_vessels(company_id).await?))
}

async fn create_company_vessel(
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(cmd): Json<CreateVesselCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_vessel_in_company(company_id, cmd)
                .await?,
        ),
    ))
}

async fn list_vessels(
    State(state): State<AppState>,
    Path(group_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_vessels(group_id).await?))
}

async fn create_vessel(
    State(state): State<AppState>,
    Path(group_id): Path<Uuid>,
    Json(cmd): Json<CreateVesselCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_vessel(group_id, cmd).await?),
    ))
}

async fn get_vessel(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.get_vessel(id).await?))
}

async fn update_vessel(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateVesselCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.update_vessel(id, cmd).await?))
}

// ================================================================== projects

async fn list_projects(
    State(state): State<AppState>,
    Path(vessel_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_projects(vessel_id).await?))
}

async fn create_project(
    State(state): State<AppState>,
    Path(vessel_id): Path<Uuid>,
    Json(cmd): Json<CreateProjectCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_project(vessel_id, cmd).await?),
    ))
}

// ====================================================================== jobs

async fn list_jobs(
    State(state): State<AppState>,
    Query(query): Query<JobListQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_jobs(query).await?))
}

async fn list_vessel_jobs(
    State(state): State<AppState>,
    Path(vessel_id): Path<Uuid>,
    Query(mut query): Query<JobListQuery>,
) -> Result<impl IntoResponse, AppError> {
    query.vessel_id = Some(vessel_id);
    Ok(Json(state.service.list_jobs(query).await?))
}

async fn stats(
    State(state): State<AppState>,
    Query(query): Query<JobListQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state.service.stats(query.group_id, query.vessel_id).await?,
    ))
}

async fn calendar(
    State(state): State<AppState>,
    Query(query): Query<CalendarQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.calendar(query).await?))
}

async fn tree(
    State(state): State<AppState>,
    Query(query): Query<TreeQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.tree(query.q.as_deref()).await?))
}

async fn get_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.detail(id).await?))
}

async fn create_job(
    State(state): State<AppState>,
    Path(vessel_id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    Json(cmd): Json<CreateJobCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_job(vessel_id, cmd, &actor.username)
                .await?,
        ),
    ))
}

async fn create_plan(
    State(state): State<AppState>,
    Path(vessel_id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    Json(cmd): Json<CreatePlanCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_plan(vessel_id, cmd, &actor.username)
                .await?,
        ),
    ))
}

async fn update_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    Json(cmd): Json<UpdateJobCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state.service.update_job(id, cmd, &actor.username).await?,
    ))
}

async fn convert_plan(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.convert_plan(id, &actor.username).await?))
}

async fn submit(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .transition(id, JobAction::Submit, &actor.username, None)
            .await?,
    ))
}

async fn verify(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .transition(id, JobAction::Verify, &actor.username, None)
            .await?,
    ))
}

async fn approve(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .transition(id, JobAction::Approve, &actor.username, None)
            .await?,
    ))
}

async fn complete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .transition(id, JobAction::Complete, &actor.username, None)
            .await?,
    ))
}

async fn cancel(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    body: Option<Json<ReturnJobCommand>>,
) -> Result<impl IntoResponse, AppError> {
    let reason = body.map(|Json(b)| b.reason);
    Ok(Json(
        state
            .service
            .transition(id, JobAction::Cancel, &actor.username, reason)
            .await?,
    ))
}

async fn return_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    Json(cmd): Json<ReturnJobCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .transition(id, JobAction::Return, &actor.username, Some(cmd.reason))
            .await?,
    ))
}

async fn add_waiver(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    Json(cmd): Json<WaiverCommand>,
) -> Result<impl IntoResponse, AppError> {
    if !actor.is_admin() {
        return Err(AppError(DomainError::Validation(
            "เฉพาะ admin เท่านั้นที่ผ่อนผันกติกาได้".to_string(),
        )));
    }
    Ok((
        StatusCode::CREATED,
        Json(state.service.add_waiver(id, cmd, &actor.username).await?),
    ))
}

// ============================================================= notifications

#[derive(Debug, Deserialize, Default)]
struct NotificationQuery {
    unread_only: Option<bool>,
    limit: Option<i64>,
}

async fn list_notifications(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Query(query): Query<NotificationQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .job_notifications(
                &actor.username,
                query.unread_only.unwrap_or(false),
                query.limit,
            )
            .await?,
    ))
}

async fn mark_notification_read(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(notification_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state
        .service
        .mark_notification_read(notification_id, &actor.username)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ======================================================= vessel equipment

async fn list_vessel_equipment(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.vessel_equipment(id).await?))
}

async fn add_vessel_equipment(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<VesselEquipmentInput>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .add_vessel_equipment(id, cmd, &actor.username)
                .await?,
        ),
    ))
}

async fn delete_vessel_equipment(
    State(state): State<AppState>,
    Path((id, equipment_id)): Path<(Uuid, Uuid)>,
) -> Result<impl IntoResponse, AppError> {
    state
        .service
        .delete_vessel_equipment(id, equipment_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ================================================================ contacts

async fn list_contacts(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_contacts(id).await?))
}

async fn create_contact(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<CreateContactCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.add_contact(id, cmd).await?),
    ))
}

async fn delete_contact(
    State(state): State<AppState>,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
) -> Result<impl IntoResponse, AppError> {
    state.service.remove_contact(id, contact_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// =============================================================== equipment

async fn add_equipment(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<EquipmentInput>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .add_equipment(id, cmd, &actor.username)
                .await?,
        ),
    ))
}

async fn remove_equipment(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path((id, equipment_id)): Path<(Uuid, Uuid)>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .remove_equipment(id, equipment_id, &actor.username)
            .await?,
    ))
}

// =============================================================== documents

async fn add_document(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<DocumentInput>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.add_document(id, cmd, &actor.username).await?),
    ))
}

async fn remove_document(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path((id, document_id)): Path<(Uuid, Uuid)>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .remove_document(id, document_id, &actor.username)
            .await?,
    ))
}

// ================================================================== reports

async fn list_report_templates(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.report_templates().await?))
}

async fn get_report(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // `null` = ยังไม่เริ่มกรอก (ให้ UI ตัดสินใจเปิดฟอร์มใหม่)
    Ok(Json(state.service.get_report(id).await?))
}

async fn save_report(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<SaveReportCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state.service.save_report(id, cmd, &actor.username).await?,
    ))
}

async fn submit_report(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(id): Path<Uuid>,
    body: Option<Json<SubmitReportCommand>>,
) -> Result<impl IntoResponse, AppError> {
    let cmd = body.map(|Json(b)| b).unwrap_or_default();
    Ok(Json(
        state
            .service
            .submit_report(id, cmd, &actor.username)
            .await?,
    ))
}

// ================================================================ materials

async fn list_materials(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.materials(id).await?))
}

async fn issue_materials(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(cmd): Json<MaterialIssueCommand>,
) -> Result<impl IntoResponse, AppError> {
    let issued = state
        .service
        .issue_materials(id, cmd, idempotency_key(&headers), &actor.username)
        .await?;
    Ok((StatusCode::CREATED, Json(issued)))
}

async fn return_materials(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(cmd): Json<MaterialIssueCommand>,
) -> Result<impl IntoResponse, AppError> {
    let returned = state
        .service
        .return_materials(id, cmd, idempotency_key(&headers), &actor.username)
        .await?;
    Ok((StatusCode::CREATED, Json(returned)))
}

/// `Idempotency-Key` ของการเบิก/คืน (กันกดซ้ำแล้วตัดสต็อกสองรอบ)
fn idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

// ================================================================= calendar

async fn schedule_job(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<ScheduleJobCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state.service.schedule_job(id, cmd, &actor.username).await?,
    ))
}

// =============================================================== attachments

fn storage_root() -> PathBuf {
    PathBuf::from(std::env::var("STORAGE_DIR").unwrap_or_else(|_| "storage".to_string()))
}

async fn list_attachments(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_attachments(id).await?))
}

async fn upload_attachment(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut kind = "photo".to_string();
    let mut payload: Option<(String, String, Vec<u8>)> = None; // (name, mime, bytes)

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError(DomainError::Validation(format!("อ่าน multipart ไม่ได้: {e}"))))?
    {
        match field.name() {
            Some("kind") => {
                kind = field.text().await.unwrap_or_else(|_| "photo".to_string());
            }
            Some("file") => {
                let file_name = field
                    .file_name()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "upload".to_string());
                let mime = field.content_type().map(|v| v.to_string());
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError(DomainError::Validation(format!("อ่านไฟล์ไม่ได้: {e}"))))?;
                payload = Some((file_name, mime.unwrap_or_default(), bytes.to_vec()));
            }
            _ => {}
        }
    }

    let (file_name, mime, bytes) = payload
        .ok_or_else(|| AppError(DomainError::Validation("ต้องแนบไฟล์ในฟิลด์ `file`".to_string())))?;

    if bytes.is_empty() {
        return Err(AppError(DomainError::Validation("ไฟล์ว่าง".to_string())));
    }
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(AppError(DomainError::Validation(
            "ไฟล์ใหญ่เกิน 15 MB".to_string(),
        )));
    }

    let ext = FsPath::new(&file_name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    if !ALLOWED_EXT.contains(&ext.as_str()) {
        return Err(AppError(DomainError::Validation(format!(
            "นามสกุลไฟล์ไม่รองรับ: {ext} (รับ jpg/jpeg/png/webp/pdf)"
        ))));
    }

    let dir = storage_root().join("service_jobs").join(id.to_string());
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError(DomainError::Validation(format!("สร้างโฟลเดอร์ไม่ได้: {e}"))))?;
    let stored_name = format!("{}.{ext}", Uuid::new_v4());
    let absolute = dir.join(&stored_name);
    tokio::fs::write(&absolute, &bytes)
        .await
        .map_err(|e| AppError(DomainError::Validation(format!("เขียนไฟล์ไม่ได้: {e}"))))?;

    let relative = format!("service_jobs/{id}/{stored_name}");
    let view = state
        .service
        .add_attachment(
            id,
            &kind,
            &file_name,
            &relative,
            Some(mime.as_str()).filter(|m| !m.is_empty()),
            bytes.len() as i64,
            &actor.username,
        )
        .await?;

    Ok((StatusCode::CREATED, Json(view)))
}

async fn download_attachment(
    State(state): State<AppState>,
    Path((id, attachment_id)): Path<(Uuid, Uuid)>,
) -> Result<impl IntoResponse, AppError> {
    let (relative, mime, file_name) = state.service.find_attachment(id, attachment_id).await?;
    let absolute = storage_root().join(&relative);
    let bytes = tokio::fs::read(&absolute)
        .await
        .map_err(|_| AppError(DomainError::NotFound(format!("ไฟล์ {relative}"))))?;

    let content_type = mime.unwrap_or_else(|| "application/octet-stream".to_string());
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"{file_name}\""),
            ),
        ],
        bytes,
    ))
}

async fn delete_attachment(
    State(state): State<AppState>,
    Path((id, attachment_id)): Path<(Uuid, Uuid)>,
) -> Result<impl IntoResponse, AppError> {
    state.service.delete_attachment(id, attachment_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// =============================================================== suspensions

async fn list_suspensions(
    State(state): State<AppState>,
    Path(vessel_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_suspensions(vessel_id).await?))
}

async fn create_suspension(
    State(state): State<AppState>,
    Path(vessel_id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    Json(cmd): Json<CreateSuspensionCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_suspension(vessel_id, cmd, &actor.username)
                .await?,
        ),
    ))
}

async fn end_suspension(
    State(state): State<AppState>,
    Path((vessel_id, suspension_id)): Path<(Uuid, Uuid)>,
    Extension(actor): Extension<RequestUser>,
    body: Option<Json<EndSuspensionCommand>>,
) -> Result<impl IntoResponse, AppError> {
    let cmd = body
        .map(|Json(b)| b)
        .unwrap_or(EndSuspensionCommand { end_date: None });
    Ok(Json(
        state
            .service
            .end_suspension(vessel_id, suspension_id, cmd, &actor.username)
            .await?,
    ))
}

async fn cancel_suspension(
    State(state): State<AppState>,
    Path((vessel_id, suspension_id)): Path<(Uuid, Uuid)>,
    Extension(actor): Extension<RequestUser>,
) -> Result<impl IntoResponse, AppError> {
    state
        .service
        .cancel_suspension(vessel_id, suspension_id, &actor.username)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================ master data

async fn list_provinces(
    State(state): State<AppState>,
    Query(query): Query<MasterQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_provinces(query).await?))
}

async fn create_province(
    State(state): State<AppState>,
    Json(cmd): Json<CreateProvinceCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_province(cmd).await?),
    ))
}

async fn update_province(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateProvinceCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.update_province(id, cmd).await?))
}

async fn delete_province(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state.service.delete_province(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_ports(
    State(state): State<AppState>,
    Query(query): Query<MasterQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_ports(query).await?))
}

async fn create_port(
    State(state): State<AppState>,
    Json(cmd): Json<CreatePortCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_port(cmd).await?),
    ))
}

async fn update_port(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdatePortCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.update_port(id, cmd).await?))
}

async fn delete_port(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state.service.delete_port(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_products(
    State(state): State<AppState>,
    Query(query): Query<MasterQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_products(query).await?))
}

async fn create_product(
    State(state): State<AppState>,
    Json(cmd): Json<CreateProductCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_product(cmd).await?),
    ))
}

async fn update_product(
    State(state): State<AppState>,
    Path(code): Path<String>,
    Json(cmd): Json<UpdateProductCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.update_product(&code, cmd).await?))
}

async fn delete_product(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    state.service.delete_product(&code).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_serials(
    State(state): State<AppState>,
    Query(query): Query<SerialQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_serials(query).await?))
}

async fn create_serial(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSerialCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_serial(cmd).await?),
    ))
}

async fn update_serial(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateSerialCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.update_serial(id, cmd).await?))
}

async fn delete_serial(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state.service.delete_serial(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn assign_serial(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<AssignSerialCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.assign_serial(id, cmd).await?))
}

async fn return_serial(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<ReturnSerialCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.return_serial(id, cmd).await?))
}

async fn write_off_serial(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(actor): Extension<RequestUser>,
    Json(cmd): Json<WriteOffSerialCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(
        state
            .service
            .write_off_serial(id, cmd, &actor.username)
            .await?,
    ))
}

async fn vessel_on_vessel_stock(
    State(state): State<AppState>,
    Path(vessel_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.on_vessel_stock(vessel_id).await?))
}

async fn list_contact_summaries(
    State(state): State<AppState>,
    Query(query): Query<ContactQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list_contact_summaries(query).await?))
}

async fn update_contact(
    State(state): State<AppState>,
    Path((_vessel_id, contact_id)): Path<(Uuid, Uuid)>,
    Json(cmd): Json<UpdateContactCommand>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.update_contact(contact_id, cmd).await?))
}

#[cfg(test)]
mod route_tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    fn test_router() -> Router {
        let repo = crate::infrastructure::PostgresServiceJobRepository::new(
            sea_orm::DatabaseConnection::Disconnected,
        );
        create_router(Arc::new(ServiceJobService::new(Arc::new(repo))))
    }

    /// ยืนยันว่า master data (Config) ถูก mount จริง — 404 ที่เจอต้องมาจาก
    /// backend ที่ยังไม่ rebuild ไม่ใช่ path ผิด
    #[tokio::test]
    async fn master_data_routes_are_mounted() {
        let paths = ["/provinces", "/ports", "/products", "/serials", "/contacts"];
        for path in paths {
            let response = test_router()
                .oneshot(
                    Request::builder()
                        .uri(path)
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_ne!(
                response.status(),
                StatusCode::NOT_FOUND,
                "{path} ต้องถูก mount (404 = route หาย)"
            );
        }
    }
}
