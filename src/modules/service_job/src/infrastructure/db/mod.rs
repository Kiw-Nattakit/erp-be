//! PostgreSQL implementation ของ Service Job repository
//!
//! หมายเหตุการออกแบบ: ใช้ SQL ตรงผ่าน SeaORM `Statement` (ไม่สร้าง SeaORM entity
//! 13 ตัว) เพราะตารางส่วนใหญ่เป็น document-style และ read pattern เป็น join-heavy
//! — เลือกอ่านค่าออกมาเป็น text (`to_char`) แล้ว parse ใน Rust เพื่อไม่ให้ชนปัญหา
//! type decode (numeric/timestamp) แบบที่เคยเจอกับ `skus.reorder_point`

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, QueryResult, Statement, Value};
use uuid::Uuid;

use crate::application::dto::{
    AssignmentInput, AssignmentView, AttachmentView, CalendarEventView, CalendarQuery, CompanyView,
    ContactQuery, ContactSummaryView, ContactView, CreateCompanyCommand, CreateContactCommand,
    CreateGroupCommand, CreatePortCommand, CreateProductCommand, CreateProjectCommand,
    CreateProvinceCommand, CreateSerialCommand, CreateSuspensionCommand, CreateVesselCommand,
    DocumentInput, DocumentView, EquipmentInput, EquipmentView, GroupView, HistoryView,
    JobDetailView, JobListQuery, JobMaterialsView, JobNotificationList, JobNotificationView,
    JobSummaryView, MasterQuery, MaterialMovementView, PaginatedJobs, PortView, ProductView,
    ProjectView, ProvinceView, ReportView, SerialQuery, SerialView, StatsView, SuspensionView,
    UpdateCompanyCommand, UpdateContactCommand, UpdateGroupCommand, UpdatePortCommand,
    UpdateProductCommand, UpdateProvinceCommand, UpdateSerialCommand, UpdateVesselCommand,
    VesselEquipmentView, VesselView, WaiverView,
};
use crate::domain::{JobAction, JobStatus, ReportTemplate, RepositoryError, ServiceJob, WorkType};

const TS_FMT: &str = "YYYY-MM-DD\"T\"HH24:MI:SS";

// ============================================================== row helpers

fn s(row: &QueryResult, col: &str) -> String {
    row.try_get::<Option<String>>("", col)
        .ok()
        .flatten()
        .unwrap_or_default()
}

fn os(row: &QueryResult, col: &str) -> Option<String> {
    row.try_get::<Option<String>>("", col).ok().flatten()
}

fn i64v(row: &QueryResult, col: &str) -> i64 {
    row.try_get::<Option<i64>>("", col)
        .ok()
        .flatten()
        .unwrap_or(0)
}

fn f64v(row: &QueryResult, col: &str) -> f64 {
    os(row, col)
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0)
}

fn boolv(row: &QueryResult, col: &str) -> bool {
    row.try_get::<Option<bool>>("", col)
        .ok()
        .flatten()
        .unwrap_or(false)
}

fn date(row: &QueryResult, col: &str) -> Option<NaiveDate> {
    os(row, col).and_then(|v| NaiveDate::parse_from_str(&v, "%Y-%m-%d").ok())
}

fn ts(row: &QueryResult, col: &str) -> DateTime<Utc> {
    os(row, col)
        .and_then(|v| NaiveDateTime::parse_from_str(&v, "%Y-%m-%dT%H:%M:%S").ok())
        .map(|naive| DateTime::from_naive_utc_and_offset(naive, Utc))
        .unwrap_or_else(Utc::now)
}

fn opt_ts(row: &QueryResult, col: &str) -> Option<DateTime<Utc>> {
    os(row, col)
        .and_then(|v| NaiveDateTime::parse_from_str(&v, "%Y-%m-%dT%H:%M:%S").ok())
        .map(|naive| DateTime::from_naive_utc_and_offset(naive, Utc))
}

/// วันที่ → string สำหรับส่งเป็น parameter (แล้ว CAST ใน SQL)
fn ds(value: Option<NaiveDate>) -> Value {
    Value::String(value.map(|d| Box::new(d.format("%Y-%m-%d").to_string())))
}

fn tsv(value: Option<DateTime<Utc>>) -> Value {
    Value::String(value.map(|d| Box::new(d.format("%Y-%m-%d %H:%M:%S").to_string())))
}

fn st(value: impl Into<String>) -> Value {
    Value::String(Some(Box::new(value.into())))
}

fn ost(value: Option<String>) -> Value {
    Value::String(value.map(Box::new))
}

// ==================================================================== repo

#[derive(Clone)]
pub struct PostgresServiceJobRepository {
    db: DatabaseConnection,
}

