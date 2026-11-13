//! DTO / command ของ Service Job

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================ views (responses)

#[derive(Debug, Clone, Serialize)]
pub struct GroupView {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct UpdateGroupCommand {
    pub name: Option<String>,
    pub kind: Option<String>,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub is_active: Option<bool>,
}

/// บริษัท/นิติบุคคลใต้ Group — เรือผูกกับบริษัท ไม่ใช่ Group โดยตรง
#[derive(Debug, Clone, Serialize)]
pub struct CompanyView {
    pub id: Uuid,
    pub group_id: Uuid,
    pub code: String,
    pub name: String,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct VesselView {
    pub id: Uuid,
    pub group_id: Uuid,
    pub company_id: Uuid,
    pub code: String,
    pub name: String,
    pub ves_type: Option<String>,
    pub callsign: Option<String>,
    pub imo: Option<String>,
    pub mmsi: Option<String>,
    pub year_built: Option<String>,
    pub flag: Option<String>,
    pub gross_tonnage: Option<String>,
    pub home_port: Option<String>,
    /// เบอร์ VoIP ของเรือ (ของเดิม copy ลงทุกใบงาน)
    pub voip_no: Option<String>,
    pub survey_required: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectView {
    pub id: Uuid,
    pub vessel_id: Uuid,
    pub code: String,
    pub agreement_start: Option<NaiveDate>,
    pub agreement_end: Option<NaiveDate>,
    pub survey_required: Option<bool>,
    pub status: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobSummaryView {
    pub id: Uuid,
    pub job_no: Option<String>,
    pub plan_no: Option<String>,
    pub status: String,
    pub work_type: String,
    pub priority: i16,
    pub description: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub return_count: i32,
    /// monthly | quarterly | semiannual | annual (null = งานครั้งเดียว)
    pub recurrence_rule: Option<String>,
    pub vessel_id: Uuid,
    pub vessel_name: String,
    pub project_code: String,
    pub group_name: String,
    pub attachment_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttachmentView {
    pub id: Uuid,
    pub job_id: Uuid,
    pub kind: String,
    pub file_name: String,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub uploaded_by: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryView {
    pub id: Uuid,
    pub from_status: Option<String>,
    pub to_status: Option<String>,
    pub action: String,
    pub by_user: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WaiverView {
    pub id: Uuid,
    pub rule: String,
    pub reason: String,
    pub approved_by: String,
    pub approved_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobDetailView {
    #[serde(flatten)]
    pub summary: JobSummaryView,
    pub remark: Option<String>,
    pub recurrence_until: Option<NaiveDate>,
    pub recurrence_parent_id: Option<Uuid>,
    /// ท่าเรือที่นัด (ของเดิม `port_name`/`port_province` ต่อใบ)
    pub port_name: Option<String>,
    pub port_province: Option<String>,
    /// ผู้ติดต่อบนเรือที่ใช้ในใบงานนี้
    pub contact: Option<ContactView>,
    /// เบอร์ VoIP ของเรือ (อ่านจาก vessel)
    pub vessel_voip_no: Option<String>,
    pub eta: Option<DateTime<Utc>>,
    pub etd: Option<DateTime<Utc>>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub group_id: Uuid,
    pub group_code: String,
    pub project_id: Uuid,
    pub products: Vec<String>,
    pub equipment: Vec<EquipmentView>,
    pub assignments: Vec<AssignmentView>,
    pub documents: Vec<DocumentView>,
    pub attachments: Vec<AttachmentView>,
    pub waivers: Vec<WaiverView>,
    pub history: Vec<HistoryView>,
    /// รายงานผลหลังจบงาน (F2) — `None` = ยังไม่เริ่มกรอก
    pub report: Option<ReportView>,
    /// วัสดุที่เบิก/คืนผูกกับงานนี้ (อ่านจาก inventory ledger)
    pub materials: JobMaterialsView,
}

#[derive(Debug, Clone, Serialize)]
pub struct EquipmentView {
    pub id: Uuid,
    pub sku_id: Option<Uuid>,
    pub code: Option<String>,
    pub name: String,
    pub serial_number: Option<String>,
    pub quantity: f64,
    /// install | remove | replace | check
    pub action: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VesselEquipmentView {
    pub id: Uuid,
    pub vessel_id: Uuid,
    pub job_id: Option<Uuid>,
    /// สินค้าในคลัง (null = เพิ่มด้วยมือ/ข้อมูลเก่า)
    pub sku_id: Option<Uuid>,
    pub code: Option<String>,
    pub name: String,
    pub serial_number: Option<String>,
    pub quantity: f64,
    /// installed | removed
    pub status: String,
    pub installed_at: Option<NaiveDate>,
    pub removed_at: Option<NaiveDate>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VesselEquipmentInput {
    pub code: Option<String>,
    pub name: String,
    pub serial_number: Option<String>,
    pub quantity: Option<f64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContactView {
    pub id: Uuid,
    pub vessel_id: Uuid,
    pub name: String,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AssignmentView {
    pub id: Uuid,
    pub employee_id: Option<Uuid>,
    pub member_name: Option<String>,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DocumentView {
    pub id: Uuid,
    pub kind: String,
    pub number: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SuspensionView {
    pub id: Uuid,
    pub vessel_id: Uuid,
    pub from_date: NaiveDate,
    pub to_date: Option<NaiveDate>,
    pub reason: String,
    pub status: String,
    /// สถานะที่คำนวณจากวันที่จริง (scheduled|active|ended)
    pub effective_status: String,
    pub created_by: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobNotificationView {
    pub id: Uuid,
    pub title: String,
    pub message: String,
    pub reference_id: Option<Uuid>,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

/// กล่องแจ้งเตือนของ **ผู้ใช้ที่ล็อกอินอยู่** (`unread` = จำนวนที่ยังไม่อ่านทั้งหมด)
#[derive(Debug, Clone, Default, Serialize)]
pub struct JobNotificationList {
    pub unread: i64,
    pub data: Vec<JobNotificationView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatsView {
    pub all: i64,
    pub planned: i64,
    pub created: i64,
    pub verify: i64,
    pub approve: i64,
    pub wait: i64,
    pub completed: i64,
    pub cancel: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PaginatedJobs {
    pub data: Vec<JobSummaryView>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct VesselNodeView {
    pub vessel: VesselView,
    pub projects: Vec<ProjectNodeView>,
    pub open_jobs: i64,
    pub suspended: Option<SuspensionView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectNodeView {
    pub project: ProjectView,
    pub jobs: Vec<JobSummaryView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompanyNodeView {
    pub company: CompanyView,
    pub vessels: Vec<VesselNodeView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroupNodeView {
    pub group: GroupView,
    pub companies: Vec<CompanyNodeView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalendarEventView {
    pub id: Uuid,
    pub job_no: Option<String>,
    pub plan_no: Option<String>,
    pub is_plan: bool,
    pub status: String,
    pub work_type: String,
    pub due_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub vessel_id: Uuid,
    pub vessel_name: String,
    pub project_code: String,
    pub group_name: String,
    pub description: Option<String>,
    pub attachment_count: i64,
}

// ============================================================ commands (input)

#[derive(Debug, Clone, Deserialize)]
pub struct CreateGroupCommand {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub kind: Option<String>,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateCompanyCommand {
    pub code: String,
    pub name: String,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct UpdateCompanyCommand {
    pub name: Option<String>,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateVesselCommand {
    pub code: String,
    pub name: String,
    pub ves_type: Option<String>,
    pub callsign: Option<String>,
    pub imo: Option<String>,
    pub mmsi: Option<String>,
    pub year_built: Option<String>,
    pub flag: Option<String>,
    pub gross_tonnage: Option<String>,
    pub home_port: Option<String>,
    /// เบอร์ VoIP ของเรือ (ของเดิม copy ลงทุกใบงาน)
    pub voip_no: Option<String>,
    /// default = true (ต้อง Survey ก่อนติดตั้ง)
    pub survey_required: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct UpdateVesselCommand {
    pub name: Option<String>,
    pub ves_type: Option<String>,
    pub callsign: Option<String>,
    pub imo: Option<String>,
    pub mmsi: Option<String>,
    pub year_built: Option<String>,
    pub flag: Option<String>,
    pub gross_tonnage: Option<String>,
    pub home_port: Option<String>,
    pub voip_no: Option<String>,
    pub survey_required: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateProjectCommand {
    pub code: String,
    pub agreement_start: Option<NaiveDate>,
    pub agreement_end: Option<NaiveDate>,
    pub survey_required: Option<bool>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateJobCommand {
    pub project_id: Uuid,
    pub work_type: String,
    pub description: Option<String>,
    /// หมายเหตุตอนสร้าง (ของเดิม `remark_create` — กรอกครบทุกใบ)
    pub remark: Option<String>,
    /// ท่าเรือที่นัด (ของเดิม `port_name`/`port_province`)
    pub port_name: Option<String>,
    pub port_province: Option<String>,
    /// ผู้ติดต่อบนเรือ (ต้องเป็นของเรือลำนี้)
    pub contact_id: Option<Uuid>,
    #[serde(default)]
    pub priority: Option<i16>,
    pub due_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub eta: Option<DateTime<Utc>>,
    pub etd: Option<DateTime<Utc>>,
    #[serde(default)]
    pub products: Vec<String>,
    #[serde(default)]
    pub assignments: Vec<AssignmentInput>,
    /// อุปกรณ์ที่ติดตั้ง/ถอดในใบนี้ (ของเดิม `tbl_service_detail`)
    #[serde(default)]
    pub equipment: Vec<EquipmentInput>,
    /// เอกสารอ้างอิง (ของเดิม `tbl_service_docs`)
    #[serde(default)]
    pub documents: Vec<DocumentInput>,
    /// monthly | quarterly | semiannual | annual — ปิดงานแล้วสร้างแผนรอบถัดไปให้
    pub recurrence_rule: Option<String>,
    pub recurrence_until: Option<NaiveDate>,
    /// true = ยอมให้สร้าง/นัดงานทับช่วงที่เรือถูกระงับ (admin)
    #[serde(default)]
    pub override_suspension: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreatePlanCommand {
    pub project_id: Uuid,
    pub work_type: String,
    pub description: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    #[serde(default)]
    pub products: Vec<String>,
    #[serde(default)]
    pub assignments: Vec<AssignmentInput>,
    #[serde(default)]
    pub override_suspension: bool,
    pub recurrence_rule: Option<String>,
    pub recurrence_until: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssignmentInput {
    pub employee_id: Option<Uuid>,
    pub member_name: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EquipmentInput {
    pub sku_id: Option<Uuid>,
    pub code: Option<String>,
    pub name: String,
    pub serial_number: Option<String>,
    pub quantity: Option<f64>,
    /// install | remove | replace | check (default install)
    pub action: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentInput {
    /// quotation | po | contract
    pub kind: String,
    pub number: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateContactCommand {
    pub name: String,
    pub tel: Option<String>,
    pub email: Option<String>,
    #[serde(default)]
    pub is_primary: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateJobCommand {
    pub description: Option<String>,
    pub remark: Option<String>,
    pub port_name: Option<String>,
    pub port_province: Option<String>,
    pub contact_id: Option<Uuid>,
    pub recurrence_rule: Option<String>,
    pub recurrence_until: Option<NaiveDate>,
    pub priority: Option<i16>,
    pub due_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub eta: Option<DateTime<Utc>>,
    pub etd: Option<DateTime<Utc>>,
    #[serde(default)]
    pub override_suspension: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReturnJobCommand {
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WaiverCommand {
    #[serde(default = "default_waiver_rule")]
    pub rule: String,
    pub reason: String,
}

fn default_waiver_rule() -> String {
    "installation_requires_survey".to_string()
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateSuspensionCommand {
    pub from_date: NaiveDate,
    pub to_date: Option<NaiveDate>,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EndSuspensionCommand {
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct JobListQuery {
    pub status: Option<String>,
    pub group_id: Option<Uuid>,
    pub vessel_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub q: Option<String>,
    pub include_plans: Option<bool>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct CalendarQuery {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub group_id: Option<Uuid>,
    pub vessel_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct TreeQuery {
    pub q: Option<String>,
}

// ============================================================ reports (F2)

#[derive(Debug, Clone, Serialize)]
pub struct ReportView {
    pub id: Uuid,
    pub job_id: Uuid,
    pub template_key: String,
    /// ข้อมูลหัวรายงาน (NVR IP, PC name, …) — map ของ code → ค่า
    pub header: BTreeMap<String, String>,
    /// คำตอบรายข้อ — map ของ code → ค่า (`pass`/`red`/`checked`/`1..5`/วันที่/ข้อความ)
    pub answers: BTreeMap<String, String>,
    pub customer_remark: Option<String>,
    pub customer_comment: Option<String>,
    pub status: String,
    pub signed_by: Option<String>,
    pub submitted_by: Option<String>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaveReportCommand {
    /// ไม่ส่ง = ใช้ template ที่บันทึกไว้ (หรือเลือกจาก product ของงานให้อัตโนมัติ)
    pub template_key: Option<String>,
    #[serde(default)]
    pub header: BTreeMap<String, String>,
    #[serde(default)]
    pub answers: BTreeMap<String, String>,
    pub customer_remark: Option<String>,
    pub customer_comment: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct SubmitReportCommand {
    /// ชื่อผู้รับงานฝั่งลูกค้า (ลายเซ็นบนใบงาน)
    pub signed_by: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScheduleJobCommand {
    pub due_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    /// true = ยอมให้เลื่อนทับช่วงที่เรือถูกระงับ
    #[serde(default)]
    pub override_suspension: bool,
}

// ======================================================== materials (F3)

#[derive(Debug, Clone, Deserialize)]
pub struct MaterialItemCommand {
    pub sku_id: Uuid,
    pub quantity: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MaterialIssueCommand {
    pub warehouse_id: Uuid,
    pub items: Vec<MaterialItemCommand>,
    pub reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MaterialMovementView {
    pub transaction_id: Uuid,
    pub transaction_number: String,
    /// `ISSUE` = เบิก, `RETURN` = คืน
    pub transaction_type: String,
    pub sku_id: Uuid,
    pub sku_code: String,
    pub sku_name: String,
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    pub quantity: f64,
    /// ราคาต่อหน่วยที่ snapshot ไว้ตอนเคลื่อนไหว (null = SKU ยังไม่ตั้งราคา)
    pub unit_cost: Option<f64>,
    /// quantity × unit_cost (0 เมื่อยังไม่ตั้งราคา)
    pub cost: f64,
    pub notes: Option<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct JobMaterialsView {
    pub job_id: Uuid,
    pub job_no: Option<String>,
    pub issues: Vec<MaterialMovementView>,
    pub returns: Vec<MaterialMovementView>,
    /// ผลรวมจำนวนที่เบิก
    pub issued_total: f64,
    /// ผลรวมจำนวนที่คืน
    pub returned_total: f64,
    /// คงเหลือสุทธิ (issued − returned)
    pub net_total: f64,
    /// ต้นทุนวัสดุที่เบิก (บาท)
    pub issued_cost: f64,
    /// ต้นทุนวัสดุที่คืน (บาท)
    pub returned_cost: f64,
    /// ต้นทุนวัสดุคงเหลือในงาน (issued_cost − returned_cost)
    pub net_cost: f64,
}

// ========================================================== master data (config)
// ข้อมูลที่ใช้ซ้ำหลายรอบ: จังหวัด/ท่าเรือ/ผลิตภัณฑ์/ผู้ติดต่อ/ทะเบียน SN

#[derive(Debug, Clone, Serialize)]
pub struct ProvinceView {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub region: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateProvinceCommand {
    pub code: String,
    pub name: String,
    pub region: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct UpdateProvinceCommand {
    pub name: Option<String>,
    pub region: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PortView {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub province: Option<String>,
    pub country: String,
    pub note: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreatePortCommand {
    pub code: String,
    pub name: String,
    pub province: Option<String>,
    pub country: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct UpdatePortCommand {
    pub name: Option<String>,
    pub province: Option<String>,
    pub country: Option<String>,
    pub note: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProductView {
    pub code: String,
    pub name: String,
    pub category: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateProductCommand {
    pub code: String,
    pub name: String,
    pub category: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct UpdateProductCommand {
    pub name: Option<String>,
    pub category: Option<String>,
    pub is_active: Option<bool>,
}

/// Serial Number ที่ผูกกับ SKU/คลัง/เรือ/ใบงาน
#[derive(Debug, Clone, Serialize)]
pub struct SerialView {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub sku_code: String,
    pub sku_name: String,
    pub serial_number: String,
    pub warehouse_id: Option<Uuid>,
    pub warehouse_code: Option<String>,
    pub vessel_id: Option<Uuid>,
    pub vessel_code: Option<String>,
    pub vessel_name: Option<String>,
    pub job_id: Option<Uuid>,
    pub job_no: Option<String>,
    /// in_stock | issued | installed | returned | damaged
    pub status: String,
    pub installed_at: Option<NaiveDate>,
    pub returned_at: Option<NaiveDate>,
    /// วันหมดอายุ (null = ไม่มี/ไม่ระบุ)
    pub expires_at: Option<NaiveDate>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateSerialCommand {
    pub sku_id: Uuid,
    pub serial_number: String,
    pub warehouse_id: Option<Uuid>,
    pub expires_at: Option<NaiveDate>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct UpdateSerialCommand {
    pub serial_number: Option<String>,
    pub warehouse_id: Option<Uuid>,
    pub expires_at: Option<NaiveDate>,
    pub note: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WriteOffSerialCommand {
    /// expired | damaged
    pub reason: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssignSerialCommand {
    pub vessel_id: Uuid,
    pub job_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReturnSerialCommand {
    pub warehouse_id: Option<Uuid>,
}

/// ผู้ติดต่อ + บริบทเรือ/บริษัท/กลุ่ม (หน้าตั้งค่าผู้ติดต่อ)
#[derive(Debug, Clone, Serialize)]
pub struct ContactSummaryView {
    pub id: Uuid,
    pub vessel_id: Uuid,
    pub vessel_code: String,
    pub vessel_name: String,
    pub company_name: Option<String>,
    pub group_name: Option<String>,
    pub name: String,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct UpdateContactCommand {
    pub name: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct MasterQuery {
    pub q: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct SerialQuery {
    pub q: Option<String>,
    pub sku_id: Option<Uuid>,
    pub vessel_id: Option<Uuid>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ContactQuery {
    pub q: Option<String>,
    pub vessel_id: Option<Uuid>,
}