impl PostgresServiceJobRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn all(
        &self,
        sql: &str,
        values: Vec<Value>,
    ) -> Result<Vec<QueryResult>, RepositoryError> {
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, sql, values);
        Ok(self.db.query_all(statement).await?)
    }

    async fn one(
        &self,
        sql: &str,
        values: Vec<Value>,
    ) -> Result<Option<QueryResult>, RepositoryError> {
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, sql, values);
        Ok(self.db.query_one(statement).await?)
    }

    async fn exec(&self, sql: &str, values: Vec<Value>) -> Result<u64, RepositoryError> {
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, sql, values);
        Ok(self.db.execute(statement).await?.rows_affected())
    }

    // ------------------------------------------------------------- sequences
    /// `YY` + running 4 หลัก (เช่น 240079) หรือ `PL` + running 6 หลัก
    pub async fn next_sequence(
        &self,
        doc_type: &str,
        period: &str,
    ) -> Result<i64, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO document_sequences (doc_type, period, last_number, updated_at)
                VALUES ($1, $2, 1, now())
                ON CONFLICT (doc_type, period)
                DO UPDATE SET last_number = document_sequences.last_number + 1, updated_at = now()
                RETURNING last_number
                "#,
                vec![st(doc_type), st(period)],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("document_sequences".to_string()))?;
        Ok(i64v(&row, "last_number"))
    }

    // ---------------------------------------------------------------- groups
    pub async fn insert_group(
        &self,
        cmd: &CreateGroupCommand,
    ) -> Result<GroupView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_groups (code, name, kind, tax_id, address, tel, email)
                VALUES (UPPER($1), $2, COALESCE($3,'customer'), $4, $5, $6, $7)
                RETURNING id::text, code, name, kind, tax_id, address, tel, email, is_active
                "#,
                vec![
                    st(cmd.code.trim()),
                    st(cmd.name.trim()),
                    ost(cmd.kind.clone()),
                    ost(cmd.tax_id.clone()),
                    ost(cmd.address.clone()),
                    ost(cmd.tel.clone()),
                    ost(cmd.email.clone()),
                ],
            )
            .await
            .map_err(|e| match e {
                RepositoryError::Database(sea_orm::DbErr::Query(m))
                    if m.to_string().contains("duplicate") =>
                {
                    RepositoryError::Duplicate(format!("group code {}", cmd.code))
                }
                other => other,
            })?
            .ok_or_else(|| RepositoryError::NotFound("service_groups".to_string()))?;
        Ok(group_from(&row))
    }

    pub async fn list_groups(&self, q: Option<&str>) -> Result<Vec<GroupView>, RepositoryError> {
        let mut sql = String::from(
            "SELECT id::text, code, name, kind, tax_id, address, tel, email, is_active
             FROM service_groups",
        );
        let mut values: Vec<Value> = Vec::new();
        if let Some(q) = q.filter(|q| !q.trim().is_empty()) {
            sql.push_str(" WHERE (code ILIKE $1 OR name ILIKE $1)");
            values.push(st(format!("%{}%", q.trim())));
        }
        sql.push_str(" ORDER BY code ASC");
        Ok(self
            .all(&sql, values)
            .await?
            .iter()
            .map(group_from)
            .collect())
    }

    pub async fn get_group(&self, id: Uuid) -> Result<Option<GroupView>, RepositoryError> {
        Ok(self
            .one(
                "SELECT id::text, code, name, kind, tax_id, address, tel, email, is_active
                 FROM service_groups WHERE id = CAST($1 AS uuid)",
                vec![st(id.to_string())],
            )
            .await?
            .map(|row| group_from(&row)))
    }

    pub async fn update_group(
        &self,
        id: Uuid,
        cmd: &UpdateGroupCommand,
    ) -> Result<GroupView, RepositoryError> {
        let row = self
            .one(
                r#"
                UPDATE service_groups SET
                    name       = COALESCE($2, name),
                    kind       = COALESCE($3, kind),
                    tax_id     = COALESCE($4, tax_id),
                    address    = COALESCE($5, address),
                    tel        = COALESCE($6, tel),
                    email      = COALESCE($7, email),
                    is_active  = COALESCE(CAST($8 AS boolean), is_active),
                    updated_at = now()
                WHERE id = CAST($1 AS uuid)
                RETURNING id::text, code, name, kind, tax_id, address, tel, email, is_active
                "#,
                vec![
                    st(id.to_string()),
                    ost(cmd.name.clone()),
                    ost(cmd.kind.clone()),
                    ost(cmd.tax_id.clone()),
                    ost(cmd.address.clone()),
                    ost(cmd.tel.clone()),
                    ost(cmd.email.clone()),
                    ost(cmd.is_active.map(|v| v.to_string())),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("group {id}")))?;
        Ok(group_from(&row))
    }

    // ------------------------------------------------------------- companies
    pub async fn insert_company(
        &self,
        group_id: Uuid,
        cmd: &CreateCompanyCommand,
    ) -> Result<CompanyView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_companies (group_id, code, name, tax_id, address, tel, email)
                VALUES (CAST($1 AS uuid), UPPER($2), $3, $4, $5, $6, $7)
                RETURNING id::text, group_id::text, code, name, tax_id, address, tel, email, is_active
                "#,
                vec![
                    st(group_id.to_string()),
                    st(cmd.code.trim()),
                    st(cmd.name.trim()),
                    ost(cmd.tax_id.clone()),
                    ost(cmd.address.clone()),
                    ost(cmd.tel.clone()),
                    ost(cmd.email.clone()),
                ],
            )
            .await
            .map_err(|e| match e {
                RepositoryError::Database(sea_orm::DbErr::Query(m))
                    if m.to_string().contains("duplicate") =>
                {
                    RepositoryError::Duplicate(format!("company code {}", cmd.code))
                }
                other => other,
            })?
            .ok_or_else(|| RepositoryError::NotFound("service_companies".to_string()))?;
        Ok(company_from(&row))
    }

    pub async fn list_companies(
        &self,
        group_id: Uuid,
    ) -> Result<Vec<CompanyView>, RepositoryError> {
        Ok(self
            .all(
                "SELECT id::text, group_id::text, code, name, tax_id, address, tel, email, is_active
                 FROM service_companies WHERE group_id = CAST($1 AS uuid) ORDER BY code ASC",
                vec![st(group_id.to_string())],
            )
            .await?
            .iter()
            .map(company_from)
            .collect())
    }

    pub async fn get_company(&self, id: Uuid) -> Result<Option<CompanyView>, RepositoryError> {
        Ok(self
            .one(
                "SELECT id::text, group_id::text, code, name, tax_id, address, tel, email, is_active
                 FROM service_companies WHERE id = CAST($1 AS uuid)",
                vec![st(id.to_string())],
            )
            .await?
            .map(|row| company_from(&row)))
    }

    pub async fn update_company(
        &self,
        id: Uuid,
        cmd: &UpdateCompanyCommand,
    ) -> Result<CompanyView, RepositoryError> {
        let row = self
            .one(
                r#"
                UPDATE service_companies SET
                    name       = COALESCE($2, name),
                    tax_id     = COALESCE($3, tax_id),
                    address    = COALESCE($4, address),
                    tel        = COALESCE($5, tel),
                    email      = COALESCE($6, email),
                    is_active  = COALESCE(CAST($7 AS boolean), is_active),
                    updated_at = now()
                WHERE id = CAST($1 AS uuid)
                RETURNING id::text, group_id::text, code, name, tax_id, address, tel, email, is_active
                "#,
                vec![
                    st(id.to_string()),
                    ost(cmd.name.clone()),
                    ost(cmd.tax_id.clone()),
                    ost(cmd.address.clone()),
                    ost(cmd.tel.clone()),
                    ost(cmd.email.clone()),
                    ost(cmd.is_active.map(|v| v.to_string())),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("company {id}")))?;
        Ok(company_from(&row))
    }

    // --------------------------------------------------------------- vessels
    pub async fn insert_vessel(
        &self,
        group_id: Uuid,
        company_id: Uuid,
        cmd: &CreateVesselCommand,
    ) -> Result<VesselView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO vessels (group_id, company_id, code, name, ves_type, callsign, imo, mmsi,
                                     year_built, flag, gross_tonnage, home_port, voip_no, survey_required)
                VALUES (CAST($1 AS uuid), CAST($2 AS uuid), UPPER($3), $4, $5, $6, $7, $8, $9, $10,
                        $11, $12, $13, COALESCE(CAST($14 AS boolean), TRUE))
                RETURNING id::text, group_id::text, company_id::text, code, name, ves_type, callsign,
                          imo, mmsi, year_built, flag, gross_tonnage, home_port, voip_no,
                          survey_required, is_active
                "#,
                vec![
                    st(group_id.to_string()),
                    st(company_id.to_string()),
                    st(cmd.code.trim()),
                    st(cmd.name.trim()),
                    ost(cmd.ves_type.clone()),
                    ost(cmd.callsign.clone()),
                    ost(cmd.imo.clone()),
                    ost(cmd.mmsi.clone()),
                    ost(cmd.year_built.clone()),
                    ost(cmd.flag.clone()),
                    ost(cmd.gross_tonnage.clone()),
                    ost(cmd.home_port.clone()),
                    ost(cmd.voip_no.clone()),
                    ost(cmd.survey_required.map(|v| v.to_string())),
                ],
            )
            .await
            .map_err(|e| match e {
                RepositoryError::Database(sea_orm::DbErr::Query(m))
                    if m.to_string().contains("duplicate") =>
                {
                    RepositoryError::Duplicate(format!("vessel code {}", cmd.code))
                }
                other => other,
            })?
            .ok_or_else(|| RepositoryError::NotFound("vessels".to_string()))?;
        Ok(vessel_from(&row))
    }

    /// เรือทั้งหมดของ Group (ข้ามทุกบริษัท) — endpoint เดิม `GET /groups/:id/vessels`
    pub async fn list_vessels(&self, group_id: Uuid) -> Result<Vec<VesselView>, RepositoryError> {
        self.vessels_where(
            "v.group_id = CAST($1 AS uuid) ORDER BY v.code ASC",
            vec![st(group_id.to_string())],
        )
        .await
    }

    /// เรือของบริษัทเดียว — ใช้ทั้ง Working Tree และหน้าจัดการบริษัท
    pub async fn list_vessels_by_company(
        &self,
        company_id: Uuid,
    ) -> Result<Vec<VesselView>, RepositoryError> {
        self.vessels_where(
            "v.company_id = CAST($1 AS uuid) ORDER BY v.code ASC",
            vec![st(company_id.to_string())],
        )
        .await
    }

    async fn vessels_where(
        &self,
        filter: &str,
        values: Vec<Value>,
    ) -> Result<Vec<VesselView>, RepositoryError> {
        let sql = format!(
            "SELECT v.id::text, v.group_id::text, v.company_id::text, v.code, v.name, v.ves_type,
                    v.callsign, v.imo, v.mmsi, v.year_built, v.flag, v.gross_tonnage, v.home_port,
                    v.voip_no, v.survey_required, v.is_active
             FROM vessels v WHERE {filter}"
        );
        Ok(self
            .all(&sql, values)
            .await?
            .iter()
            .map(vessel_from)
            .collect())
    }

    pub async fn get_vessel(&self, id: Uuid) -> Result<Option<VesselView>, RepositoryError> {
        Ok(self
            .one(
                "SELECT id::text, group_id::text, company_id::text, code, name, ves_type, callsign,
                        imo, mmsi, year_built, flag, gross_tonnage, home_port, voip_no,
                        survey_required, is_active
                 FROM vessels WHERE id = CAST($1 AS uuid)",
                vec![st(id.to_string())],
            )
            .await?
            .map(|row| vessel_from(&row)))
    }

    pub async fn update_vessel(
        &self,
        id: Uuid,
        cmd: &UpdateVesselCommand,
    ) -> Result<VesselView, RepositoryError> {
        let row = self
            .one(
                r#"
                UPDATE vessels SET
                    name            = COALESCE($2, name),
                    ves_type        = COALESCE($3, ves_type),
                    callsign        = COALESCE($4, callsign),
                    imo             = COALESCE($5, imo),
                    mmsi            = COALESCE($6, mmsi),
                    year_built      = COALESCE($7, year_built),
                    flag            = COALESCE($8, flag),
                    gross_tonnage   = COALESCE($9, gross_tonnage),
                    home_port       = COALESCE($10, home_port),
                    voip_no         = COALESCE($11, voip_no),
                    survey_required = COALESCE(CAST($12 AS boolean), survey_required),
                    is_active       = COALESCE(CAST($13 AS boolean), is_active),
                    updated_at      = now()
                WHERE id = CAST($1 AS uuid)
                RETURNING id::text, group_id::text, company_id::text, code, name, ves_type,
                          callsign, imo, mmsi, year_built, flag, gross_tonnage, home_port,
                          voip_no, survey_required, is_active
                "#,
                vec![
                    st(id.to_string()),
                    ost(cmd.name.clone()),
                    ost(cmd.ves_type.clone()),
                    ost(cmd.callsign.clone()),
                    ost(cmd.imo.clone()),
                    ost(cmd.mmsi.clone()),
                    ost(cmd.year_built.clone()),
                    ost(cmd.flag.clone()),
                    ost(cmd.gross_tonnage.clone()),
                    ost(cmd.home_port.clone()),
                    ost(cmd.voip_no.clone()),
                    ost(cmd.survey_required.map(|v| v.to_string())),
                    ost(cmd.is_active.map(|v| v.to_string())),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("vessel {id}")))?;
        Ok(vessel_from(&row))
    }

    pub async fn count_open_jobs(&self, vessel_id: Uuid) -> Result<i64, RepositoryError> {
        let row = self
            .one(
                "SELECT COUNT(*) AS n FROM service_jobs
                 WHERE vessel_id = CAST($1 AS uuid) AND status NOT IN ('completed','cancel')",
                vec![st(vessel_id.to_string())],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("count".to_string()))?;
        Ok(i64v(&row, "n"))
    }

    /// มีงาน Survey ของเรือ(และ project) ที่จบงานแล้วหรือยัง
    pub async fn has_finished_survey(
        &self,
        vessel_id: Uuid,
        project_id: Uuid,
    ) -> Result<bool, RepositoryError> {
        let row = self
            .one(
                r#"
                SELECT COUNT(*) AS n FROM service_jobs
                WHERE vessel_id = CAST($1 AS uuid)
                  AND project_id = CAST($2 AS uuid)
                  AND work_type = 'survey'
                  AND status IN ('wait','completed')
                "#,
                vec![st(vessel_id.to_string()), st(project_id.to_string())],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("count".to_string()))?;
        Ok(i64v(&row, "n") > 0)
    }

    // -------------------------------------------------------------- projects
    pub async fn insert_project(
        &self,
        vessel_id: Uuid,
        cmd: &CreateProjectCommand,
    ) -> Result<ProjectView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO projects (vessel_id, code, agreement_start, agreement_end,
                                      survey_required, note)
                VALUES (CAST($1 AS uuid), UPPER($2), CAST($3 AS date), CAST($4 AS date),
                        CAST($5 AS boolean), $6)
                RETURNING id::text, vessel_id::text, code,
                          to_char(agreement_start,'YYYY-MM-DD') AS agreement_start,
                          to_char(agreement_end,'YYYY-MM-DD') AS agreement_end,
                          survey_required, status, note
                "#,
                vec![
                    st(vessel_id.to_string()),
                    st(cmd.code.trim()),
                    ds(cmd.agreement_start),
                    ds(cmd.agreement_end),
                    ost(cmd.survey_required.map(|v| v.to_string())),
                    ost(cmd.note.clone()),
                ],
            )
            .await
            .map_err(|e| match e {
                RepositoryError::Database(sea_orm::DbErr::Query(m))
                    if m.to_string().contains("duplicate") =>
                {
                    RepositoryError::Duplicate(format!("project code {}", cmd.code))
                }
                other => other,
            })?
            .ok_or_else(|| RepositoryError::NotFound("projects".to_string()))?;
        Ok(project_from(&row))
    }

    pub async fn list_projects(
        &self,
        vessel_id: Uuid,
    ) -> Result<Vec<ProjectView>, RepositoryError> {
        Ok(self
            .all(
                "SELECT id::text, vessel_id::text, code,
                        to_char(agreement_start,'YYYY-MM-DD') AS agreement_start,
                        to_char(agreement_end,'YYYY-MM-DD') AS agreement_end,
                        survey_required, status, note
                 FROM projects WHERE vessel_id = CAST($1 AS uuid) ORDER BY code ASC",
                vec![st(vessel_id.to_string())],
            )
            .await?
            .iter()
            .map(project_from)
            .collect())
    }

    pub async fn get_project(&self, id: Uuid) -> Result<Option<ProjectView>, RepositoryError> {
        Ok(self
            .one(
                "SELECT id::text, vessel_id::text, code,
                        to_char(agreement_start,'YYYY-MM-DD') AS agreement_start,
                        to_char(agreement_end,'YYYY-MM-DD') AS agreement_end,
                        survey_required, status, note
                 FROM projects WHERE id = CAST($1 AS uuid)",
                vec![st(id.to_string())],
            )
            .await?
            .map(|row| project_from(&row)))
    }

    // ------------------------------------------------------------------ jobs
    #[allow(clippy::too_many_arguments)]
    pub async fn insert_job(
        &self,
        job: &ServiceJob,
        priority: i16,
        eta: Option<DateTime<Utc>>,
        etd: Option<DateTime<Utc>>,
        products: &[String],
        assignments: &[AssignmentInput],
        equipment: &[EquipmentInput],
        documents: &[DocumentInput],
    ) -> Result<(), RepositoryError> {
        self.exec(
            r#"
            INSERT INTO service_jobs
                (id, plan_no, job_no, project_id, vessel_id, group_id, work_type, status,
                 priority, description, remark, port_name, port_province, contact_id,
                 recurrence_rule, recurrence_until,
                 due_date, end_date, eta, etd, created_by)
            VALUES (CAST($1 AS uuid), $2, $3, CAST($4 AS uuid), CAST($5 AS uuid),
                    CAST($6 AS uuid), $7, $8, $9, $10, $11, $12, $13, CAST($14 AS uuid),
                    $15, CAST($16 AS date),
                    CAST($17 AS date), CAST($18 AS date), CAST($19 AS timestamp),
                    CAST($20 AS timestamp), $21)
            "#,
            vec![
                st(job.id.to_string()),
                ost(job.plan_no.clone()),
                ost(job.job_no.clone()),
                st(job.project_id.to_string()),
                st(job.vessel_id.to_string()),
                st(job.group_id.to_string()),
                st(job.work_type.as_str()),
                st(job.status.as_str()),
                Value::from(priority),
                ost(job.description.clone()),
                ost(job.remark.clone()),
                ost(job.port_name.clone()),
                ost(job.port_province.clone()),
                ost(job.contact_id.map(|id| id.to_string())),
                ost(job.recurrence_rule.clone()),
                ds(job.recurrence_until),
                ds(job.due_date),
                ds(job.end_date),
                tsv(eta),
                tsv(etd),
                st(job.created_by.clone()),
            ],
        )
        .await?;

        for product in products {
            self.exec(
                "INSERT INTO service_job_products (job_id, product_code)
                 VALUES (CAST($1 AS uuid), $2) ON CONFLICT DO NOTHING",
                vec![st(job.id.to_string()), st(product.clone())],
            )
            .await?;
        }

        for assignment in assignments {
            self.exec(
                "INSERT INTO service_job_assignments (job_id, employee_id, member_name, role)
                 VALUES (CAST($1 AS uuid), CAST($2 AS uuid), $3, COALESCE($4,'technician'))",
                vec![
                    st(job.id.to_string()),
                    ost(assignment.employee_id.map(|id| id.to_string())),
                    ost(assignment.member_name.clone()),
                    ost(assignment.role.clone()),
                ],
            )
            .await?;
        }

        for item in equipment {
            self.insert_equipment(job.id, item).await?;
        }

        for document in documents {
            self.insert_document(job.id, &document.kind, &document.number)
                .await?;
        }

        Ok(())
    }

    pub async fn get_job(&self, id: Uuid) -> Result<Option<ServiceJob>, RepositoryError> {
        let row = self
            .one(
                r#"
                SELECT id::text, plan_no, job_no, project_id::text, vessel_id::text,
                       group_id::text, work_type, status, priority, description, remark,
                       port_name, port_province, contact_id::text,
                       recurrence_rule, to_char(recurrence_until,'YYYY-MM-DD') AS recurrence_until,
                       to_char(due_date,'YYYY-MM-DD') AS due_date,
                       to_char(end_date,'YYYY-MM-DD') AS end_date,
                       to_char(eta, 'YYYY-MM-DD"T"HH24:MI:SS') AS eta,
                       to_char(etd, 'YYYY-MM-DD"T"HH24:MI:SS') AS etd,
                       return_count, created_by,
                       to_char(created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS updated_at
                FROM service_jobs WHERE id = CAST($1 AS uuid)
                "#,
                vec![st(id.to_string())],
            )
            .await?;
        Ok(row.as_ref().map(job_from))
    }

    pub async fn persist_job(&self, job: &ServiceJob) -> Result<(), RepositoryError> {
        self.exec(
            r#"
            UPDATE service_jobs SET
                status = $2, priority = $3, description = $4, remark = $5,
                port_name = $6, port_province = $7,
                contact_id = CAST($8 AS uuid),
                recurrence_rule = $9, recurrence_until = CAST($10 AS date),
                due_date = CAST($11 AS date), end_date = CAST($12 AS date),
                eta = CAST($13 AS timestamp), etd = CAST($14 AS timestamp),
                return_count = $15, job_no = $16, plan_no = $17, updated_at = now()
            WHERE id = CAST($1 AS uuid)
            "#,
            vec![
                st(job.id.to_string()),
                st(job.status.as_str()),
                Value::from(job.priority),
                ost(job.description.clone()),
                ost(job.remark.clone()),
                ost(job.port_name.clone()),
                ost(job.port_province.clone()),
                ost(job.contact_id.map(|id| id.to_string())),
                ost(job.recurrence_rule.clone()),
                ds(job.recurrence_until),
                ds(job.due_date),
                ds(job.end_date),
                tsv(job.eta),
                tsv(job.etd),
                Value::from(job.return_count),
                ost(job.job_no.clone()),
                ost(job.plan_no.clone()),
            ],
        )
        .await?;
        Ok(())
    }

    /// บันทึกว่าใคร/เมื่อไรทำ action นี้ (คอลัมน์ *_by / *_at)
    pub async fn set_stage(
        &self,
        id: Uuid,
        action: JobAction,
        actor: &str,
    ) -> Result<(), RepositoryError> {
        let sql = match action {
            JobAction::Submit => {
                "UPDATE service_jobs SET submitted_by = $2, submitted_at = now() WHERE id = CAST($1 AS uuid)"
            }
            JobAction::Verify => {
                "UPDATE service_jobs SET verified_by = $2, verified_at = now() WHERE id = CAST($1 AS uuid)"
            }
            JobAction::Approve => {
                "UPDATE service_jobs SET approved_by = $2, approved_at = now() WHERE id = CAST($1 AS uuid)"
            }
            JobAction::Complete => {
                "UPDATE service_jobs SET completed_by = $2, completed_at = now() WHERE id = CAST($1 AS uuid)"
            }
            JobAction::Return => {
                "UPDATE service_jobs SET submitted_by = NULL, submitted_at = NULL WHERE id = CAST($1 AS uuid)"
            }
            JobAction::Cancel => {
                "UPDATE service_jobs SET updated_at = now() WHERE id = CAST($1 AS uuid)"
            }
        };
        self.exec(sql, vec![st(id.to_string()), st(actor)]).await?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn add_history(
        &self,
        job_id: Uuid,
        from: Option<&str>,
        to: Option<&str>,
        action: &str,
        by: &str,
        reason: Option<&str>,
    ) -> Result<(), RepositoryError> {
        self.exec(
            r#"
            INSERT INTO service_job_history (job_id, from_status, to_status, action, by_user, reason)
            VALUES (CAST($1 AS uuid), $2, $3, $4, $5, $6)
            "#,
            vec![
                st(job_id.to_string()),
                ost(from.map(|v| v.to_string())),
                ost(to.map(|v| v.to_string())),
                st(action),
                st(by),
                ost(reason.map(|v| v.to_string())),
            ],
        )
        .await?;
        Ok(())
    }

    pub async fn list_jobs(&self, query: &JobListQuery) -> Result<PaginatedJobs, RepositoryError> {
        let page = query.page.unwrap_or(1).max(1);
        let page_size = query.page_size.unwrap_or(20).clamp(1, 200);
        let offset = (page - 1) * page_size;

        let mut filters: Vec<String> = Vec::new();
        let mut values: Vec<Value> = Vec::new();

        if let Some(status) = query.status.as_deref().filter(|s| !s.is_empty()) {
            values.push(st(status));
            filters.push(format!("j.status = ${}", values.len()));
        }
        if let Some(group_id) = query.group_id {
            values.push(st(group_id.to_string()));
            filters.push(format!("j.group_id = CAST(${} AS uuid)", values.len()));
        }
        if let Some(vessel_id) = query.vessel_id {
            values.push(st(vessel_id.to_string()));
            filters.push(format!("j.vessel_id = CAST(${} AS uuid)", values.len()));
        }
        if let Some(project_id) = query.project_id {
            values.push(st(project_id.to_string()));
            filters.push(format!("j.project_id = CAST(${} AS uuid)", values.len()));
        }
        if !query.include_plans.unwrap_or(true) {
            filters.push("j.status <> 'planned'".to_string());
        }
        if let Some(q) = query.q.as_deref().filter(|q| !q.trim().is_empty()) {
            values.push(st(format!("%{}%", q.trim())));
            let idx = values.len();
            filters.push(format!(
                "(COALESCE(j.job_no,'') ILIKE ${idx} OR COALESCE(j.plan_no,'') ILIKE ${idx} \
                 OR COALESCE(j.description,'') ILIKE ${idx} OR v.name ILIKE ${idx} \
                 OR p.code ILIKE ${idx} OR g.name ILIKE ${idx})"
            ));
        }

        let where_sql = if filters.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", filters.join(" AND "))
        };

        let total_row = self
            .one(
                &format!(
                    "SELECT COUNT(*) AS n FROM service_jobs j
                     JOIN vessels v ON v.id = j.vessel_id
                     JOIN projects p ON p.id = j.project_id
                     JOIN service_groups g ON g.id = j.group_id{where_sql}"
                ),
                values.clone(),
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("count".to_string()))?;
        let total = i64v(&total_row, "n");

        values.push(Value::from(page_size));
        let limit_idx = values.len();
        values.push(Value::from(offset));
        let offset_idx = values.len();

        let job_projection = JOB_PROJECTION;
        let sql = format!(
            r#"
            SELECT {job_projection}
            FROM service_jobs j
            JOIN vessels v ON v.id = j.vessel_id
            JOIN projects p ON p.id = j.project_id
            JOIN service_groups g ON g.id = j.group_id
            {where_sql}
            ORDER BY COALESCE(j.due_date, j.created_at::date) DESC, j.created_at DESC
            LIMIT ${limit_idx} OFFSET ${offset_idx}
            "#
        );

        let data = self
            .all(&sql, values)
            .await?
            .iter()
            .map(job_summary_from)
            .collect();

        Ok(PaginatedJobs {
            data,
            total,
            page,
            page_size,
            total_pages: ((total as f64) / (page_size as f64)).ceil() as i64,
        })
    }

    pub async fn stats(
        &self,
        group_id: Option<Uuid>,
        vessel_id: Option<Uuid>,
    ) -> Result<StatsView, RepositoryError> {
        let mut values: Vec<Value> = Vec::new();
        let mut filters: Vec<String> = Vec::new();
        if let Some(group_id) = group_id {
            values.push(st(group_id.to_string()));
            filters.push(format!("group_id = CAST(${} AS uuid)", values.len()));
        }
        if let Some(vessel_id) = vessel_id {
            values.push(st(vessel_id.to_string()));
            filters.push(format!("vessel_id = CAST(${} AS uuid)", values.len()));
        }
        let where_sql = if filters.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", filters.join(" AND "))
        };

        let row = self
            .one(
                &format!(
                    r#"
                    SELECT
                        COUNT(*) FILTER (WHERE status <> 'cancel')                     AS all_jobs,
                        COUNT(*) FILTER (WHERE status = 'planned')                      AS planned,
                        COUNT(*) FILTER (WHERE status = 'created')                      AS created,
                        COUNT(*) FILTER (WHERE status = 'verify')                       AS verify,
                        COUNT(*) FILTER (WHERE status = 'approve')                      AS approve,
                        COUNT(*) FILTER (WHERE status = 'wait')                         AS wait,
                        COUNT(*) FILTER (WHERE status = 'completed')                    AS completed,
                        COUNT(*) FILTER (WHERE status = 'cancel')                       AS cancel
                    FROM service_jobs{where_sql}
                    "#
                ),
                values,
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("stats".to_string()))?;

        Ok(StatsView {
            all: i64v(&row, "all_jobs"),
            planned: i64v(&row, "planned"),
            created: i64v(&row, "created"),
            verify: i64v(&row, "verify"),
            approve: i64v(&row, "approve"),
            wait: i64v(&row, "wait"),
            completed: i64v(&row, "completed"),
            cancel: i64v(&row, "cancel"),
        })
    }

    pub async fn calendar(
        &self,
        query: &CalendarQuery,
    ) -> Result<Vec<CalendarEventView>, RepositoryError> {
        let mut values: Vec<Value> = Vec::new();
        let mut filters: Vec<String> = vec!["j.due_date IS NOT NULL".to_string()];

        if let Some(from) = query.from {
            values.push(ds(Some(from)));
            filters.push(format!("j.due_date >= CAST(${} AS date)", values.len()));
        }
        if let Some(to) = query.to {
            values.push(ds(Some(to)));
            filters.push(format!("j.due_date <= CAST(${} AS date)", values.len()));
        }
        if let Some(group_id) = query.group_id {
            values.push(st(group_id.to_string()));
            filters.push(format!("j.group_id = CAST(${} AS uuid)", values.len()));
        }
        if let Some(vessel_id) = query.vessel_id {
            values.push(st(vessel_id.to_string()));
            filters.push(format!("j.vessel_id = CAST(${} AS uuid)", values.len()));
        }
        filters.push("j.status <> 'cancel'".to_string());

        let sql = format!(
            r#"
            SELECT j.id::text, j.job_no, j.plan_no, j.status, j.work_type, j.description,
                   to_char(j.due_date,'YYYY-MM-DD') AS due_date,
                   to_char(j.end_date,'YYYY-MM-DD') AS end_date,
                   j.vessel_id::text, v.name AS vessel_name, p.code AS project_code,
                   g.name AS group_name,
                   (SELECT COUNT(*) FROM service_job_attachments a WHERE a.job_id = j.id) AS attachment_count
            FROM service_jobs j
            JOIN vessels v ON v.id = j.vessel_id
            JOIN projects p ON p.id = j.project_id
            JOIN service_groups g ON g.id = j.group_id
            WHERE {}
            ORDER BY j.due_date ASC
            "#,
            filters.join(" AND ")
        );

        Ok(self
            .all(&sql, values)
            .await?
            .iter()
            .map(|row| CalendarEventView {
                id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
                job_no: os(row, "job_no"),
                plan_no: os(row, "plan_no"),
                is_plan: s(row, "status") == "planned",
                status: s(row, "status"),
                work_type: s(row, "work_type"),
                due_date: date(row, "due_date"),
                end_date: date(row, "end_date"),
                vessel_id: Uuid::parse_str(&s(row, "vessel_id")).unwrap_or_default(),
                vessel_name: s(row, "vessel_name"),
                project_code: s(row, "project_code"),
                group_name: s(row, "group_name"),
                description: os(row, "description"),
                attachment_count: i64v(row, "attachment_count"),
            })
            .collect())
    }

    pub async fn jobs_of_project(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<JobSummaryView>, RepositoryError> {
        let job_projection = JOB_PROJECTION;
        let sql = format!(
            r#"
            SELECT {job_projection}
            FROM service_jobs j
            JOIN vessels v ON v.id = j.vessel_id
            JOIN projects p ON p.id = j.project_id
            JOIN service_groups g ON g.id = j.group_id
            WHERE j.project_id = CAST($1 AS uuid)
            ORDER BY COALESCE(j.due_date, j.created_at::date) DESC
            "#
        );
        Ok(self
            .all(&sql, vec![st(project_id.to_string())])
            .await?
            .iter()
            .map(job_summary_from)
            .collect())
    }

    pub async fn job_detail(&self, id: Uuid) -> Result<Option<JobDetailView>, RepositoryError> {
        let job_projection = JOB_PROJECTION;
        let ts_fmt = TS_FMT;
        let Some(row) = self
            .one(
                &format!(
                    r#"
                    SELECT {job_projection}, j.remark,
                           j.group_id::text AS group_id, g.code AS group_code,
                           j.project_id::text AS project_id, j.created_by,
                           to_char(j.created_at, '{ts_fmt}') AS created_at,
                           to_char(j.updated_at, '{ts_fmt}') AS updated_at,
                           to_char(j.eta, '{ts_fmt}') AS eta,
                           to_char(j.etd, '{ts_fmt}') AS etd,
                           j.port_name, j.port_province, v.voip_no,
                           to_char(j.recurrence_until,'YYYY-MM-DD') AS recurrence_until,
                           j.recurrence_parent_id::text AS recurrence_parent_id,
                           j.contact_id::text AS contact_id,
                           c.name AS contact_name, c.tel AS contact_tel,
                           c.email AS contact_email, c.is_primary AS contact_primary
                    FROM service_jobs j
                    JOIN vessels v ON v.id = j.vessel_id
                    JOIN projects p ON p.id = j.project_id
                    JOIN service_groups g ON g.id = j.group_id
                    LEFT JOIN vessel_contacts c ON c.id = j.contact_id
                    WHERE j.id = CAST($1 AS uuid)
                    "#
                ),
                vec![st(id.to_string())],
            )
            .await?
        else {
            return Ok(None);
        };

        let summary = job_summary_from(&row);

        let products = self
            .all(
                "SELECT product_code FROM service_job_products WHERE job_id = CAST($1 AS uuid)
                 ORDER BY product_code",
                vec![st(id.to_string())],
            )
            .await?
            .iter()
            .map(|r| s(r, "product_code"))
            .collect();

        let equipment = self
            .all(
                r#"
                SELECT id::text, sku_id::text AS sku_id, code, name, serial_number,
                       to_char(quantity, 'FM999999990.0000') AS quantity, action, note
                FROM service_job_equipment WHERE job_id = CAST($1 AS uuid) ORDER BY created_at
                "#,
                vec![st(id.to_string())],
            )
            .await?
            .iter()
            .map(|r| EquipmentView {
                id: Uuid::parse_str(&s(r, "id")).unwrap_or_default(),
                sku_id: Uuid::parse_str(&s(r, "sku_id")).ok(),
                code: os(r, "code"),
                name: s(r, "name"),
                serial_number: os(r, "serial_number"),
                quantity: f64v(r, "quantity"),
                action: s(r, "action"),
                note: os(r, "note"),
            })
            .collect();

        let assignments = self
            .all(
                "SELECT id::text, employee_id::text AS employee_id, member_name, role
                 FROM service_job_assignments WHERE job_id = CAST($1 AS uuid) ORDER BY created_at",
                vec![st(id.to_string())],
            )
            .await?
            .iter()
            .map(|r| AssignmentView {
                id: Uuid::parse_str(&s(r, "id")).unwrap_or_default(),
                employee_id: Uuid::parse_str(&s(r, "employee_id")).ok(),
                member_name: os(r, "member_name"),
                role: s(r, "role"),
            })
            .collect();

        let documents = self
            .all(
                "SELECT id::text, kind, number FROM service_job_documents
                 WHERE job_id = CAST($1 AS uuid) ORDER BY created_at",
                vec![st(id.to_string())],
            )
            .await?
            .iter()
            .map(|r| DocumentView {
                id: Uuid::parse_str(&s(r, "id")).unwrap_or_default(),
                kind: s(r, "kind"),
                number: s(r, "number"),
            })
            .collect();

        let attachments = self.list_attachments(id).await?;

        let waivers = self
            .all(
                r#"
                SELECT id::text, rule, reason, approved_by,
                       to_char(approved_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS approved_at
                FROM service_job_waivers WHERE job_id = CAST($1 AS uuid) ORDER BY approved_at DESC
                "#,
                vec![st(id.to_string())],
            )
            .await?
            .iter()
            .map(|r| WaiverView {
                id: Uuid::parse_str(&s(r, "id")).unwrap_or_default(),
                rule: s(r, "rule"),
                reason: s(r, "reason"),
                approved_by: s(r, "approved_by"),
                approved_at: ts(r, "approved_at"),
            })
            .collect();

        let history = self
            .all(
                r#"
                SELECT id::text, from_status, to_status, action, by_user, reason,
                       to_char(created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
                FROM service_job_history WHERE job_id = CAST($1 AS uuid)
                ORDER BY created_at DESC
                "#,
                vec![st(id.to_string())],
            )
            .await?
            .iter()
            .map(|r| HistoryView {
                id: Uuid::parse_str(&s(r, "id")).unwrap_or_default(),
                from_status: os(r, "from_status"),
                to_status: os(r, "to_status"),
                action: s(r, "action"),
                by_user: s(r, "by_user"),
                reason: os(r, "reason"),
                created_at: ts(r, "created_at"),
            })
            .collect();

        // F2/F3 — รายงานผล + วัสดุที่เบิก (อ่านจากตารางของตัวเอง / ledger ของ inventory)
        let report = self.get_report(id).await?;
        let materials = self.job_materials(id, summary.job_no.as_deref()).await?;

        Ok(Some(JobDetailView {
            summary,
            remark: os(&row, "remark"),
            port_name: os(&row, "port_name"),
            port_province: os(&row, "port_province"),
            recurrence_until: date(&row, "recurrence_until"),
            recurrence_parent_id: Uuid::parse_str(&s(&row, "recurrence_parent_id")).ok(),
            contact: Uuid::parse_str(&s(&row, "contact_id"))
                .ok()
                .map(|contact_id| ContactView {
                    id: contact_id,
                    vessel_id: Uuid::parse_str(&s(&row, "vessel_id")).unwrap_or_default(),
                    name: s(&row, "contact_name"),
                    tel: os(&row, "contact_tel"),
                    email: os(&row, "contact_email"),
                    is_primary: boolv(&row, "contact_primary"),
                }),
            vessel_voip_no: os(&row, "voip_no"),
            eta: opt_ts(&row, "eta"),
            etd: opt_ts(&row, "etd"),
            created_by: s(&row, "created_by"),
            created_at: ts(&row, "created_at"),
            updated_at: ts(&row, "updated_at"),
            group_id: Uuid::parse_str(&s(&row, "group_id")).unwrap_or_default(),
            group_code: s(&row, "group_code"),
            project_id: Uuid::parse_str(&s(&row, "project_id")).unwrap_or_default(),
            products,
            equipment,
            assignments,
            documents,
            attachments,
            waivers,
            history,
            report,
            materials,
        }))
    }

    // ----------------------------------------------------------- attachments
    pub async fn count_attachments(&self, job_id: Uuid) -> Result<i64, RepositoryError> {
        let row = self
            .one(
                "SELECT COUNT(*) AS n FROM service_job_attachments WHERE job_id = CAST($1 AS uuid)",
                vec![st(job_id.to_string())],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("count".to_string()))?;
        Ok(i64v(&row, "n"))
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_attachment(
        &self,
        job_id: Uuid,
        kind: &str,
        file_name: &str,
        file_path: &str,
        mime_type: Option<&str>,
        size_bytes: i64,
        uploaded_by: &str,
    ) -> Result<AttachmentView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_job_attachments
                    (job_id, kind, file_name, file_path, mime_type, size_bytes, uploaded_by)
                VALUES (CAST($1 AS uuid), $2, $3, $4, $5, $6, $7)
                RETURNING id::text, job_id::text, kind, file_name, mime_type, size_bytes,
                          uploaded_by, to_char(created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
                "#,
                vec![
                    st(job_id.to_string()),
                    st(kind),
                    st(file_name),
                    st(file_path),
                    ost(mime_type.map(|v| v.to_string())),
                    Value::from(size_bytes),
                    st(uploaded_by),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("service_job_attachments".to_string()))?;
        Ok(attachment_from(&row))
    }

    pub async fn list_attachments(
        &self,
        job_id: Uuid,
    ) -> Result<Vec<AttachmentView>, RepositoryError> {
        Ok(self
            .all(
                r#"
                SELECT id::text, job_id::text, kind, file_name, mime_type, size_bytes,
                       uploaded_by, to_char(created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
                FROM service_job_attachments WHERE job_id = CAST($1 AS uuid)
                ORDER BY created_at DESC
                "#,
                vec![st(job_id.to_string())],
            )
            .await?
            .iter()
            .map(attachment_from)
            .collect())
    }

    /// (file_path, mime_type, file_name)
    pub async fn find_attachment(
        &self,
        job_id: Uuid,
        attachment_id: Uuid,
    ) -> Result<Option<(String, Option<String>, String)>, RepositoryError> {
        Ok(self
            .one(
                "SELECT file_path, mime_type, file_name FROM service_job_attachments
                 WHERE id = CAST($1 AS uuid) AND job_id = CAST($2 AS uuid)",
                vec![st(attachment_id.to_string()), st(job_id.to_string())],
            )
            .await?
            .map(|row| {
                (
                    s(&row, "file_path"),
                    os(&row, "mime_type"),
                    s(&row, "file_name"),
                )
            }))
    }

    pub async fn delete_attachment(
        &self,
        job_id: Uuid,
        attachment_id: Uuid,
    ) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM service_job_attachments
                 WHERE id = CAST($1 AS uuid) AND job_id = CAST($2 AS uuid)",
                vec![st(attachment_id.to_string()), st(job_id.to_string())],
            )
            .await?;
        Ok(affected > 0)
    }

    // --------------------------------------------------------------- waivers
    pub async fn insert_waiver(
        &self,
        job_id: Uuid,
        rule: &str,
        reason: &str,
        approved_by: &str,
    ) -> Result<WaiverView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_job_waivers (job_id, rule, reason, approved_by)
                VALUES (CAST($1 AS uuid), $2, $3, $4)
                RETURNING id::text, rule, reason, approved_by,
                          to_char(approved_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS approved_at
                "#,
                vec![
                    st(job_id.to_string()),
                    st(rule),
                    st(reason),
                    st(approved_by),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("service_job_waivers".to_string()))?;
        Ok(WaiverView {
            id: Uuid::parse_str(&s(&row, "id")).unwrap_or_default(),
            rule: s(&row, "rule"),
            reason: s(&row, "reason"),
            approved_by: s(&row, "approved_by"),
            approved_at: ts(&row, "approved_at"),
        })
    }

    pub async fn has_waiver(&self, job_id: Uuid, rule: &str) -> Result<bool, RepositoryError> {
        let row = self
            .one(
                "SELECT COUNT(*) AS n FROM service_job_waivers
                 WHERE job_id = CAST($1 AS uuid) AND rule = $2",
                vec![st(job_id.to_string()), st(rule)],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("count".to_string()))?;
        Ok(i64v(&row, "n") > 0)
    }

    // ----------------------------------------------------------- suspensions
    pub async fn insert_suspension(
        &self,
        vessel_id: Uuid,
        cmd: &CreateSuspensionCommand,
        created_by: &str,
    ) -> Result<SuspensionView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO vessel_suspensions (vessel_id, from_date, to_date, reason, created_by)
                VALUES (CAST($1 AS uuid), CAST($2 AS date), CAST($3 AS date), $4, $5)
                RETURNING id::text, vessel_id::text,
                          to_char(from_date,'YYYY-MM-DD') AS from_date,
                          to_char(to_date,'YYYY-MM-DD') AS to_date,
                          reason, status, created_by,
                          CASE
                            WHEN status = 'cancelled' THEN 'cancelled'
                            WHEN from_date > CURRENT_DATE THEN 'scheduled'
                            WHEN to_date IS NOT NULL AND to_date < CURRENT_DATE THEN 'ended'
                            ELSE 'active'
                          END AS effective_status
                "#,
                vec![
                    st(vessel_id.to_string()),
                    ds(Some(cmd.from_date)),
                    ds(cmd.to_date),
                    st(cmd.reason.trim()),
                    st(created_by),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("vessel_suspensions".to_string()))?;
        Ok(suspension_from(&row))
    }

    pub async fn list_suspensions(
        &self,
        vessel_id: Uuid,
    ) -> Result<Vec<SuspensionView>, RepositoryError> {
        Ok(self
            .all(
                r#"
                SELECT id::text, vessel_id::text,
                       to_char(from_date,'YYYY-MM-DD') AS from_date,
                       to_char(to_date,'YYYY-MM-DD') AS to_date,
                       reason, status, created_by,
                       CASE
                         WHEN status = 'cancelled' THEN 'cancelled'
                         WHEN from_date > CURRENT_DATE THEN 'scheduled'
                         WHEN to_date IS NOT NULL AND to_date < CURRENT_DATE THEN 'ended'
                         ELSE 'active'
                       END AS effective_status
                FROM vessel_suspensions WHERE vessel_id = CAST($1 AS uuid)
                ORDER BY from_date DESC
                "#,
                vec![st(vessel_id.to_string())],
            )
            .await?
            .iter()
            .map(suspension_from)
            .collect())
    }

    pub async fn current_suspension(
        &self,
        vessel_id: Uuid,
    ) -> Result<Option<SuspensionView>, RepositoryError> {
        Ok(self
            .one(
                r#"
                SELECT id::text, vessel_id::text,
                       to_char(from_date,'YYYY-MM-DD') AS from_date,
                       to_char(to_date,'YYYY-MM-DD') AS to_date,
                       reason, status, created_by,
                       CASE
                         WHEN from_date > CURRENT_DATE THEN 'scheduled'
                         WHEN to_date IS NOT NULL AND to_date < CURRENT_DATE THEN 'ended'
                         ELSE 'active'
                       END AS effective_status
                FROM vessel_suspensions
                WHERE vessel_id = CAST($1 AS uuid)
                  AND status IN ('scheduled','active')
                ORDER BY from_date ASC LIMIT 1
                "#,
                vec![st(vessel_id.to_string())],
            )
            .await?
            .map(|row| suspension_from(&row)))
    }

    /// ช่วงระงับที่ทับกับ [from, to] (ใช้ตอนสร้าง/เลื่อนงาน)
    pub async fn overlapping_suspension(
        &self,
        vessel_id: Uuid,
        from: Option<NaiveDate>,
        to: Option<NaiveDate>,
    ) -> Result<Option<SuspensionView>, RepositoryError> {
        let (Some(from), to) = (from, to) else {
            return Ok(None);
        };
        let to = to.unwrap_or(from);
        Ok(self
            .one(
                r#"
                SELECT id::text, vessel_id::text,
                       to_char(from_date,'YYYY-MM-DD') AS from_date,
                       to_char(to_date,'YYYY-MM-DD') AS to_date,
                       reason, status, created_by,
                       CASE
                         WHEN from_date > CURRENT_DATE THEN 'scheduled'
                         WHEN to_date IS NOT NULL AND to_date < CURRENT_DATE THEN 'ended'
                         ELSE 'active'
                       END AS effective_status
                FROM vessel_suspensions
                WHERE vessel_id = CAST($1 AS uuid)
                  AND status IN ('scheduled','active')
                  AND from_date <= CAST($3 AS date)
                  AND (to_date IS NULL OR to_date >= CAST($2 AS date))
                ORDER BY from_date ASC LIMIT 1
                "#,
                vec![st(vessel_id.to_string()), ds(Some(from)), ds(Some(to))],
            )
            .await?
            .map(|row| suspension_from(&row)))
    }

    pub async fn end_suspension(
        &self,
        suspension_id: Uuid,
        end_date: Option<NaiveDate>,
        by: &str,
    ) -> Result<Option<SuspensionView>, RepositoryError> {
        let row = self
            .one(
                r#"
                UPDATE vessel_suspensions
                SET to_date = COALESCE(CAST($2 AS date), CURRENT_DATE),
                    status = 'ended',
                    ended_by = $3,
                    ended_at = now()
                WHERE id = CAST($1 AS uuid) AND status IN ('scheduled','active')
                RETURNING id
                "#,
                vec![st(suspension_id.to_string()), ds(end_date), st(by)],
            )
            .await?;
        if row.is_none() {
            return Ok(None);
        }
        self.exec(
            "INSERT INTO vessel_suspension_events (suspension_id, event, by_user)
             VALUES (CAST($1 AS uuid), 'ended', $2)",
            vec![st(suspension_id.to_string()), st(by)],
        )
        .await?;
        Ok(self
            .one(
                r#"
                SELECT id::text, vessel_id::text,
                       to_char(from_date,'YYYY-MM-DD') AS from_date,
                       to_char(to_date,'YYYY-MM-DD') AS to_date,
                       reason, status, created_by, 'ended' AS effective_status
                FROM vessel_suspensions WHERE id = CAST($1 AS uuid)
                "#,
                vec![st(suspension_id.to_string())],
            )
            .await?
            .map(|row| suspension_from(&row)))
    }

    pub async fn cancel_suspension(
        &self,
        suspension_id: Uuid,
        by: &str,
    ) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                r#"
                UPDATE vessel_suspensions
                SET status = 'cancelled', ended_by = $2, ended_at = now()
                WHERE id = CAST($1 AS uuid) AND status IN ('scheduled','active')
                "#,
                vec![st(suspension_id.to_string()), st(by)],
            )
            .await?;
        if affected > 0 {
            self.exec(
                "INSERT INTO vessel_suspension_events (suspension_id, event, by_user)
                 VALUES (CAST($1 AS uuid), 'cancelled', $2)",
                vec![st(suspension_id.to_string()), st(by)],
            )
            .await?;
        }
        Ok(affected > 0)
    }

    /// scheduler: scheduled → active, active → ended (idempotent)
    pub async fn run_suspension_scheduler(&self) -> Result<(u64, u64), RepositoryError> {
        let started = self
            .exec(
                r#"
                WITH due AS (
                    UPDATE vessel_suspensions
                    SET status = 'active'
                    WHERE status = 'scheduled' AND from_date <= CURRENT_DATE
                    RETURNING id
                )
                INSERT INTO vessel_suspension_events (suspension_id, event, by_user)
                SELECT id, 'started', 'scheduler' FROM due
                "#,
                vec![],
            )
            .await?;

        let ended = self
            .exec(
                r#"
                WITH due AS (
                    UPDATE vessel_suspensions
                    SET status = 'ended'
                    WHERE status = 'active'
                      AND to_date IS NOT NULL
                      AND to_date < CURRENT_DATE
                    RETURNING id
                )
                INSERT INTO vessel_suspension_events (suspension_id, event, by_user)
                SELECT id, 'ended', 'scheduler' FROM due
                "#,
                vec![],
            )
            .await?;

        Ok((started, ended))
    }

    /// เปิด connection ให้ application layer ใช้ integration ข้ามโมดูล (inventory)
    pub fn connection(&self) -> &DatabaseConnection {
        &self.db
    }

    // =============================================================== reports
    pub async fn list_report_templates(&self) -> Result<Vec<ReportTemplate>, RepositoryError> {
        Ok(self
            .all(
                r#"
                SELECT key, name, product, header_fields::text AS header_fields,
                       sections::text AS sections
                FROM service_report_templates
                WHERE is_active
                ORDER BY key
                "#,
                vec![],
            )
            .await?
            .iter()
            .map(template_from)
            .collect())
    }

    pub async fn get_report_template(
        &self,
        key: &str,
    ) -> Result<Option<ReportTemplate>, RepositoryError> {
        Ok(self
            .one(
                r#"
                SELECT key, name, product, header_fields::text AS header_fields,
                       sections::text AS sections
                FROM service_report_templates
                WHERE key = $1 AND is_active
                "#,
                vec![st(key)],
            )
            .await?
            .as_ref()
            .map(template_from))
    }

    pub async fn get_report(&self, job_id: Uuid) -> Result<Option<ReportView>, RepositoryError> {
        Ok(self
            .one(
                &format!(
                    "SELECT {REPORT_PROJECTION} FROM service_job_reports WHERE job_id = CAST($1 AS uuid)"
                ),
                vec![st(job_id.to_string())],
            )
            .await?
            .as_ref()
            .map(report_from))
    }

    /// สร้าง/แก้ไขรายงาน (ยังไม่เปลี่ยนสถานะ) — 1 งานมีได้ 1 รายงาน
    pub async fn upsert_report(
        &self,
        job_id: Uuid,
        template_key: &str,
        header: &BTreeMap<String, String>,
        answers: &BTreeMap<String, String>,
        customer_remark: Option<&str>,
        customer_comment: Option<&str>,
        actor: &str,
    ) -> Result<ReportView, RepositoryError> {
        let header_json = serde_json::to_string(header).unwrap_or_else(|_| "{}".to_string());
        let answers_json = serde_json::to_string(answers).unwrap_or_else(|_| "{}".to_string());
        let row = self
            .one(
                &format!(
                    r#"
                    INSERT INTO service_job_reports
                        (job_id, template_key, header, answers, customer_remark,
                         customer_comment, created_by)
                    VALUES (CAST($1 AS uuid), $2, CAST($3 AS jsonb), CAST($4 AS jsonb), $5, $6, $7)
                    ON CONFLICT (job_id) DO UPDATE
                    SET template_key = EXCLUDED.template_key,
                        header = EXCLUDED.header,
                        answers = EXCLUDED.answers,
                        customer_remark = EXCLUDED.customer_remark,
                        customer_comment = EXCLUDED.customer_comment,
                        updated_at = CURRENT_TIMESTAMP
                    WHERE service_job_reports.status = 'draft'
                    RETURNING {REPORT_PROJECTION}
                    "#
                ),
                vec![
                    st(job_id.to_string()),
                    st(template_key),
                    st(header_json),
                    st(answers_json),
                    ost(customer_remark.map(|v| v.to_string())),
                    ost(customer_comment.map(|v| v.to_string())),
                    st(actor),
                ],
            )
            .await?
            .ok_or_else(|| {
                RepositoryError::Duplicate(
                    "รายงานผลถูกส่งแล้ว (status=submitted) แก้ไขไม่ได้".to_string(),
                )
            })?;
        Ok(report_from(&row))
    }

    /// ปิดรายงาน (draft → submitted) พร้อมชื่อผู้รับงานฝั่งลูกค้า
    pub async fn submit_report(
        &self,
        job_id: Uuid,
        signed_by: Option<&str>,
        actor: &str,
    ) -> Result<Option<ReportView>, RepositoryError> {
        Ok(self
            .one(
                &format!(
                    r#"
                    UPDATE service_job_reports
                    SET status = 'submitted', signed_by = $2, submitted_by = $3,
                        submitted_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP
                    WHERE job_id = CAST($1 AS uuid) AND status = 'draft'
                    RETURNING {REPORT_PROJECTION}
                    "#
                ),
                vec![
                    st(job_id.to_string()),
                    ost(signed_by.map(|v| v.to_string())),
                    st(actor),
                ],
            )
            .await?
            .as_ref()
            .map(report_from))
    }

    /// งานนี้มี product ตัวนั้นหรือไม่ (ใช้เดาชนิดรายงานผล)
    pub async fn has_product(
        &self,
        job_id: Uuid,
        product_code: &str,
    ) -> Result<bool, RepositoryError> {
        Ok(self
            .one(
                "SELECT 1 AS found FROM service_job_products
                 WHERE job_id = CAST($1 AS uuid) AND lower(product_code) = lower($2)
                 LIMIT 1",
                vec![st(job_id.to_string()), st(product_code)],
            )
            .await?
            .is_some())
    }

    // ============================================================== equipment
    pub async fn insert_equipment(
        &self,
        job_id: Uuid,
        item: &EquipmentInput,
    ) -> Result<EquipmentView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_job_equipment
                    (job_id, sku_id, code, name, serial_number, quantity, action, note)
                VALUES (CAST($1 AS uuid), CAST($2 AS uuid), $3, $4, $5, $6, $7, $8)
                RETURNING id::text, sku_id::text AS sku_id, code, name, serial_number,
                          to_char(quantity, 'FM999999990.0000') AS quantity, action, note
                "#,
                vec![
                    st(job_id.to_string()),
                    ost(item.sku_id.map(|id| id.to_string())),
                    ost(item.code.clone()),
                    st(item.name.trim().to_string()),
                    ost(item.serial_number.clone()),
                    Value::from(item.quantity.unwrap_or(1.0)),
                    st(item.action.clone().unwrap_or_else(|| "install".to_string())),
                    ost(item.note.clone()),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("service_job_equipment".to_string()))?;
        Ok(equipment_from(&row))
    }

    pub async fn delete_equipment(
        &self,
        job_id: Uuid,
        equipment_id: Uuid,
    ) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM service_job_equipment
                 WHERE id = CAST($1 AS uuid) AND job_id = CAST($2 AS uuid)",
                vec![st(equipment_id.to_string()), st(job_id.to_string())],
            )
            .await?;
        Ok(affected > 0)
    }

    // ============================================================== documents
    pub async fn insert_document(
        &self,
        job_id: Uuid,
        kind: &str,
        number: &str,
    ) -> Result<DocumentView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_job_documents (job_id, kind, number)
                VALUES (CAST($1 AS uuid), $2, $3)
                RETURNING id::text, kind, number
                "#,
                vec![st(job_id.to_string()), st(kind), st(number)],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("service_job_documents".to_string()))?;
        Ok(DocumentView {
            id: Uuid::parse_str(&s(&row, "id")).unwrap_or_default(),
            kind: s(&row, "kind"),
            number: s(&row, "number"),
        })
    }

    pub async fn delete_document(
        &self,
        job_id: Uuid,
        document_id: Uuid,
    ) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM service_job_documents
                 WHERE id = CAST($1 AS uuid) AND job_id = CAST($2 AS uuid)",
                vec![st(document_id.to_string()), st(job_id.to_string())],
            )
            .await?;
        Ok(affected > 0)
    }

    // ======================================================= vessel equipment
    pub async fn list_vessel_equipment(
        &self,
        vessel_id: Uuid,
    ) -> Result<Vec<VesselEquipmentView>, RepositoryError> {
        Ok(self
            .all(
                r#"
                SELECT id::text, vessel_id::text AS vessel_id, job_id::text AS job_id,
                       sku_id::text AS sku_id,
                       code, name, serial_number,
                       to_char(quantity, 'FM999999990.0000') AS quantity,
                       status,
                       to_char(installed_at,'YYYY-MM-DD') AS installed_at,
                       to_char(removed_at,'YYYY-MM-DD') AS removed_at,
                       note
                FROM vessel_equipment
                WHERE vessel_id = CAST($1 AS uuid)
                ORDER BY status, name
                "#,
                vec![st(vessel_id.to_string())],
            )
            .await?
            .iter()
            .map(vessel_equipment_from)
            .collect())
    }

    /// ติดตั้ง/เปลี่ยนอุปกรณ์บนเรือ (upsert ด้วย serial ถ้ามี ไม่งั้น append)
    pub async fn register_vessel_equipment(
        &self,
        vessel_id: Uuid,
        job_id: Option<Uuid>,
        item: &EquipmentInput,
        installed_at: Option<NaiveDate>,
    ) -> Result<(), RepositoryError> {
        let serial = item
            .serial_number
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.to_string());

        if let Some(serial) = serial.as_deref() {
            let existing = self
                .one(
                    "SELECT id::text FROM vessel_equipment
                     WHERE vessel_id = CAST($1 AS uuid) AND serial_number = $2",
                    vec![st(vessel_id.to_string()), st(serial)],
                )
                .await?;
            if existing.is_some() {
                self.exec(
                    r#"
                    UPDATE vessel_equipment
                    SET job_id = CAST($2 AS uuid), sku_id = CAST($3 AS uuid),
                        code = $4, name = $5, quantity = $6,
                        status = 'installed', installed_at = CAST($7 AS date),
                        removed_at = NULL, updated_at = now()
                    WHERE vessel_id = CAST($1 AS uuid) AND serial_number = $8
                    "#,
                    vec![
                        st(vessel_id.to_string()),
                        ost(job_id.map(|id| id.to_string())),
                        ost(item.sku_id.map(|id| id.to_string())),
                        ost(item.code.clone()),
                        st(item.name.trim().to_string()),
                        Value::from(item.quantity.unwrap_or(1.0)),
                        ds(installed_at),
                        st(serial),
                    ],
                )
                .await?;
                return Ok(());
            }
        }

        self.exec(
            r#"
            INSERT INTO vessel_equipment
                (vessel_id, job_id, sku_id, code, name, serial_number, quantity, status,
                 installed_at, note)
            VALUES (CAST($1 AS uuid), CAST($2 AS uuid), CAST($3 AS uuid), $4, $5, $6, $7,
                    'installed', CAST($8 AS date), $9)
            "#,
            vec![
                st(vessel_id.to_string()),
                ost(job_id.map(|id| id.to_string())),
                ost(item.sku_id.map(|id| id.to_string())),
                ost(item.code.clone()),
                st(item.name.trim().to_string()),
                ost(serial),
                Value::from(item.quantity.unwrap_or(1.0)),
                ds(installed_at),
                ost(item.note.clone()),
            ],
        )
        .await?;
        Ok(())
    }

    /// ถอดอุปกรณ์ออกจากเรือ (ตาม serial ก่อน ถ้าไม่มี serial ใช้ชื่อ)
    pub async fn remove_vessel_equipment(
        &self,
        vessel_id: Uuid,
        item: &EquipmentInput,
        removed_at: Option<NaiveDate>,
    ) -> Result<(), RepositoryError> {
        let serial = item
            .serial_number
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.to_string());
        let (sql_pick, key) = match serial {
            Some(serial) => (
                "SELECT id::text FROM vessel_equipment
                 WHERE vessel_id = CAST($1 AS uuid) AND serial_number = $2 AND status = 'installed'
                 LIMIT 1",
                serial,
            ),
            None => (
                "SELECT id::text FROM vessel_equipment
                 WHERE vessel_id = CAST($1 AS uuid) AND name = $2 AND status = 'installed'
                 LIMIT 1",
                item.name.trim().to_string(),
            ),
        };
        let Some(row) = self
            .one(sql_pick, vec![st(vessel_id.to_string()), st(key)])
            .await?
        else {
            return Ok(());
        };
        self.exec(
            "UPDATE vessel_equipment
             SET status = 'removed', removed_at = CAST($2 AS date), updated_at = now()
             WHERE id = CAST($1 AS uuid)",
            vec![st(s(&row, "id")), ds(removed_at)],
        )
        .await?;
        Ok(())
    }

    pub async fn set_recurrence_parent(
        &self,
        child_id: Uuid,
        parent_id: Uuid,
    ) -> Result<(), RepositoryError> {
        self.exec(
            "UPDATE service_jobs SET recurrence_parent_id = CAST($2 AS uuid), updated_at = now()
             WHERE id = CAST($1 AS uuid)",
            vec![st(child_id.to_string()), st(parent_id.to_string())],
        )
        .await?;
        Ok(())
    }

    /// เอาเครื่องออกจากทะเบียนถาวร
    pub async fn delete_vessel_equipment(
        &self,
        vessel_id: Uuid,
        equipment_id: Uuid,
    ) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM vessel_equipment
                 WHERE id = CAST($1 AS uuid) AND vessel_id = CAST($2 AS uuid)",
                vec![st(equipment_id.to_string()), st(vessel_id.to_string())],
            )
            .await?;
        Ok(affected > 0)
    }

    // ============================================================ notify
    /// แจ้งเตือนผู้ใช้ที่มีสิทธิ์โมดูล `job_order` (ยกเว้นผู้ทำรายการ)
    /// ใช้ `recipient_user_id` (users) ไม่ใช่ `recipient_id` ที่ FK ไป employees
    pub async fn notify_stage(
        &self,
        job_id: Uuid,
        title: &str,
        message: &str,
        actor: &str,
    ) -> Result<u64, RepositoryError> {
        self.exec(
            r#"
                INSERT INTO notifications
                    (recipient_user_id, type, title, message, reference_type, reference_id)
                SELECT u.id, 'JOB_ORDER', $2, $3, 'SERVICE_JOB', CAST($1 AS uuid)
                FROM users u
                WHERE u.is_active
                  AND u.username <> $4
                  AND (u.role = 'admin' OR u.modules ? 'job_order')
                "#,
            vec![st(job_id.to_string()), st(title), st(message), st(actor)],
        )
        .await
    }

    pub async fn list_job_notifications(
        &self,
        recipient: &str,
        unread_only: bool,
        limit: i64,
    ) -> Result<JobNotificationList, RepositoryError> {
        let unread = self
            .all(
                r#"
                SELECT COUNT(*)::bigint AS unread
                FROM notifications n
                WHERE n.reference_type = 'SERVICE_JOB'
                  AND n.recipient_user_id = (SELECT id FROM users WHERE username = $1)
                  AND n.is_read = FALSE
                "#,
                vec![st(recipient)],
            )
            .await?
            .first()
            .map(|row| i64v(row, "unread"))
            .unwrap_or(0);

        let data = self
            .all(
                r#"
                SELECT n.id::text, n.title, n.message, n.reference_id::text AS reference_id,
                       n.is_read,
                       to_char(n.created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
                FROM notifications n
                WHERE n.reference_type = 'SERVICE_JOB'
                  AND n.recipient_user_id = (SELECT id FROM users WHERE username = $1)
                  AND ($2 = FALSE OR n.is_read = FALSE)
                ORDER BY n.created_at DESC
                LIMIT $3
                "#,
                vec![st(recipient), Value::from(unread_only), Value::from(limit)],
            )
            .await?
            .iter()
            .map(|row| JobNotificationView {
                id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
                title: s(row, "title"),
                message: s(row, "message"),
                reference_id: Uuid::parse_str(&s(row, "reference_id")).ok(),
                is_read: boolv(row, "is_read"),
                created_at: ts(row, "created_at"),
            })
            .collect();

        Ok(JobNotificationList { unread, data })
    }

    pub async fn mark_notification_read(
        &self,
        id: Uuid,
        recipient: &str,
    ) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                r#"
                UPDATE notifications n
                SET is_read = TRUE, read_at = now()
                WHERE n.id = CAST($1 AS uuid)
                  AND n.recipient_user_id = (SELECT id FROM users WHERE username = $2)
                "#,
                vec![st(id.to_string()), st(recipient)],
            )
            .await?;
        Ok(affected > 0)
    }

    // =============================================================== contacts
    pub async fn list_contacts(
        &self,
        vessel_id: Uuid,
    ) -> Result<Vec<ContactView>, RepositoryError> {
        Ok(self
            .all(
                r#"
                SELECT id::text, vessel_id::text AS vessel_id, name, tel, email, is_primary
                FROM vessel_contacts
                WHERE vessel_id = CAST($1 AS uuid)
                ORDER BY is_primary DESC, name
                "#,
                vec![st(vessel_id.to_string())],
            )
            .await?
            .iter()
            .map(contact_from)
            .collect())
    }

    pub async fn insert_contact(
        &self,
        vessel_id: Uuid,
        cmd: &CreateContactCommand,
    ) -> Result<ContactView, RepositoryError> {
        // is_primary มีได้คนเดียวต่อเรือ
        if cmd.is_primary {
            self.exec(
                "UPDATE vessel_contacts SET is_primary = FALSE
                 WHERE vessel_id = CAST($1 AS uuid)",
                vec![st(vessel_id.to_string())],
            )
            .await?;
        }
        let row = self
            .one(
                r#"
                INSERT INTO vessel_contacts (vessel_id, name, tel, email, is_primary)
                VALUES (CAST($1 AS uuid), $2, $3, $4, $5)
                RETURNING id::text, vessel_id::text AS vessel_id, name, tel, email, is_primary
                "#,
                vec![
                    st(vessel_id.to_string()),
                    st(cmd.name.trim().to_string()),
                    ost(cmd.tel.clone()),
                    ost(cmd.email.clone()),
                    Value::from(cmd.is_primary),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound("vessel_contacts".to_string()))?;
        Ok(contact_from(&row))
    }

    pub async fn delete_contact(
        &self,
        vessel_id: Uuid,
        contact_id: Uuid,
    ) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM vessel_contacts
                 WHERE id = CAST($1 AS uuid) AND vessel_id = CAST($2 AS uuid)",
                vec![st(contact_id.to_string()), st(vessel_id.to_string())],
            )
            .await?;
        Ok(affected > 0)
    }

    pub async fn get_contact(
        &self,
        contact_id: Uuid,
    ) -> Result<Option<ContactView>, RepositoryError> {
        Ok(self
            .one(
                r#"
                SELECT id::text, vessel_id::text AS vessel_id, name, tel, email, is_primary
                FROM vessel_contacts WHERE id = CAST($1 AS uuid)
                "#,
                vec![st(contact_id.to_string())],
            )
            .await?
            .as_ref()
            .map(contact_from))
    }

    // ============================================================= materials
    /// วัสดุที่เบิก/คืนของงานนี้ — อ่านจาก ledger ของ inventory (ไม่เก็บซ้ำ)
    pub async fn job_materials(
        &self,
        job_id: Uuid,
        job_no: Option<&str>,
    ) -> Result<JobMaterialsView, RepositoryError> {
        let rows = self
            .all(
                r#"
                SELECT t.id::text                AS id,
                       t.transaction_number,
                       t.transaction_type,
                       t.sku_id::text            AS sku_id,
                       s.sku_code,
                       s.name                    AS sku_name,
                       t.warehouse_id::text      AS warehouse_id,
                       w.code                    AS warehouse_code,
                       t.quantity::text          AS quantity,
                       t.unit_cost::text         AS unit_cost,
                       t.notes,
                       t.created_by,
                       to_char(t.created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
                FROM inventory_transactions t
                JOIN skus s       ON s.id = t.sku_id
                JOIN warehouses w ON w.id = t.warehouse_id
                WHERE t.reference_type = 'SERVICE_JOB'
                  AND t.reference_id = CAST($1 AS uuid)
                ORDER BY t.created_at, t.transaction_number
                "#,
                vec![st(job_id.to_string())],
            )
            .await?;

        let mut view = JobMaterialsView {
            job_id,
            job_no: job_no.map(|v| v.to_string()),
            ..Default::default()
        };

        for row in &rows {
            let quantity = f64v(row, "quantity");
            let unit_cost = os(row, "unit_cost").and_then(|value| value.parse::<f64>().ok());
            let movement = MaterialMovementView {
                transaction_id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
                transaction_number: s(row, "transaction_number"),
                transaction_type: s(row, "transaction_type"),
                sku_id: Uuid::parse_str(&s(row, "sku_id")).unwrap_or_default(),
                sku_code: s(row, "sku_code"),
                sku_name: s(row, "sku_name"),
                warehouse_id: Uuid::parse_str(&s(row, "warehouse_id")).unwrap_or_default(),
                warehouse_code: s(row, "warehouse_code"),
                quantity: quantity.abs(),
                unit_cost,
                cost: ServiceJob::material_line_cost(quantity, unit_cost),
                notes: os(row, "notes"),
                created_by: s(row, "created_by"),
                created_at: ts(row, "created_at"),
            };
            // ledger เก็บ "เบิก" เป็นค่าลบ และ "คืน" เป็นค่าบวก
            if quantity < 0.0 {
                view.issued_total += quantity.abs();
                view.issued_cost += movement.cost;
                view.issues.push(movement);
            } else {
                view.returned_total += quantity;
                view.returned_cost += movement.cost;
                view.returns.push(movement);
            }
        }

        view.net_total = view.issued_total - view.returned_total;
        view.net_cost = view.issued_cost - view.returned_cost;
        Ok(view)
    }

    // ======================================================== master data
    // จังหวัด / ท่าเรือ / ผลิตภัณฑ์ / ผู้ติดต่อ / ทะเบียน SN

    pub async fn list_provinces(
        &self,
        query: &MasterQuery,
    ) -> Result<Vec<ProvinceView>, RepositoryError> {
        let mut sql =
            String::from("SELECT id::text, code, name, region, is_active FROM service_provinces");
        let mut values: Vec<Value> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            values.push(st(format!("%{q}%")));
            let n = values.len();
            clauses.push(format!("(code ILIKE ${n} OR name ILIKE ${n})"));
        }
        if let Some(active) = query.is_active {
            values.push(Value::from(active));
            clauses.push(format!("is_active = ${}", values.len()));
        }
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        sql.push_str(" ORDER BY name ASC");
        Ok(self
            .all(&sql, values)
            .await?
            .iter()
            .map(province_from)
            .collect())
    }

    pub async fn insert_province(
        &self,
        cmd: &CreateProvinceCommand,
    ) -> Result<ProvinceView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_provinces (code, name, region)
                VALUES (UPPER($1), $2, $3)
                RETURNING id::text, code, name, region, is_active
                "#,
                vec![
                    st(cmd.code.trim()),
                    st(cmd.name.trim()),
                    ost(cmd.region.clone()),
                ],
            )
            .await
            .map_err(duplicate_to_conflict("province code"))?
            .ok_or_else(|| RepositoryError::NotFound("service_provinces".to_string()))?;
        Ok(province_from(&row))
    }

    pub async fn update_province(
        &self,
        id: Uuid,
        cmd: &UpdateProvinceCommand,
    ) -> Result<ProvinceView, RepositoryError> {
        let row = self
            .one(
                r#"
                UPDATE service_provinces SET
                    name       = COALESCE($2, name),
                    region     = COALESCE($3, region),
                    is_active  = COALESCE(CAST($4 AS boolean), is_active),
                    updated_at = now()
                WHERE id = CAST($1 AS uuid)
                RETURNING id::text, code, name, region, is_active
                "#,
                vec![
                    st(id.to_string()),
                    ost(cmd.name.clone()),
                    ost(cmd.region.clone()),
                    ost(cmd.is_active.map(|v| v.to_string())),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("province {id}")))?;
        Ok(province_from(&row))
    }

    pub async fn delete_province(&self, id: Uuid) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM service_provinces WHERE id = CAST($1 AS uuid)",
                vec![st(id.to_string())],
            )
            .await?;
        Ok(affected > 0)
    }

    pub async fn list_ports(&self, query: &MasterQuery) -> Result<Vec<PortView>, RepositoryError> {
        let mut sql = String::from(
            "SELECT id::text, code, name, province, country, note, is_active FROM service_ports",
        );
        let mut values: Vec<Value> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            values.push(st(format!("%{q}%")));
            let n = values.len();
            clauses.push(format!(
                "(code ILIKE ${n} OR name ILIKE ${n} OR province ILIKE ${n})"
            ));
        }
        if let Some(active) = query.is_active {
            values.push(Value::from(active));
            clauses.push(format!("is_active = ${}", values.len()));
        }
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        sql.push_str(" ORDER BY province ASC NULLS LAST, name ASC");
        Ok(self
            .all(&sql, values)
            .await?
            .iter()
            .map(port_from)
            .collect())
    }

    pub async fn insert_port(&self, cmd: &CreatePortCommand) -> Result<PortView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_ports (code, name, province, country, note)
                VALUES (UPPER($1), $2, $3, COALESCE($4, 'Thailand'), $5)
                RETURNING id::text, code, name, province, country, note, is_active
                "#,
                vec![
                    st(cmd.code.trim()),
                    st(cmd.name.trim()),
                    ost(cmd.province.clone()),
                    ost(cmd.country.clone()),
                    ost(cmd.note.clone()),
                ],
            )
            .await
            .map_err(duplicate_to_conflict("port code"))?
            .ok_or_else(|| RepositoryError::NotFound("service_ports".to_string()))?;
        Ok(port_from(&row))
    }

    pub async fn update_port(
        &self,
        id: Uuid,
        cmd: &UpdatePortCommand,
    ) -> Result<PortView, RepositoryError> {
        let row = self
            .one(
                r#"
                UPDATE service_ports SET
                    name       = COALESCE($2, name),
                    province   = COALESCE($3, province),
                    country    = COALESCE($4, country),
                    note       = COALESCE($5, note),
                    is_active  = COALESCE(CAST($6 AS boolean), is_active),
                    updated_at = now()
                WHERE id = CAST($1 AS uuid)
                RETURNING id::text, code, name, province, country, note, is_active
                "#,
                vec![
                    st(id.to_string()),
                    ost(cmd.name.clone()),
                    ost(cmd.province.clone()),
                    ost(cmd.country.clone()),
                    ost(cmd.note.clone()),
                    ost(cmd.is_active.map(|v| v.to_string())),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("port {id}")))?;
        Ok(port_from(&row))
    }

    pub async fn delete_port(&self, id: Uuid) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM service_ports WHERE id = CAST($1 AS uuid)",
                vec![st(id.to_string())],
            )
            .await?;
        Ok(affected > 0)
    }

    pub async fn list_products(
        &self,
        query: &MasterQuery,
    ) -> Result<Vec<ProductView>, RepositoryError> {
        let mut sql = String::from("SELECT code, name, category, is_active FROM service_products");
        let mut values: Vec<Value> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            values.push(st(format!("%{q}%")));
            let n = values.len();
            clauses.push(format!("(code ILIKE ${n} OR name ILIKE ${n})"));
        }
        if let Some(active) = query.is_active {
            values.push(Value::from(active));
            clauses.push(format!("is_active = ${}", values.len()));
        }
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        sql.push_str(" ORDER BY name ASC");
        Ok(self
            .all(&sql, values)
            .await?
            .iter()
            .map(product_from)
            .collect())
    }

    pub async fn insert_product(
        &self,
        cmd: &CreateProductCommand,
    ) -> Result<ProductView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO service_products (code, name, category)
                VALUES ($1, $2, $3)
                RETURNING code, name, category, is_active
                "#,
                vec![
                    st(cmd.code.trim()),
                    st(cmd.name.trim()),
                    ost(cmd.category.clone()),
                ],
            )
            .await
            .map_err(duplicate_to_conflict("product code"))?
            .ok_or_else(|| RepositoryError::NotFound("service_products".to_string()))?;
        Ok(product_from(&row))
    }

    pub async fn update_product(
        &self,
        code: &str,
        cmd: &UpdateProductCommand,
    ) -> Result<ProductView, RepositoryError> {
        let row = self
            .one(
                r#"
                UPDATE service_products SET
                    name       = COALESCE($2, name),
                    category   = COALESCE($3, category),
                    is_active  = COALESCE(CAST($4 AS boolean), is_active),
                    updated_at = now()
                WHERE code = $1
                RETURNING code, name, category, is_active
                "#,
                vec![
                    st(code),
                    ost(cmd.name.clone()),
                    ost(cmd.category.clone()),
                    ost(cmd.is_active.map(|v| v.to_string())),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("product {code}")))?;
        Ok(product_from(&row))
    }

    pub async fn delete_product(&self, code: &str) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM service_products WHERE code = $1",
                vec![st(code)],
            )
            .await?;
        Ok(affected > 0)
    }

    const SERIAL_PROJECTION: &'static str = r#"
        s.id::text AS id, s.sku_id::text AS sku_id, k.sku_code, k.name AS sku_name,
        s.serial_number,
        s.warehouse_id::text AS warehouse_id, w.code AS warehouse_code,
        s.vessel_id::text AS vessel_id, v.code AS vessel_code, v.name AS vessel_name,
        s.job_id::text AS job_id, j.job_no,
        s.status,
        to_char(s.installed_at, 'YYYY-MM-DD') AS installed_at,
        to_char(s.returned_at, 'YYYY-MM-DD') AS returned_at,
        to_char(s.expires_at, 'YYYY-MM-DD') AS expires_at,
        s.note
    "#;

    pub async fn list_serials(
        &self,
        query: &SerialQuery,
    ) -> Result<Vec<SerialView>, RepositoryError> {
        let mut sql = format!(
            "SELECT {} FROM sku_serials s
             JOIN skus k ON k.id = s.sku_id
             LEFT JOIN warehouses w ON w.id = s.warehouse_id
             LEFT JOIN vessels v ON v.id = s.vessel_id
             LEFT JOIN service_jobs j ON j.id = s.job_id",
            Self::SERIAL_PROJECTION
        );
        let mut values: Vec<Value> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            values.push(st(format!("%{q}%")));
            let n = values.len();
            clauses.push(format!(
                "(s.serial_number ILIKE ${n} OR k.sku_code ILIKE ${n} OR k.name ILIKE ${n})"
            ));
        }
        if let Some(sku_id) = query.sku_id {
            values.push(st(sku_id.to_string()));
            clauses.push(format!("s.sku_id = CAST(${} AS uuid)", values.len()));
        }
        if let Some(vessel_id) = query.vessel_id {
            values.push(st(vessel_id.to_string()));
            clauses.push(format!("s.vessel_id = CAST(${} AS uuid)", values.len()));
        }
        if let Some(status) = query.status.as_deref().filter(|s| !s.trim().is_empty()) {
            values.push(st(status.trim().to_string()));
            clauses.push(format!("s.status = ${}", values.len()));
        }
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        sql.push_str(" ORDER BY s.created_at DESC, k.sku_code ASC");
        Ok(self
            .all(&sql, values)
            .await?
            .iter()
            .map(serial_from)
            .collect())
    }

    pub async fn get_serial(&self, id: Uuid) -> Result<Option<SerialView>, RepositoryError> {
        Ok(self
            .one(
                &format!(
                    "SELECT {} FROM sku_serials s
                     JOIN skus k ON k.id = s.sku_id
                     LEFT JOIN warehouses w ON w.id = s.warehouse_id
                     LEFT JOIN vessels v ON v.id = s.vessel_id
                     LEFT JOIN service_jobs j ON j.id = s.job_id
                     WHERE s.id = CAST($1 AS uuid)",
                    Self::SERIAL_PROJECTION
                ),
                vec![st(id.to_string())],
            )
            .await?
            .as_ref()
            .map(serial_from))
    }

    pub async fn insert_serial(
        &self,
        cmd: &CreateSerialCommand,
    ) -> Result<SerialView, RepositoryError> {
        let row = self
            .one(
                r#"
                INSERT INTO sku_serials (sku_id, serial_number, warehouse_id, expires_at, note)
                VALUES (CAST($1 AS uuid), $2, CAST($3 AS uuid), CAST($4 AS date), $5)
                RETURNING id::text AS id
                "#,
                vec![
                    st(cmd.sku_id.to_string()),
                    st(cmd.serial_number.trim()),
                    ost(cmd.warehouse_id.map(|id| id.to_string())),
                    ds(cmd.expires_at),
                    ost(cmd.note.clone()),
                ],
            )
            .await
            .map_err(duplicate_to_conflict("serial number"))?
            .ok_or_else(|| RepositoryError::NotFound("sku_serials".to_string()))?;
        let id = Uuid::parse_str(&s(&row, "id")).unwrap_or_default();
        self.get_serial(id)
            .await?
            .ok_or_else(|| RepositoryError::NotFound("sku_serials".to_string()))
    }

    pub async fn update_serial(
        &self,
        id: Uuid,
        cmd: &UpdateSerialCommand,
    ) -> Result<SerialView, RepositoryError> {
        self.exec(
            r#"
            UPDATE sku_serials SET
                serial_number = COALESCE($2, serial_number),
                warehouse_id  = CAST(COALESCE($3, warehouse_id::text) AS uuid),
                expires_at    = COALESCE(CAST($4 AS date), expires_at),
                note          = COALESCE($5, note),
                status        = COALESCE($6, status),
                installed_at  = CASE
                    WHEN $6 = 'installed' AND installed_at IS NULL THEN CURRENT_DATE
                    ELSE installed_at END,
                returned_at   = CASE
                    WHEN $6 IN ('returned', 'in_stock') THEN CURRENT_DATE
                    ELSE returned_at END,
                updated_at    = now()
            WHERE id = CAST($1 AS uuid)
            "#,
            vec![
                st(id.to_string()),
                ost(cmd.serial_number.clone().map(|v| v.trim().to_string())),
                ost(cmd.warehouse_id.map(|v| v.to_string())),
                ds(cmd.expires_at),
                ost(cmd.note.clone()),
                ost(cmd.status.clone()),
            ],
        )
        .await
        .map_err(duplicate_to_conflict("serial number"))?;
        self.get_serial(id)
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("serial {id}")))
    }

    pub async fn delete_serial(&self, id: Uuid) -> Result<bool, RepositoryError> {
        let affected = self
            .exec(
                "DELETE FROM sku_serials WHERE id = CAST($1 AS uuid)",
                vec![st(id.to_string())],
            )
            .await?;
        Ok(affected > 0)
    }

    pub async fn assign_serial(
        &self,
        id: Uuid,
        vessel_id: Uuid,
        job_id: Option<Uuid>,
    ) -> Result<SerialView, RepositoryError> {
        self.exec(
            r#"
            UPDATE sku_serials SET
                vessel_id    = CAST($2 AS uuid),
                job_id       = CAST($3 AS uuid),
                status       = 'installed',
                installed_at = COALESCE(installed_at, CURRENT_DATE),
                returned_at  = NULL,
                updated_at   = now()
            WHERE id = CAST($1 AS uuid)
            "#,
            vec![
                st(id.to_string()),
                st(vessel_id.to_string()),
                ost(job_id.map(|v| v.to_string())),
            ],
        )
        .await?;
        self.get_serial(id)
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("serial {id}")))
    }

    pub async fn return_serial(
        &self,
        id: Uuid,
        warehouse_id: Option<Uuid>,
    ) -> Result<SerialView, RepositoryError> {
        self.exec(
            r#"
            UPDATE sku_serials SET
                status       = 'returned',
                returned_at  = CURRENT_DATE,
                vessel_id    = NULL,
                job_id       = NULL,
                warehouse_id = CAST(COALESCE($2, warehouse_id::text) AS uuid),
                updated_at   = now()
            WHERE id = CAST($1 AS uuid)
            "#,
            vec![st(id.to_string()), ost(warehouse_id.map(|v| v.to_string()))],
        )
        .await?;
        self.get_serial(id)
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("serial {id}")))
    }

    /// ผู้ติดต่อทั้งหมด (หน้าตั้งค่า) — พร้อมชื่อเรือ/บริษัท/กลุ่ม
    pub async fn list_contact_summaries(
        &self,
        query: &ContactQuery,
    ) -> Result<Vec<ContactSummaryView>, RepositoryError> {
        let mut sql = String::from(
            r#"
            SELECT c.id::text AS id, c.vessel_id::text AS vessel_id,
                   v.code AS vessel_code, v.name AS vessel_name,
                   co.name AS company_name, g.name AS group_name,
                   c.name, c.tel, c.email, c.is_primary
            FROM vessel_contacts c
            JOIN vessels v ON v.id = c.vessel_id
            LEFT JOIN service_companies co ON co.id = v.company_id
            JOIN service_groups g ON g.id = v.group_id
            "#,
        );
        let mut values: Vec<Value> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            values.push(st(format!("%{q}%")));
            let n = values.len();
            clauses.push(format!(
                "(c.name ILIKE ${n} OR c.tel ILIKE ${n} OR c.email ILIKE ${n} OR v.name ILIKE ${n})"
            ));
        }
        if let Some(vessel_id) = query.vessel_id {
            values.push(st(vessel_id.to_string()));
            clauses.push(format!("c.vessel_id = CAST(${} AS uuid)", values.len()));
        }
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        sql.push_str(" ORDER BY v.name ASC, c.is_primary DESC, c.name ASC");
        Ok(self
            .all(&sql, values)
            .await?
            .iter()
            .map(contact_summary_from)
            .collect())
    }

    pub async fn update_contact(
        &self,
        id: Uuid,
        cmd: &UpdateContactCommand,
    ) -> Result<ContactView, RepositoryError> {
        let row = self
            .one(
                r#"
                UPDATE vessel_contacts SET
                    name       = COALESCE($2, name),
                    tel        = COALESCE($3, tel),
                    email      = COALESCE($4, email),
                    is_primary = COALESCE(CAST($5 AS boolean), is_primary)
                WHERE id = CAST($1 AS uuid)
                RETURNING id::text, vessel_id::text AS vessel_id, name, tel, email, is_primary
                "#,
                vec![
                    st(id.to_string()),
                    ost(cmd.name.clone()),
                    ost(cmd.tel.clone()),
                    ost(cmd.email.clone()),
                    ost(cmd.is_primary.map(|v| v.to_string())),
                ],
            )
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("contact {id}")))?;
        Ok(contact_from(&row))
    }

    /// ผูก SN กับใบงานตอนสร้าง/แก้ใบงาน (ถ้ามี sku_id + serial)
    pub async fn issue_serial_to_job(
        &self,
        sku_id: Uuid,
        serial_number: &str,
        vessel_id: Uuid,
        job_id: Uuid,
    ) -> Result<(), RepositoryError> {
        self.exec(
            r#"
            INSERT INTO sku_serials (sku_id, serial_number, vessel_id, job_id, status)
            VALUES (CAST($1 AS uuid), $2, CAST($3 AS uuid), CAST($4 AS uuid), 'issued')
            ON CONFLICT (sku_id, serial_number) DO UPDATE SET
                vessel_id   = EXCLUDED.vessel_id,
                job_id      = EXCLUDED.job_id,
                status      = 'issued',
                returned_at = NULL,
                updated_at  = now()
            WHERE sku_serials.status IN ('in_stock', 'returned')
               OR sku_serials.job_id = EXCLUDED.job_id
            "#,
            vec![
                st(sku_id.to_string()),
                st(serial_number.trim()),
                st(vessel_id.to_string()),
                st(job_id.to_string()),
            ],
        )
        .await?;

        // ตรวจว่าผูกกับใบงานนี้จริง (ถ้า SN ถูกใช้กับใบอื่นอยู่ → 409)
        let row = self
            .one(
                "SELECT job_id::text AS job_id FROM sku_serials
                 WHERE sku_id = CAST($1 AS uuid) AND serial_number = $2",
                vec![st(sku_id.to_string()), st(serial_number.trim())],
            )
            .await?;
        let current = row.as_ref().and_then(|r| os(r, "job_id"));
        if current.as_deref() != Some(job_id.to_string().as_str()) {
            return Err(RepositoryError::Duplicate(format!(
                "serial {serial_number} ถูกใช้กับใบงานอื่นแล้ว"
            )));
        }
        Ok(())
    }

    /// ปิดงาน: อุปกรณ์ติดตั้ง → serial installed, อุปกรณ์ถอด → serial returned
    pub async fn settle_serial(
        &self,
        sku_id: Uuid,
        serial_number: &str,
        vessel_id: Uuid,
        job_id: Uuid,
        installed: bool,
    ) -> Result<(), RepositoryError> {
        if installed {
            self.exec(
                r#"
                INSERT INTO sku_serials
                    (sku_id, serial_number, vessel_id, job_id, status, installed_at)
                VALUES (CAST($1 AS uuid), $2, CAST($3 AS uuid), CAST($4 AS uuid),
                        'installed', CURRENT_DATE)
                ON CONFLICT (sku_id, serial_number) DO UPDATE SET
                    vessel_id    = EXCLUDED.vessel_id,
                    job_id       = EXCLUDED.job_id,
                    status       = 'installed',
                    installed_at = COALESCE(sku_serials.installed_at, CURRENT_DATE),
                    returned_at  = NULL,
                    updated_at   = now()
                "#,
                vec![
                    st(sku_id.to_string()),
                    st(serial_number.trim()),
                    st(vessel_id.to_string()),
                    st(job_id.to_string()),
                ],
            )
            .await?;
        } else {
            self.exec(
                r#"
                INSERT INTO sku_serials
                    (sku_id, serial_number, status, returned_at)
                VALUES (CAST($1 AS uuid), $2, 'returned', CURRENT_DATE)
                ON CONFLICT (sku_id, serial_number) DO UPDATE SET
                    status      = 'returned',
                    returned_at = CURRENT_DATE,
                    vessel_id   = NULL,
                    job_id      = NULL,
                    updated_at  = now()
                "#,
                vec![st(sku_id.to_string()), st(serial_number.trim())],
            )
            .await?;
        }
        Ok(())
    }
}

fn province_from(row: &QueryResult) -> ProvinceView {
    ProvinceView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        code: s(row, "code"),
        name: s(row, "name"),
        region: os(row, "region"),
        is_active: boolv(row, "is_active"),
    }
}

fn port_from(row: &QueryResult) -> PortView {
    PortView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        code: s(row, "code"),
        name: s(row, "name"),
        province: os(row, "province"),
        country: s(row, "country"),
        note: os(row, "note"),
        is_active: boolv(row, "is_active"),
    }
}

fn product_from(row: &QueryResult) -> ProductView {
    ProductView {
        code: s(row, "code"),
        name: s(row, "name"),
        category: os(row, "category"),
        is_active: boolv(row, "is_active"),
    }
}

fn serial_from(row: &QueryResult) -> SerialView {
    SerialView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        sku_id: Uuid::parse_str(&s(row, "sku_id")).unwrap_or_default(),
        sku_code: s(row, "sku_code"),
        sku_name: s(row, "sku_name"),
        serial_number: s(row, "serial_number"),
        warehouse_id: os(row, "warehouse_id").and_then(|v| Uuid::parse_str(&v).ok()),
        warehouse_code: os(row, "warehouse_code"),
        vessel_id: os(row, "vessel_id").and_then(|v| Uuid::parse_str(&v).ok()),
        vessel_code: os(row, "vessel_code"),
        vessel_name: os(row, "vessel_name"),
        job_id: os(row, "job_id").and_then(|v| Uuid::parse_str(&v).ok()),
        job_no: os(row, "job_no"),
        status: s(row, "status"),
        installed_at: date(row, "installed_at"),
        returned_at: date(row, "returned_at"),
        expires_at: date(row, "expires_at"),
        note: os(row, "note"),
    }
}

fn contact_summary_from(row: &QueryResult) -> ContactSummaryView {
    ContactSummaryView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        vessel_id: Uuid::parse_str(&s(row, "vessel_id")).unwrap_or_default(),
        vessel_code: s(row, "vessel_code"),
        vessel_name: s(row, "vessel_name"),
        company_name: os(row, "company_name"),
        group_name: os(row, "group_name"),
        name: s(row, "name"),
        tel: os(row, "tel"),
        email: os(row, "email"),
        is_primary: boolv(row, "is_primary"),
    }
}

fn duplicate_to_conflict(context: &'static str) -> impl FnOnce(RepositoryError) -> RepositoryError {
    move |e| match e {
        RepositoryError::Database(sea_orm::DbErr::Query(m))
            if m.to_string().contains("duplicate") =>
        {
            RepositoryError::Duplicate(context.to_string())
        }
        other => other,
    }
}

/// คอลัมน์ของรายงาน (ใช้ทั้ง SELECT และ RETURNING)
const REPORT_PROJECTION: &str = r#"
    id::text AS id, job_id::text AS job_id, template_key,
    header::text AS header, answers::text AS answers,
    customer_remark, customer_comment, status, signed_by, submitted_by,
    to_char(submitted_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS submitted_at,
    created_by,
    to_char(created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at,
    to_char(updated_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS updated_at
"#;

// ============================================================ projections

const JOB_PROJECTION: &str = r#"
    j.id::text, j.job_no, j.plan_no, j.status, j.work_type, j.priority, j.description,
    to_char(j.due_date,'YYYY-MM-DD') AS due_date,
    to_char(j.end_date,'YYYY-MM-DD') AS end_date,
    j.return_count, j.recurrence_rule,
    j.vessel_id::text AS vessel_id, v.name AS vessel_name,
    p.code AS project_code, g.name AS group_name,
    (SELECT COUNT(*) FROM service_job_attachments a WHERE a.job_id = j.id) AS attachment_count
"#;

// ============================================================== conversions

fn group_from(row: &QueryResult) -> GroupView {
    GroupView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        code: s(row, "code"),
        name: s(row, "name"),
        kind: s(row, "kind"),
        tax_id: os(row, "tax_id"),
        address: os(row, "address"),
        tel: os(row, "tel"),
        email: os(row, "email"),
        is_active: boolv(row, "is_active"),
    }
}

fn company_from(row: &QueryResult) -> CompanyView {
    CompanyView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        group_id: Uuid::parse_str(&s(row, "group_id")).unwrap_or_default(),
        code: s(row, "code"),
        name: s(row, "name"),
        tax_id: os(row, "tax_id"),
        address: os(row, "address"),
        tel: os(row, "tel"),
        email: os(row, "email"),
        is_active: boolv(row, "is_active"),
    }
}

fn vessel_from(row: &QueryResult) -> VesselView {
    VesselView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        group_id: Uuid::parse_str(&s(row, "group_id")).unwrap_or_default(),
        company_id: Uuid::parse_str(&s(row, "company_id")).unwrap_or_default(),
        code: s(row, "code"),
        name: s(row, "name"),
        ves_type: os(row, "ves_type"),
        callsign: os(row, "callsign"),
        imo: os(row, "imo"),
        mmsi: os(row, "mmsi"),
        year_built: os(row, "year_built"),
        flag: os(row, "flag"),
        gross_tonnage: os(row, "gross_tonnage"),
        home_port: os(row, "home_port"),
        voip_no: os(row, "voip_no"),
        survey_required: boolv(row, "survey_required"),
        is_active: boolv(row, "is_active"),
    }
}

fn project_from(row: &QueryResult) -> ProjectView {
    ProjectView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        vessel_id: Uuid::parse_str(&s(row, "vessel_id")).unwrap_or_default(),
        code: s(row, "code"),
        agreement_start: date(row, "agreement_start"),
        agreement_end: date(row, "agreement_end"),
        survey_required: os(row, "survey_required").map(|v| v == "t" || v == "true"),
        status: s(row, "status"),
        note: os(row, "note"),
    }
}

fn job_summary_from(row: &QueryResult) -> JobSummaryView {
    JobSummaryView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        job_no: os(row, "job_no"),
        plan_no: os(row, "plan_no"),
        status: s(row, "status"),
        work_type: s(row, "work_type"),
        priority: i64v(row, "priority") as i16,
        description: os(row, "description"),
        due_date: date(row, "due_date"),
        end_date: date(row, "end_date"),
        return_count: i64v(row, "return_count") as i32,
        recurrence_rule: os(row, "recurrence_rule"),
        vessel_id: Uuid::parse_str(&s(row, "vessel_id")).unwrap_or_default(),
        vessel_name: s(row, "vessel_name"),
        project_code: s(row, "project_code"),
        group_name: s(row, "group_name"),
        attachment_count: i64v(row, "attachment_count"),
    }
}

fn job_from(row: &QueryResult) -> ServiceJob {
    ServiceJob {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        plan_no: os(row, "plan_no"),
        job_no: os(row, "job_no"),
        project_id: Uuid::parse_str(&s(row, "project_id")).unwrap_or_default(),
        vessel_id: Uuid::parse_str(&s(row, "vessel_id")).unwrap_or_default(),
        group_id: Uuid::parse_str(&s(row, "group_id")).unwrap_or_default(),
        work_type: WorkType::parse(&s(row, "work_type")).unwrap_or(WorkType::Survey),
        status: JobStatus::parse(&s(row, "status")).unwrap_or(JobStatus::Created),
        priority: i64v(row, "priority") as i16,
        description: os(row, "description"),
        remark: os(row, "remark"),
        port_name: os(row, "port_name"),
        port_province: os(row, "port_province"),
        contact_id: Uuid::parse_str(&s(row, "contact_id")).ok(),
        due_date: date(row, "due_date"),
        end_date: date(row, "end_date"),
        eta: opt_ts(row, "eta"),
        etd: opt_ts(row, "etd"),
        return_count: i64v(row, "return_count") as i32,
        recurrence_rule: os(row, "recurrence_rule"),
        recurrence_until: date(row, "recurrence_until"),
        created_by: s(row, "created_by"),
        created_at: ts(row, "created_at"),
        updated_at: ts(row, "updated_at"),
    }
}

fn attachment_from(row: &QueryResult) -> AttachmentView {
    AttachmentView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        job_id: Uuid::parse_str(&s(row, "job_id")).unwrap_or_default(),
        kind: s(row, "kind"),
        file_name: s(row, "file_name"),
        mime_type: os(row, "mime_type"),
        size_bytes: row.try_get::<Option<i64>>("", "size_bytes").ok().flatten(),
        uploaded_by: s(row, "uploaded_by"),
        created_at: ts(row, "created_at"),
    }
}

fn suspension_from(row: &QueryResult) -> SuspensionView {
    SuspensionView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        vessel_id: Uuid::parse_str(&s(row, "vessel_id")).unwrap_or_default(),
        from_date: date(row, "from_date").unwrap_or_else(|| Utc::now().date_naive()),
        to_date: date(row, "to_date"),
        reason: s(row, "reason"),
        status: s(row, "status"),
        effective_status: s(row, "effective_status"),
        created_by: s(row, "created_by"),
    }
}

fn equipment_from(row: &QueryResult) -> EquipmentView {
    EquipmentView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        sku_id: Uuid::parse_str(&s(row, "sku_id")).ok(),
        code: os(row, "code"),
        name: s(row, "name"),
        serial_number: os(row, "serial_number"),
        quantity: f64v(row, "quantity"),
        action: s(row, "action"),
        note: os(row, "note"),
    }
}

fn vessel_equipment_from(row: &QueryResult) -> VesselEquipmentView {
    VesselEquipmentView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        vessel_id: Uuid::parse_str(&s(row, "vessel_id")).unwrap_or_default(),
        job_id: Uuid::parse_str(&s(row, "job_id")).ok(),
        sku_id: Uuid::parse_str(&s(row, "sku_id")).ok(),
        code: os(row, "code"),
        name: s(row, "name"),
        serial_number: os(row, "serial_number"),
        quantity: f64v(row, "quantity"),
        status: s(row, "status"),
        installed_at: date(row, "installed_at"),
        removed_at: date(row, "removed_at"),
        note: os(row, "note"),
    }
}

fn contact_from(row: &QueryResult) -> ContactView {
    ContactView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        vessel_id: Uuid::parse_str(&s(row, "vessel_id")).unwrap_or_default(),
        name: s(row, "name"),
        tel: os(row, "tel"),
        email: os(row, "email"),
        is_primary: boolv(row, "is_primary"),
    }
}

fn template_from(row: &QueryResult) -> ReportTemplate {
    ReportTemplate {
        key: s(row, "key"),
        name: s(row, "name"),
        product: os(row, "product"),
        header_fields: serde_json::from_str(&s(row, "header_fields")).unwrap_or_default(),
        sections: serde_json::from_str(&s(row, "sections")).unwrap_or_default(),
    }
}

fn report_from(row: &QueryResult) -> ReportView {
    ReportView {
        id: Uuid::parse_str(&s(row, "id")).unwrap_or_default(),
        job_id: Uuid::parse_str(&s(row, "job_id")).unwrap_or_default(),
        template_key: s(row, "template_key"),
        header: parse_json_map(&s(row, "header")),
        answers: parse_json_map(&s(row, "answers")),
        customer_remark: os(row, "customer_remark"),
        customer_comment: os(row, "customer_comment"),
        status: s(row, "status"),
        signed_by: os(row, "signed_by"),
        submitted_by: os(row, "submitted_by"),
        submitted_at: opt_ts(row, "submitted_at"),
        created_by: s(row, "created_by"),
        created_at: ts(row, "created_at"),
        updated_at: ts(row, "updated_at"),
    }
}

fn parse_json_map(value: &str) -> BTreeMap<String, String> {
    serde_json::from_str::<BTreeMap<String, serde_json::Value>>(value)
        .map(|map| {
            map.into_iter()
                .map(|(k, v)| {
                    let text = match v {
                        serde_json::Value::String(s) => s,
                        other => other.to_string(),
                    };
                    (k, text)
                })
                .collect()
        })
        .unwrap_or_default()
}
