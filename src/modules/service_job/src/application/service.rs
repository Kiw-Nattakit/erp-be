//! Application service — กติกาธุรกิจทั้งหมดของ Service Job
//!
//! จุดสำคัญ:
//! - สร้างงาน/นัดได้ทั้งจาก Working Tree (ระบุ vessel) และจาก Calendar — ใช้ฟังก์ชันเดียวกัน
//! - Survey gate ตรวจที่ขั้น `approve` ของงาน `installation`
//! - ปิดงาน (`wait → completed`) ต้องมีไฟล์แนบอย่างน้อย 1 ไฟล์
//! - การระงับอยู่ที่ระดับเรือ: สร้าง/เลื่อนงานที่ทับช่วงระงับต้องมีสิทธิ์ override

use std::sync::Arc;

use chrono::{Datelike, NaiveDate, Utc};
use inventory::application::stock_service::{
    self, IssueBatchRequest, IssueItemRequest, ReturnBatchRequest, StockError, WriteOffRequest,
};
use uuid::Uuid;

use crate::application::dto::*;
use crate::domain::{
    DomainError, JobAction, JobStatus, ReportStatus, ReportTemplate, ServiceJob, WorkType,
};
use crate::infrastructure::PostgresServiceJobRepository;

const SURVEY_RULE: &str = "installation_requires_survey";

/// reference type ที่เขียนลง ledger ของ inventory เมื่อเบิก/คืนวัสดุให้ใบงาน
pub const MATERIAL_REFERENCE_TYPE: &str = "SERVICE_JOB";

#[derive(Clone)]
pub struct ServiceJobService {
    repo: Arc<PostgresServiceJobRepository>,
}

impl ServiceJobService {
    pub fn new(repo: Arc<PostgresServiceJobRepository>) -> Self {
        Self { repo }
    }

    // ================================================================= groups
    pub async fn create_group(&self, cmd: CreateGroupCommand) -> Result<GroupView, DomainError> {
        if cmd.code.trim().is_empty() || cmd.name.trim().is_empty() {
            return Err(DomainError::Validation("code/name ห้ามว่าง".to_string()));
        }
        Ok(self.repo.insert_group(&cmd).await?)
    }

    pub async fn list_groups(&self, q: Option<&str>) -> Result<Vec<GroupView>, DomainError> {
        Ok(self.repo.list_groups(q).await?)
    }

    pub async fn get_group(&self, id: Uuid) -> Result<GroupView, DomainError> {
        self.repo
            .get_group(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("group {id}")))
    }

    pub async fn update_group(
        &self,
        id: Uuid,
        cmd: UpdateGroupCommand,
    ) -> Result<GroupView, DomainError> {
        if let Some(name) = &cmd.name {
            if name.trim().is_empty() {
                return Err(DomainError::Validation("name ห้ามว่าง".to_string()));
            }
        }
        if let Some(kind) = &cmd.kind {
            if kind != "customer" && kind != "fleet" {
                return Err(DomainError::Validation(
                    "kind ต้องเป็น customer หรือ fleet".to_string(),
                ));
            }
        }
        Ok(self.repo.update_group(id, &cmd).await?)
    }

    // ============================================================= companies
    pub async fn create_company(
        &self,
        group_id: Uuid,
        cmd: CreateCompanyCommand,
    ) -> Result<CompanyView, DomainError> {
        if self.repo.get_group(group_id).await?.is_none() {
            return Err(DomainError::NotFound(format!("group {group_id}")));
        }
        if cmd.code.trim().is_empty() || cmd.name.trim().is_empty() {
            return Err(DomainError::Validation("code/name ห้ามว่าง".to_string()));
        }
        Ok(self.repo.insert_company(group_id, &cmd).await?)
    }

    pub async fn list_companies(&self, group_id: Uuid) -> Result<Vec<CompanyView>, DomainError> {
        Ok(self.repo.list_companies(group_id).await?)
    }

    pub async fn get_company(&self, id: Uuid) -> Result<CompanyView, DomainError> {
        self.repo
            .get_company(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("company {id}")))
    }

    pub async fn update_company(
        &self,
        id: Uuid,
        cmd: UpdateCompanyCommand,
    ) -> Result<CompanyView, DomainError> {
        if let Some(name) = &cmd.name {
            if name.trim().is_empty() {
                return Err(DomainError::Validation("name ห้ามว่าง".to_string()));
            }
        }
        Ok(self.repo.update_company(id, &cmd).await?)
    }

    // ================================================================ vessels
    /// สร้างเรือใต้ **บริษัท** (เส้นทางหลัก): `POST /companies/:id/vessels`
    pub async fn create_vessel_in_company(
        &self,
        company_id: Uuid,
        cmd: CreateVesselCommand,
    ) -> Result<VesselView, DomainError> {
        let company = self
            .repo
            .get_company(company_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("company {company_id}")))?;
        if cmd.code.trim().is_empty() || cmd.name.trim().is_empty() {
            return Err(DomainError::Validation("code/name ห้ามว่าง".to_string()));
        }
        Ok(self
            .repo
            .insert_vessel(company.group_id, company.id, &cmd)
            .await?)
    }

    /// สร้างเรือใต้ **Group** (เส้นทางเดิม / ทางลัด): เลือกบริษัทแรกของ Group
    /// ถ้า Group ยังไม่มีบริษัทเลย → สร้างบริษัทเริ่มต้นจากข้อมูล Group ให้ก่อน
    pub async fn create_vessel(
        &self,
        group_id: Uuid,
        cmd: CreateVesselCommand,
    ) -> Result<VesselView, DomainError> {
        let group = self
            .repo
            .get_group(group_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("group {group_id}")))?;
        if cmd.code.trim().is_empty() || cmd.name.trim().is_empty() {
            return Err(DomainError::Validation("code/name ห้ามว่าง".to_string()));
        }
        let company_id = match self.repo.list_companies(group_id).await?.first() {
            Some(company) => company.id,
            None => {
                let company = self
                    .repo
                    .insert_company(
                        group_id,
                        &CreateCompanyCommand {
                            code: group.code.clone(),
                            name: group.name.clone(),
                            tax_id: group.tax_id.clone(),
                            address: group.address.clone(),
                            tel: group.tel.clone(),
                            email: group.email.clone(),
                        },
                    )
                    .await?;
                company.id
            }
        };
        Ok(self.repo.insert_vessel(group_id, company_id, &cmd).await?)
    }

    pub async fn list_vessels(&self, group_id: Uuid) -> Result<Vec<VesselView>, DomainError> {
        Ok(self.repo.list_vessels(group_id).await?)
    }

    pub async fn list_company_vessels(
        &self,
        company_id: Uuid,
    ) -> Result<Vec<VesselView>, DomainError> {
        Ok(self.repo.list_vessels_by_company(company_id).await?)
    }

    pub async fn get_vessel(&self, id: Uuid) -> Result<VesselView, DomainError> {
        self.repo
            .get_vessel(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("vessel {id}")))
    }

    pub async fn update_vessel(
        &self,
        id: Uuid,
        cmd: UpdateVesselCommand,
    ) -> Result<VesselView, DomainError> {
        if let Some(name) = &cmd.name {
            if name.trim().is_empty() {
                return Err(DomainError::Validation("name ห้ามว่าง".to_string()));
            }
        }
        Ok(self.repo.update_vessel(id, &cmd).await?)
    }

    // ============================================================ master data
    // จังหวัด / ท่าเรือ / ผลิตภัณฑ์ / ผู้ติดต่อ / ทะเบียน SN

    pub async fn list_provinces(
        &self,
        query: MasterQuery,
    ) -> Result<Vec<ProvinceView>, DomainError> {
        Ok(self.repo.list_provinces(&query).await?)
    }

    pub async fn create_province(
        &self,
        cmd: CreateProvinceCommand,
    ) -> Result<ProvinceView, DomainError> {
        require_text(&cmd.code, "code")?;
        require_text(&cmd.name, "name")?;
        Ok(self.repo.insert_province(&cmd).await?)
    }

    pub async fn update_province(
        &self,
        id: Uuid,
        cmd: UpdateProvinceCommand,
    ) -> Result<ProvinceView, DomainError> {
        if let Some(name) = &cmd.name {
            require_text(name, "name")?;
        }
        Ok(self.repo.update_province(id, &cmd).await?)
    }

    pub async fn delete_province(&self, id: Uuid) -> Result<(), DomainError> {
        if !self.repo.delete_province(id).await? {
            return Err(DomainError::NotFound(format!("province {id}")));
        }
        Ok(())
    }

    pub async fn list_ports(&self, query: MasterQuery) -> Result<Vec<PortView>, DomainError> {
        Ok(self.repo.list_ports(&query).await?)
    }

    pub async fn create_port(&self, cmd: CreatePortCommand) -> Result<PortView, DomainError> {
        require_text(&cmd.code, "code")?;
        require_text(&cmd.name, "name")?;
        Ok(self.repo.insert_port(&cmd).await?)
    }

    pub async fn update_port(
        &self,
        id: Uuid,
        cmd: UpdatePortCommand,
    ) -> Result<PortView, DomainError> {
        if let Some(name) = &cmd.name {
            require_text(name, "name")?;
        }
        Ok(self.repo.update_port(id, &cmd).await?)
    }

    pub async fn delete_port(&self, id: Uuid) -> Result<(), DomainError> {
        if !self.repo.delete_port(id).await? {
            return Err(DomainError::NotFound(format!("port {id}")));
        }
        Ok(())
    }

    pub async fn list_products(&self, query: MasterQuery) -> Result<Vec<ProductView>, DomainError> {
        Ok(self.repo.list_products(&query).await?)
    }

    pub async fn create_product(
        &self,
        cmd: CreateProductCommand,
    ) -> Result<ProductView, DomainError> {
        require_text(&cmd.code, "code")?;
        require_text(&cmd.name, "name")?;
        if cmd.code.contains(' ') {
            return Err(DomainError::Validation(
                "product code ห้ามมีช่องว่าง (ใช้เป็น key ของใบงาน)".to_string(),
            ));
        }
        Ok(self.repo.insert_product(&cmd).await?)
    }

    pub async fn update_product(
        &self,
        code: &str,
        cmd: UpdateProductCommand,
    ) -> Result<ProductView, DomainError> {
        if let Some(name) = &cmd.name {
            require_text(name, "name")?;
        }
        Ok(self.repo.update_product(code, &cmd).await?)
    }

    pub async fn delete_product(&self, code: &str) -> Result<(), DomainError> {
        if !self.repo.delete_product(code).await? {
            return Err(DomainError::NotFound(format!("product {code}")));
        }
        Ok(())
    }

    pub async fn list_serials(&self, query: SerialQuery) -> Result<Vec<SerialView>, DomainError> {
        Ok(self.repo.list_serials(&query).await?)
    }

    pub async fn create_serial(&self, cmd: CreateSerialCommand) -> Result<SerialView, DomainError> {
        require_text(&cmd.serial_number, "serial_number")?;
        Ok(self.repo.insert_serial(&cmd).await?)
    }

    pub async fn update_serial(
        &self,
        id: Uuid,
        cmd: UpdateSerialCommand,
    ) -> Result<SerialView, DomainError> {
        if let Some(serial) = &cmd.serial_number {
            require_text(serial, "serial_number")?;
        }
        if let Some(status) = &cmd.status {
            const ALLOWED: [&str; 6] = [
                "in_stock",
                "issued",
                "installed",
                "returned",
                "damaged",
                "expired",
            ];
            if !ALLOWED.contains(&status.as_str()) {
                return Err(DomainError::Validation(format!("status ไม่ถูกต้อง: {status}")));
            }
        }
        Ok(self.repo.update_serial(id, &cmd).await?)
    }

    /// ตี SN เป็นของหมดอายุ/ของเสีย — ตัดสต็อกออกจากคลัง 1 หน่วยด้วย
    ///
    /// ต้องเป็น SN ที่ยังอยู่ในคลัง (`in_stock`/`returned`) เท่านั้น
    pub async fn write_off_serial(
        &self,
        id: Uuid,
        cmd: WriteOffSerialCommand,
        actor: &str,
    ) -> Result<SerialView, DomainError> {
        let serial = self
            .repo
            .get_serial(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("serial {id}")))?;
        let reason = cmd.reason.trim().to_lowercase();
        if reason != "expired" && reason != "damaged" {
            return Err(DomainError::Validation(
                "reason ต้องเป็น expired หรือ damaged".to_string(),
            ));
        }
        if serial.status != "in_stock" && serial.status != "returned" {
            return Err(DomainError::Validation(format!(
                "SN {} อยู่สถานะ {} — ต้องคืนเข้าคลังก่อนจึงจะตัดจำหน่ายได้",
                serial.serial_number, serial.status
            )));
        }
        let warehouse_id = serial.warehouse_id.ok_or_else(|| {
            DomainError::Validation("SN นี้ไม่มีคลังต้นทาง — ระบุคลังก่อนตัดจำหน่าย".to_string())
        })?;

        let note = cmd
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("SN {} — {value}", serial.serial_number))
            .unwrap_or_else(|| format!("SN {}", serial.serial_number));

        stock_service::write_off(
            self.repo.connection(),
            WriteOffRequest {
                sku_id: serial.sku_id,
                warehouse_id,
                quantity: 1.0,
                reason: reason.clone(),
                notes: Some(note),
            },
            None,
            actor.to_string(),
        )
        .await
        .map_err(stock_error)?;

        Ok(self
            .repo
            .update_serial(
                id,
                &UpdateSerialCommand {
                    serial_number: None,
                    warehouse_id: None,
                    expires_at: None,
                    note: Some(format!("ตัดจำหน่าย ({reason})")),
                    status: Some(reason),
                },
            )
            .await?)
    }

    pub async fn delete_serial(&self, id: Uuid) -> Result<(), DomainError> {
        if !self.repo.delete_serial(id).await? {
            return Err(DomainError::NotFound(format!("serial {id}")));
        }
        Ok(())
    }

    pub async fn assign_serial(
        &self,
        id: Uuid,
        cmd: AssignSerialCommand,
    ) -> Result<SerialView, DomainError> {
        self.get_vessel(cmd.vessel_id).await?;
        Ok(self
            .repo
            .assign_serial(id, cmd.vessel_id, cmd.job_id)
            .await?)
    }

    pub async fn return_serial(
        &self,
        id: Uuid,
        cmd: ReturnSerialCommand,
    ) -> Result<SerialView, DomainError> {
        Ok(self.repo.return_serial(id, cmd.warehouse_id).await?)
    }

    pub async fn list_contact_summaries(
        &self,
        query: ContactQuery,
    ) -> Result<Vec<ContactSummaryView>, DomainError> {
        Ok(self.repo.list_contact_summaries(&query).await?)
    }

    /// ยอดคงเหลือบนเรือ (Location = VESSEL) — proxy ไป ledger ของ inventory
    /// เพื่อให้ผู้ใช้ที่มีสิทธิ์ module `job_order` ดูได้โดยไม่ต้องมีสิทธิ์ inventory
    pub async fn on_vessel_stock(
        &self,
        vessel_id: Uuid,
    ) -> Result<Vec<inventory::application::stock_service::OnVesselRow>, DomainError> {
        self.get_vessel(vessel_id).await?;
        stock_service::on_vessel_stock(self.repo.connection(), vessel_id)
            .await
            .map_err(stock_error)
    }

    pub async fn update_contact(
        &self,
        id: Uuid,
        cmd: UpdateContactCommand,
    ) -> Result<ContactView, DomainError> {
        if let Some(name) = &cmd.name {
            require_text(name, "name")?;
        }
        Ok(self.repo.update_contact(id, &cmd).await?)
    }

    // =============================================================== projects
    pub async fn create_project(
        &self,
        vessel_id: Uuid,
        cmd: CreateProjectCommand,
    ) -> Result<ProjectView, DomainError> {
        if self.repo.get_vessel(vessel_id).await?.is_none() {
            return Err(DomainError::NotFound(format!("vessel {vessel_id}")));
        }
        if cmd.code.trim().is_empty() {
            return Err(DomainError::Validation("Project Code ห้ามว่าง".to_string()));
        }
        if let (Some(start), Some(end)) = (cmd.agreement_start, cmd.agreement_end) {
            if end < start {
                return Err(DomainError::Validation(
                    "agreement_end ต้องไม่น้อยกว่า agreement_start".to_string(),
                ));
            }
        }
        Ok(self.repo.insert_project(vessel_id, &cmd).await?)
    }

    pub async fn list_projects(&self, vessel_id: Uuid) -> Result<Vec<ProjectView>, DomainError> {
        Ok(self.repo.list_projects(vessel_id).await?)
    }

    // =================================================================== jobs
    pub async fn create_job(
        &self,
        vessel_id: Uuid,
        cmd: CreateJobCommand,
        actor: &str,
    ) -> Result<JobDetailView, DomainError> {
        let vessel = self.get_vessel(vessel_id).await?;
        let project = self
            .repo
            .get_project(cmd.project_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("project {}", cmd.project_id)))?;

        if project.vessel_id != vessel_id {
            return Err(DomainError::Validation(
                "Project Code นี้ไม่ได้อยู่กับเรือลำนี้".to_string(),
            ));
        }

        let work_type = WorkType::parse(&cmd.work_type).ok_or_else(|| {
            DomainError::Validation(format!("work_type ไม่ถูกต้อง: {}", cmd.work_type))
        })?;

        self.ensure_not_suspended(
            vessel_id,
            cmd.due_date,
            cmd.end_date,
            cmd.override_suspension,
            &vessel.name,
        )
        .await?;

        if let Some(contact_id) = cmd.contact_id {
            self.ensure_contact_of_vessel(vessel_id, contact_id).await?;
        }

        let job_no = self.next_job_no().await?;
        let mut job = ServiceJob::new_job(
            job_no,
            project.id,
            vessel.id,
            vessel.group_id,
            work_type,
            cmd.description.clone(),
            cmd.due_date,
            cmd.end_date,
            actor.to_string(),
        )?;
        job.priority = cmd.priority.unwrap_or(1);
        job.remark = trim_opt(cmd.remark.clone());
        job.port_name = trim_opt(cmd.port_name.clone());
        job.port_province = trim_opt(cmd.port_province.clone());
        job.contact_id = cmd.contact_id;
        job.set_recurrence(cmd.recurrence_rule.clone(), cmd.recurrence_until)?;

        for item in &cmd.equipment {
            validate_equipment(item)?;
        }
        for document in &cmd.documents {
            validate_document(document)?;
        }

        self.repo
            .insert_job(
                &job,
                job.priority,
                cmd.eta,
                cmd.etd,
                &cmd.products,
                &cmd.assignments,
                &cmd.equipment,
                &cmd.documents,
            )
            .await?;
        // SN (ถ้าระบุ) → ผูกกับใบงาน/เรือทันที เพื่อไม่ให้ถูกใช้ซ้ำ
        for item in &cmd.equipment {
            if let (Some(sku_id), Some(serial)) = (
                item.sku_id,
                item.serial_number
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty()),
            ) {
                self.repo
                    .issue_serial_to_job(sku_id, serial, vessel.id, job.id)
                    .await?;
            }
        }
        self.repo
            .add_history(
                job.id,
                None,
                Some(job.status.as_str()),
                "create",
                actor,
                None,
            )
            .await?;

        self.detail(job.id).await
    }

    pub async fn create_plan(
        &self,
        vessel_id: Uuid,
        cmd: CreatePlanCommand,
        actor: &str,
    ) -> Result<JobDetailView, DomainError> {
        let vessel = self.get_vessel(vessel_id).await?;
        let project = self
            .repo
            .get_project(cmd.project_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("project {}", cmd.project_id)))?;
        if project.vessel_id != vessel_id {
            return Err(DomainError::Validation(
                "Project Code นี้ไม่ได้อยู่กับเรือลำนี้".to_string(),
            ));
        }

        let work_type = WorkType::parse(&cmd.work_type).ok_or_else(|| {
            DomainError::Validation(format!("work_type ไม่ถูกต้อง: {}", cmd.work_type))
        })?;

        self.ensure_not_suspended(
            vessel_id,
            cmd.due_date,
            cmd.end_date,
            cmd.override_suspension,
            &vessel.name,
        )
        .await?;

        let plan_no = self.next_plan_no().await?;
        let plan = ServiceJob::new_plan(
            plan_no,
            project.id,
            vessel.id,
            vessel.group_id,
            work_type,
            cmd.description.clone(),
            cmd.due_date,
            cmd.end_date,
            actor.to_string(),
        )?;

        self.repo
            .insert_job(
                &plan,
                1,
                None,
                None,
                &cmd.products,
                &cmd.assignments,
                &[],
                &[],
            )
            .await?;
        self.repo
            .add_history(
                plan.id,
                None,
                Some(plan.status.as_str()),
                "plan",
                actor,
                None,
            )
            .await?;

        self.detail(plan.id).await
    }

    /// แผนงาน → ใบงานจริง (ออกเลขใบงาน + เริ่มที่สถานะ created)
    pub async fn convert_plan(&self, id: Uuid, actor: &str) -> Result<JobDetailView, DomainError> {
        let mut job = self.get_job_or_404(id).await?;
        let job_no = self.next_job_no().await?;
        let from = job.status.as_str().to_string();
        job.convert_plan(job_no.clone())?;
        self.repo.persist_job(&job).await?;
        self.repo
            .add_history(
                id,
                Some(&from),
                Some(job.status.as_str()),
                "convert",
                actor,
                Some(&format!("job_no {job_no}")),
            )
            .await?;
        self.detail(id).await
    }

    pub async fn list_jobs(&self, query: JobListQuery) -> Result<PaginatedJobs, DomainError> {
        Ok(self.repo.list_jobs(&query).await?)
    }

    pub async fn stats(
        &self,
        group_id: Option<Uuid>,
        vessel_id: Option<Uuid>,
    ) -> Result<StatsView, DomainError> {
        Ok(self.repo.stats(group_id, vessel_id).await?)
    }

    pub async fn calendar(
        &self,
        query: CalendarQuery,
    ) -> Result<Vec<CalendarEventView>, DomainError> {
        Ok(self.repo.calendar(&query).await?)
    }

    pub async fn detail(&self, id: Uuid) -> Result<JobDetailView, DomainError> {
        self.repo
            .job_detail(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("job {id}")))
    }

    /// Working Tree: Group → Vessel → Project → Jobs
    ///
    /// `q` ค้นได้ทั้งชื่อ group / vessel / project code / เลขใบงาน / รายละเอียด
    /// (แสดงทั้งกิ่งถ้าตัวแม่ตรง เพื่อให้เห็นบริบท) — กิ่งที่ไม่ตรงจะถูกตัดออก
    pub async fn tree(&self, q: Option<&str>) -> Result<Vec<GroupNodeView>, DomainError> {
        let needle = q.map(|v| v.trim().to_lowercase()).filter(|v| !v.is_empty());
        let groups = self.repo.list_groups(q).await?;

        // ค้นแบบเจาะลึก: ต้องดึงทุก group เมื่อมี q แล้วกรองเอง (list_groups กรองแค่ group)
        let groups = if needle.is_some() {
            self.repo.list_groups(None).await?
        } else {
            groups
        };

        let mut nodes = Vec::with_capacity(groups.len());
        for group in groups {
            let group_hit = matches(&needle, &[&group.code, &group.name]);
            let companies = self.repo.list_companies(group.id).await?;
            let mut company_nodes = Vec::with_capacity(companies.len());

            for company in companies {
                let company_hit = group_hit || matches(&needle, &[&company.code, &company.name]);
                let vessels = self.repo.list_vessels_by_company(company.id).await?;
                let mut vessel_nodes = Vec::with_capacity(vessels.len());

                for vessel in vessels {
                    let vessel_hit = company_hit
                        || matches(
                            &needle,
                            &[
                                &vessel.code,
                                &vessel.name,
                                vessel.imo.as_deref().unwrap_or_default(),
                                vessel.mmsi.as_deref().unwrap_or_default(),
                            ],
                        );
                    let projects = self.repo.list_projects(vessel.id).await?;
                    let mut project_nodes = Vec::with_capacity(projects.len());

                    for project in projects {
                        let project_hit = vessel_hit || matches(&needle, &[&project.code]);
                        let jobs = self.repo.jobs_of_project(project.id).await?;
                        let jobs = if needle.is_none() || project_hit {
                            jobs
                        } else {
                            jobs.into_iter()
                                .filter(|job| {
                                    matches(
                                        &needle,
                                        &[
                                            job.job_no.as_deref().unwrap_or_default(),
                                            job.plan_no.as_deref().unwrap_or_default(),
                                            job.description.as_deref().unwrap_or_default(),
                                        ],
                                    )
                                })
                                .collect()
                        };
                        if jobs.is_empty() && (needle.is_some() && !project_hit) {
                            continue;
                        }
                        project_nodes.push(ProjectNodeView { project, jobs });
                    }

                    if project_nodes.is_empty() && needle.is_some() && !vessel_hit {
                        continue;
                    }
                    vessel_nodes.push(VesselNodeView {
                        open_jobs: self.repo.count_open_jobs(vessel.id).await?,
                        suspended: self.repo.current_suspension(vessel.id).await?,
                        vessel,
                        projects: project_nodes,
                    });
                }

                if vessel_nodes.is_empty() && needle.is_some() && !company_hit {
                    continue;
                }
                company_nodes.push(CompanyNodeView {
                    company,
                    vessels: vessel_nodes,
                });
            }

            if company_nodes.is_empty() && needle.is_some() && !group_hit {
                continue;
            }
            nodes.push(GroupNodeView {
                group,
                companies: company_nodes,
            });
        }

        Ok(nodes)
    }

    pub async fn transition(
        &self,
        id: Uuid,
        action: JobAction,
        actor: &str,
        reason: Option<String>,
    ) -> Result<JobDetailView, DomainError> {
        let mut job = self.get_job_or_404(id).await?;
        let from = job.status;

        match action {
            JobAction::Approve => self.check_survey_gate(&job).await?,
            JobAction::Complete => {
                let attachments = self.repo.count_attachments(id).await? as usize;
                job.ensure_can_complete(attachments)?;
                // ถ้าเริ่มกรอกรายงานแล้ว ต้องกด "ส่งรายงาน" ให้เรียบร้อยก่อนปิดงาน
                if let Some(report) = self.repo.get_report(id).await? {
                    if ReportStatus::parse(&report.status) != Some(ReportStatus::Submitted) {
                        return Err(DomainError::ReportIncomplete {
                            missing: vec!["รายงานผลยังไม่ถูกส่ง (status=draft)".to_string()],
                        });
                    }
                }
            }
            JobAction::Return if reason.as_deref().unwrap_or("").trim().is_empty() => {
                return Err(DomainError::Validation("การตีกลับต้องระบุเหตุผล".to_string()))
            }
            _ => {}
        }

        let to = job.transition(action)?;
        self.repo.persist_job(&job).await?;
        self.repo.set_stage(id, action, actor).await?;
        self.repo
            .add_history(
                id,
                Some(from.as_str()),
                Some(to.as_str()),
                action.as_str(),
                actor,
                reason.as_deref(),
            )
            .await?;

        self.notify_stage(&job, action, actor, reason.as_deref())
            .await;
        if action == JobAction::Complete {
            self.after_complete(&job, actor).await?;
        }
        // ยกเลิกงาน → คืน SN ที่ผูกกับงานนี้เข้าคลัง (ไม่ค้างสถานะ issued)
        if action == JobAction::Cancel {
            if let Some(detail) = self.repo.job_detail(id).await? {
                for item in &detail.equipment {
                    if let (Some(sku_id), Some(serial)) = (
                        item.sku_id,
                        item.serial_number
                            .as_deref()
                            .map(str::trim)
                            .filter(|v| !v.is_empty()),
                    ) {
                        self.repo
                            .settle_serial(sku_id, serial, job.vessel_id, job.id, false)
                            .await?;
                    }
                }
            }
        }

        self.detail(id).await
    }

    /// แจ้งเตือนผู้ใช้โมดูล job_order ทุกขั้น (best-effort — ไม่ทำให้ transition ล้ม)
    async fn notify_stage(
        &self,
        job: &ServiceJob,
        action: JobAction,
        actor: &str,
        reason: Option<&str>,
    ) {
        let label = match action {
            JobAction::Submit => "ส่งตรวจสอบ",
            JobAction::Verify => "ตรวจสอบผ่าน",
            JobAction::Approve => "อนุมัติ",
            JobAction::Complete => "ปิดงาน",
            JobAction::Cancel => "ยกเลิก",
            JobAction::Return => "ตีกลับ",
        };
        let number = job
            .job_no
            .clone()
            .or_else(|| job.plan_no.clone())
            .unwrap_or_else(|| job.id.to_string());
        let title = format!("{number} · {label}");
        let mut message = format!("{label} โดย {actor}");
        if let Some(reason) = reason {
            message.push_str(&format!(" — {reason}"));
        }
        let _ = self
            .repo
            .notify_stage(job.id, &title, &message, actor)
            .await;
    }

    /// หลังปิดงาน: ลงทะเบียนอุปกรณ์บนเรือ + สร้างแผนรอบถัดไป (ถ้าตั้ง recurrence)
    async fn after_complete(&self, job: &ServiceJob, actor: &str) -> Result<(), DomainError> {
        let detail = self
            .repo
            .job_detail(job.id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("job {}", job.id)))?;
        let today = Utc::now().date_naive();

        for item in &detail.equipment {
            let input = EquipmentInput {
                sku_id: item.sku_id,
                code: item.code.clone(),
                name: item.name.clone(),
                serial_number: item.serial_number.clone(),
                quantity: Some(item.quantity),
                action: Some(item.action.clone()),
                note: item.note.clone(),
            };
            match item.action.as_str() {
                "install" | "replace" => {
                    self.repo
                        .register_vessel_equipment(job.vessel_id, Some(job.id), &input, Some(today))
                        .await?;
                }
                "remove" => {
                    self.repo
                        .remove_vessel_equipment(job.vessel_id, &input, Some(today))
                        .await?;
                }
                _ => {}
            }
            // sync ทะเบียน SN กับสถานะจริงบนเรือ
            if let (Some(sku_id), Some(serial)) = (
                item.sku_id,
                item.serial_number
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty()),
            ) {
                let installed = matches!(item.action.as_str(), "install" | "replace");
                self.repo
                    .settle_serial(sku_id, serial, job.vessel_id, job.id, installed)
                    .await?;
            }
        }

        let Some(rule) = job.recurrence_rule.clone() else {
            return Ok(());
        };
        let shift = |value: Option<NaiveDate>| {
            value.and_then(|date| ServiceJob::recurrence_next_date(date, &rule))
        };
        let next_due = shift(job.due_date);
        let next_end = shift(job.end_date);
        if let (Some(until), Some(next)) = (job.recurrence_until, next_due) {
            if next > until {
                return Ok(());
            }
        }

        let plan_no = self.next_plan_no().await?;
        let mut plan = ServiceJob::new_plan(
            plan_no.clone(),
            job.project_id,
            job.vessel_id,
            job.group_id,
            job.work_type,
            job.description.clone(),
            next_due,
            next_end,
            actor.to_string(),
        )?;
        plan.remark = job.remark.clone();
        plan.port_name = job.port_name.clone();
        plan.port_province = job.port_province.clone();
        plan.contact_id = job.contact_id;
        plan.set_recurrence(job.recurrence_rule.clone(), job.recurrence_until)?;

        let assignments: Vec<AssignmentInput> = detail
            .assignments
            .iter()
            .map(|row| AssignmentInput {
                employee_id: row.employee_id,
                member_name: row.member_name.clone(),
                role: Some(row.role.clone()),
            })
            .collect();

        self.repo
            .insert_job(
                &plan,
                1,
                None,
                None,
                &detail.products,
                &assignments,
                &[],
                &[],
            )
            .await?;
        self.repo.set_recurrence_parent(plan.id, job.id).await?;
        self.repo
            .add_history(job.id, None, None, "recurrence_plan", actor, Some(&plan_no))
            .await?;
        Ok(())
    }

    pub async fn update_job(
        &self,
        id: Uuid,
        cmd: UpdateJobCommand,
        actor: &str,
    ) -> Result<JobDetailView, DomainError> {
        let mut job = self.get_job_or_404(id).await?;
        if job.status.is_terminal() {
            return Err(DomainError::InvalidTransition {
                from: job.status.as_str().to_string(),
                to: "update".to_string(),
            });
        }

        let vessel = self.get_vessel(job.vessel_id).await?;
        self.ensure_not_suspended(
            job.vessel_id,
            cmd.due_date.or(job.due_date),
            cmd.end_date.or(job.end_date),
            cmd.override_suspension,
            &vessel.name,
        )
        .await?;

        let rescheduled = cmd.due_date.is_some() || cmd.end_date.is_some();

        if let Some(description) = cmd.description {
            job.description = Some(description).filter(|v| !v.trim().is_empty());
        }
        if let Some(remark) = cmd.remark {
            job.remark = Some(remark).filter(|v| !v.trim().is_empty());
        }
        if let Some(port_name) = cmd.port_name {
            job.port_name = trim_opt(Some(port_name));
        }
        if let Some(port_province) = cmd.port_province {
            job.port_province = trim_opt(Some(port_province));
        }
        if let Some(contact_id) = cmd.contact_id {
            self.ensure_contact_of_vessel(job.vessel_id, contact_id)
                .await?;
            job.contact_id = Some(contact_id);
        }
        if let Some(priority) = cmd.priority {
            job.priority = priority;
        }
        if let Some(eta) = cmd.eta {
            job.eta = Some(eta);
        }
        if let Some(etd) = cmd.etd {
            job.etd = Some(etd);
        }
        let due = cmd.due_date.or(job.due_date);
        let end = cmd.end_date.or(job.end_date);
        job.reschedule(due, end)?;

        self.repo.persist_job(&job).await?;
        self.repo
            .add_history(
                id,
                None,
                None,
                if rescheduled { "reschedule" } else { "update" },
                actor,
                None,
            )
            .await?;

        self.detail(id).await
    }

    // ============================================================ attachments
    #[allow(clippy::too_many_arguments)]
    pub async fn add_attachment(
        &self,
        job_id: Uuid,
        kind: &str,
        file_name: &str,
        file_path: &str,
        mime_type: Option<&str>,
        size_bytes: i64,
        actor: &str,
    ) -> Result<AttachmentView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status.is_terminal() {
            return Err(DomainError::Validation("งานจบแล้ว เพิ่มไฟล์ไม่ได้".to_string()));
        }
        Ok(self
            .repo
            .insert_attachment(
                job_id, kind, file_name, file_path, mime_type, size_bytes, actor,
            )
            .await?)
    }

    pub async fn list_attachments(&self, job_id: Uuid) -> Result<Vec<AttachmentView>, DomainError> {
        Ok(self.repo.list_attachments(job_id).await?)
    }

    pub async fn find_attachment(
        &self,
        job_id: Uuid,
        attachment_id: Uuid,
    ) -> Result<(String, Option<String>, String), DomainError> {
        self.repo
            .find_attachment(job_id, attachment_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("attachment {attachment_id}")))
    }

    pub async fn delete_attachment(
        &self,
        job_id: Uuid,
        attachment_id: Uuid,
    ) -> Result<(), DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status == JobStatus::Completed {
            return Err(DomainError::Validation("งานปิดแล้ว ลบไฟล์ไม่ได้".to_string()));
        }
        if !self.repo.delete_attachment(job_id, attachment_id).await? {
            return Err(DomainError::NotFound(format!("attachment {attachment_id}")));
        }
        Ok(())
    }

    // ================================================================= reports
    /// รายการ template รายงานผล (5 ชุดเดิม + ที่เพิ่มภายหลัง)
    pub async fn report_templates(&self) -> Result<Vec<ReportTemplate>, DomainError> {
        Ok(self.repo.list_report_templates().await?)
    }

    pub async fn get_report(&self, job_id: Uuid) -> Result<Option<ReportView>, DomainError> {
        self.get_job_or_404(job_id).await?;
        Ok(self.repo.get_report(job_id).await?)
    }

    /// บันทึกร่างรายงาน (สร้างหรือแก้ไข) — ยังไม่เปลี่ยนสถานะงาน
    pub async fn save_report(
        &self,
        job_id: Uuid,
        cmd: SaveReportCommand,
        actor: &str,
    ) -> Result<ReportView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status.is_terminal() {
            return Err(DomainError::Validation(
                "งานจบแล้ว แก้ไขรายงานไม่ได้".to_string(),
            ));
        }
        if let Some(existing) = self.repo.get_report(job_id).await? {
            if ReportStatus::parse(&existing.status) == Some(ReportStatus::Submitted) {
                return Err(DomainError::ReportAlreadySubmitted);
            }
        }

        let template_key = match cmd.template_key.clone() {
            Some(key) => key,
            None => self.infer_template_key(&job).await?.ok_or_else(|| {
                DomainError::Validation(
                    "ต้องระบุ template_key (ดู GET /api/v1/report-templates)".to_string(),
                )
            })?,
        };

        let template = self
            .repo
            .get_report_template(&template_key)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("report template {template_key}")))?;

        template.validate(&cmd.header, &cmd.answers)?;

        Ok(self
            .repo
            .upsert_report(
                job_id,
                &template_key,
                &cmd.header,
                &cmd.answers,
                cmd.customer_remark.as_deref(),
                cmd.customer_comment.as_deref(),
                actor,
            )
            .await?)
    }

    /// ส่งรายงาน (draft → submitted) — ต้องตอบครบทุกข้อที่ required
    pub async fn submit_report(
        &self,
        job_id: Uuid,
        cmd: SubmitReportCommand,
        actor: &str,
    ) -> Result<ReportView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        let report = self
            .repo
            .get_report(job_id)
            .await?
            .ok_or_else(|| DomainError::NotFound("ยังไม่มีรายงานผลของงานนี้".to_string()))?;
        if ReportStatus::parse(&report.status) == Some(ReportStatus::Submitted) {
            return Err(DomainError::ReportAlreadySubmitted);
        }

        let template = self
            .repo
            .get_report_template(&report.template_key)
            .await?
            .ok_or_else(|| {
                DomainError::NotFound(format!("report template {}", report.template_key))
            })?;
        template.ensure_complete(&report.answers)?;

        let submitted = self
            .repo
            .submit_report(job_id, cmd.signed_by.as_deref(), actor)
            .await?
            .ok_or(DomainError::ReportAlreadySubmitted)?;

        self.repo
            .add_history(
                job_id,
                Some(job.status.as_str()),
                Some(job.status.as_str()),
                "report_submit",
                actor,
                None,
            )
            .await?;

        Ok(submitted)
    }

    /// เดาชนิดรายงานจาก product ของงาน (CCTV/TVRO/VOIP/VSAT/PMS) ถ้ามี template ตรงกัน
    async fn infer_template_key(&self, job: &ServiceJob) -> Result<Option<String>, DomainError> {
        let template_keys: Vec<String> = self
            .repo
            .list_report_templates()
            .await?
            .into_iter()
            .map(|t| t.key)
            .collect();
        for key in template_keys {
            if self.repo.has_product(job.id, &key).await? {
                return Ok(Some(key));
            }
        }
        Ok(None)
    }

    // =============================================================== contacts
    pub async fn list_contacts(&self, vessel_id: Uuid) -> Result<Vec<ContactView>, DomainError> {
        self.get_vessel(vessel_id).await?;
        Ok(self.repo.list_contacts(vessel_id).await?)
    }

    pub async fn add_contact(
        &self,
        vessel_id: Uuid,
        cmd: CreateContactCommand,
    ) -> Result<ContactView, DomainError> {
        self.get_vessel(vessel_id).await?;
        if cmd.name.trim().is_empty() {
            return Err(DomainError::Validation("ชื่อผู้ติดต่อห้ามว่าง".to_string()));
        }
        Ok(self.repo.insert_contact(vessel_id, &cmd).await?)
    }

    pub async fn remove_contact(
        &self,
        vessel_id: Uuid,
        contact_id: Uuid,
    ) -> Result<(), DomainError> {
        self.get_vessel(vessel_id).await?;
        if !self.repo.delete_contact(vessel_id, contact_id).await? {
            return Err(DomainError::NotFound(format!("contact {contact_id}")));
        }
        Ok(())
    }

    async fn ensure_contact_of_vessel(
        &self,
        vessel_id: Uuid,
        contact_id: Uuid,
    ) -> Result<(), DomainError> {
        let contact = self
            .repo
            .get_contact(contact_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("contact {contact_id}")))?;
        if contact.vessel_id != vessel_id {
            return Err(DomainError::Validation("ผู้ติดต่อนี้ไม่ได้อยู่กับเรือลำนี้".to_string()));
        }
        Ok(())
    }

    // ============================================================== equipment
    /// เพิ่มอุปกรณ์/ซีเรียลในใบงาน (ของเดิม `tbl_service_detail`)
    pub async fn add_equipment(
        &self,
        job_id: Uuid,
        input: EquipmentInput,
        actor: &str,
    ) -> Result<JobDetailView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status.is_terminal() {
            return Err(DomainError::Validation(
                "งานจบแล้ว แก้รายการอุปกรณ์ไม่ได้".to_string(),
            ));
        }
        validate_equipment(&input)?;
        self.repo.insert_equipment(job_id, &input).await?;
        self.repo
            .add_history(
                job_id,
                None,
                None,
                "equipment_add",
                actor,
                Some(input.name.trim()),
            )
            .await?;
        self.detail(job_id).await
    }

    pub async fn remove_equipment(
        &self,
        job_id: Uuid,
        equipment_id: Uuid,
        actor: &str,
    ) -> Result<JobDetailView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status.is_terminal() {
            return Err(DomainError::Validation(
                "งานจบแล้ว แก้รายการอุปกรณ์ไม่ได้".to_string(),
            ));
        }
        if !self.repo.delete_equipment(job_id, equipment_id).await? {
            return Err(DomainError::NotFound(format!("equipment {equipment_id}")));
        }
        self.repo
            .add_history(job_id, None, None, "equipment_remove", actor, None)
            .await?;
        self.detail(job_id).await
    }

    // ============================================================== documents
    pub async fn add_document(
        &self,
        job_id: Uuid,
        input: DocumentInput,
        actor: &str,
    ) -> Result<JobDetailView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status.is_terminal() {
            return Err(DomainError::Validation(
                "งานจบแล้ว เพิ่มเอกสารไม่ได้".to_string(),
            ));
        }
        validate_document(&input)?;
        self.repo
            .insert_document(job_id, input.kind.trim(), input.number.trim())
            .await?;
        self.repo
            .add_history(
                job_id,
                None,
                None,
                "document_add",
                actor,
                Some(input.number.trim()),
            )
            .await?;
        self.detail(job_id).await
    }

    pub async fn remove_document(
        &self,
        job_id: Uuid,
        document_id: Uuid,
        actor: &str,
    ) -> Result<JobDetailView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status.is_terminal() {
            return Err(DomainError::Validation("งานจบแล้ว ลบเอกสารไม่ได้".to_string()));
        }
        if !self.repo.delete_document(job_id, document_id).await? {
            return Err(DomainError::NotFound(format!("document {document_id}")));
        }
        self.repo
            .add_history(job_id, None, None, "document_remove", actor, None)
            .await?;
        self.detail(job_id).await
    }

    // ======================================================= vessel equipment
    pub async fn vessel_equipment(
        &self,
        vessel_id: Uuid,
    ) -> Result<Vec<VesselEquipmentView>, DomainError> {
        self.get_vessel(vessel_id).await?;
        Ok(self.repo.list_vessel_equipment(vessel_id).await?)
    }

    pub async fn add_vessel_equipment(
        &self,
        vessel_id: Uuid,
        input: VesselEquipmentInput,
        actor: &str,
    ) -> Result<Vec<VesselEquipmentView>, DomainError> {
        self.get_vessel(vessel_id).await?;
        if input.name.trim().is_empty() {
            return Err(DomainError::Validation("ต้องระบุชื่ออุปกรณ์".to_string()));
        }
        let equipment = EquipmentInput {
            sku_id: None,
            code: input.code,
            name: input.name,
            serial_number: input.serial_number,
            quantity: input.quantity,
            action: Some("install".to_string()),
            note: input.note,
        };
        // เพิ่มด้วยมือ → ไม่ผูกกับใบงาน (job_id = NULL)
        let _ = actor;
        self.repo
            .register_vessel_equipment(vessel_id, None, &equipment, None)
            .await?;
        Ok(self.repo.list_vessel_equipment(vessel_id).await?)
    }

    pub async fn delete_vessel_equipment(
        &self,
        vessel_id: Uuid,
        equipment_id: Uuid,
    ) -> Result<(), DomainError> {
        self.get_vessel(vessel_id).await?;
        if !self
            .repo
            .delete_vessel_equipment(vessel_id, equipment_id)
            .await?
        {
            return Err(DomainError::NotFound(format!(
                "vessel equipment {equipment_id}"
            )));
        }
        Ok(())
    }

    // ============================================================ notifications
    /// กล่องแจ้งเตือนของ *ผู้ใช้คนนี้* (กรองด้วย recipient ไม่ใช่ของทุกคน)
    pub async fn job_notifications(
        &self,
        recipient: &str,
        unread_only: bool,
        limit: Option<i64>,
    ) -> Result<JobNotificationList, DomainError> {
        Ok(self
            .repo
            .list_job_notifications(recipient, unread_only, limit.unwrap_or(50).clamp(1, 200))
            .await?)
    }

    /// อ่านแล้ว — แตะได้เฉพาะแจ้งเตือนของตัวเอง (คนอื่นกดแทนไม่ได้)
    pub async fn mark_notification_read(
        &self,
        id: Uuid,
        recipient: &str,
    ) -> Result<(), DomainError> {
        if !self.repo.mark_notification_read(id, recipient).await? {
            return Err(DomainError::NotFound(format!(
                "notification {id} ของผู้ใช้ {recipient}"
            )));
        }
        Ok(())
    }

    // =============================================================== materials
    /// เบิกวัสดุ/อะไหล่ให้ใบงาน (ตัดสต็อกจริงในธุรกรรมเดียวของ inventory)
    pub async fn issue_materials(
        &self,
        job_id: Uuid,
        cmd: MaterialIssueCommand,
        idempotency_key: Option<String>,
        actor: &str,
    ) -> Result<JobMaterialsView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status.is_terminal() {
            return Err(DomainError::Validation(format!(
                "งานสถานะ {} เบิกวัสดุไม่ได้",
                job.status.as_str()
            )));
        }

        let number = job
            .job_no
            .clone()
            .unwrap_or_else(|| format!("job {job_id}"));
        stock_service::issue_batch(
            self.repo.connection(),
            IssueBatchRequest {
                warehouse_id: cmd.warehouse_id,
                items: cmd
                    .items
                    .into_iter()
                    .map(|item| IssueItemRequest {
                        sku_id: item.sku_id,
                        quantity: item.quantity,
                    })
                    .collect(),
                reason: cmd
                    .reason
                    .unwrap_or_else(|| format!("เบิกวัสดุใบงาน {number}")),
                reference_type: Some(MATERIAL_REFERENCE_TYPE.to_string()),
                reference_id: Some(job_id),
                reference_number: Some(number.clone()),
                notes: cmd.notes,
                // ของออกจากคลังไปที่ Location = เรือของใบงานนี้
                location_type: Some("VESSEL".to_string()),
                location_id: Some(job.vessel_id),
            },
            idempotency_key,
            actor.to_string(),
        )
        .await
        .map_err(stock_error)?;

        self.repo
            .add_history(
                job_id,
                Some(job.status.as_str()),
                Some(job.status.as_str()),
                "issue_materials",
                actor,
                Some(number.as_str()),
            )
            .await?;

        self.materials(job_id).await
    }

    /// คืนวัสดุของใบงาน (เพิ่มสต็อกกลับ, คืนเกินที่เบิกไม่ได้)
    pub async fn return_materials(
        &self,
        job_id: Uuid,
        cmd: MaterialIssueCommand,
        idempotency_key: Option<String>,
        actor: &str,
    ) -> Result<JobMaterialsView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if job.status == JobStatus::Cancel {
            return Err(DomainError::Validation(
                "งานถูกยกเลิกแล้ว คืนวัสดุไม่ได้".to_string(),
            ));
        }

        let number = job
            .job_no
            .clone()
            .unwrap_or_else(|| format!("job {job_id}"));
        stock_service::return_batch(
            self.repo.connection(),
            ReturnBatchRequest {
                warehouse_id: cmd.warehouse_id,
                items: cmd
                    .items
                    .into_iter()
                    .map(|item| IssueItemRequest {
                        sku_id: item.sku_id,
                        quantity: item.quantity,
                    })
                    .collect(),
                reason: cmd.reason.unwrap_or_else(|| format!("คืนวัสดุใบงาน {number}")),
                reference_type: Some(MATERIAL_REFERENCE_TYPE.to_string()),
                reference_id: Some(job_id),
                reference_number: Some(number.clone()),
                notes: cmd.notes,
            },
            idempotency_key,
            actor.to_string(),
        )
        .await
        .map_err(stock_error)?;

        self.repo
            .add_history(
                job_id,
                Some(job.status.as_str()),
                Some(job.status.as_str()),
                "return_materials",
                actor,
                Some(number.as_str()),
            )
            .await?;

        self.materials(job_id).await
    }

    /// วัสดุที่เบิก/คืนของงาน (อ่านจาก ledger)
    pub async fn materials(&self, job_id: Uuid) -> Result<JobMaterialsView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        Ok(self
            .repo
            .job_materials(job_id, job.job_no.as_deref())
            .await?)
    }

    /// เลื่อนนัด (Calendar drag & drop) — เขียน history action=reschedule
    pub async fn schedule_job(
        &self,
        id: Uuid,
        cmd: ScheduleJobCommand,
        actor: &str,
    ) -> Result<JobDetailView, DomainError> {
        let mut job = self.get_job_or_404(id).await?;
        self.ensure_not_suspended(
            job.vessel_id,
            cmd.due_date,
            cmd.end_date,
            cmd.override_suspension,
            "",
        )
        .await?;
        job.reschedule(cmd.due_date, cmd.end_date)?;
        self.repo.persist_job(&job).await?;
        self.repo
            .add_history(
                id,
                Some(job.status.as_str()),
                Some(job.status.as_str()),
                "reschedule",
                actor,
                None,
            )
            .await?;
        self.detail(id).await
    }

    // ================================================================ waivers
    pub async fn add_waiver(
        &self,
        job_id: Uuid,
        cmd: WaiverCommand,
        actor: &str,
    ) -> Result<WaiverView, DomainError> {
        let job = self.get_job_or_404(job_id).await?;
        if !job.status.is_terminal() && job.status != JobStatus::Approve {
            // อนุญาตให้ผ่อนผันได้ตราบใดที่งานยังไม่จบ (ปกติทำตอนติดที่ขั้น approve)
        }
        if cmd.reason.trim().is_empty() {
            return Err(DomainError::Validation("ต้องระบุเหตุผลการผ่อนผัน".to_string()));
        }
        let waiver = self
            .repo
            .insert_waiver(job_id, &cmd.rule, cmd.reason.trim(), actor)
            .await?;
        self.repo
            .add_history(
                job_id,
                Some(job.status.as_str()),
                Some(job.status.as_str()),
                "waive",
                actor,
                Some(cmd.reason.trim()),
            )
            .await?;
        Ok(waiver)
    }

    // ============================================================ suspensions
    pub async fn create_suspension(
        &self,
        vessel_id: Uuid,
        cmd: CreateSuspensionCommand,
        actor: &str,
    ) -> Result<SuspensionView, DomainError> {
        self.get_vessel(vessel_id).await?;
        if cmd.reason.trim().is_empty() {
            return Err(DomainError::Validation("ต้องระบุเหตุผลการระงับ".to_string()));
        }
        if let Some(to) = cmd.to_date {
            if to < cmd.from_date {
                return Err(DomainError::Validation(
                    "to_date ต้องไม่น้อยกว่า from_date".to_string(),
                ));
            }
        }
        Ok(self.repo.insert_suspension(vessel_id, &cmd, actor).await?)
    }

    pub async fn list_suspensions(
        &self,
        vessel_id: Uuid,
    ) -> Result<Vec<SuspensionView>, DomainError> {
        self.get_vessel(vessel_id).await?;
        Ok(self.repo.list_suspensions(vessel_id).await?)
    }

    pub async fn end_suspension(
        &self,
        vessel_id: Uuid,
        suspension_id: Uuid,
        cmd: EndSuspensionCommand,
        actor: &str,
    ) -> Result<SuspensionView, DomainError> {
        self.get_vessel(vessel_id).await?;
        self.repo
            .end_suspension(suspension_id, cmd.end_date, actor)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("suspension {suspension_id}")))
    }

    pub async fn cancel_suspension(
        &self,
        vessel_id: Uuid,
        suspension_id: Uuid,
        actor: &str,
    ) -> Result<(), DomainError> {
        self.get_vessel(vessel_id).await?;
        if !self.repo.cancel_suspension(suspension_id, actor).await? {
            return Err(DomainError::NotFound(format!("suspension {suspension_id}")));
        }
        Ok(())
    }

    /// เรียกจาก background task (ทุก 1 นาที)
    pub async fn run_suspension_scheduler(&self) -> Result<(u64, u64), DomainError> {
        Ok(self.repo.run_suspension_scheduler().await?)
    }

    // ================================================================ helpers
    async fn get_job_or_404(&self, id: Uuid) -> Result<ServiceJob, DomainError> {
        self.repo
            .get_job(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("job {id}")))
    }

    /// กติกา Survey: งานติดตั้งต้องมีงาน Survey ของเรือ+project ที่จบแล้ว หรือมี waiver
    async fn check_survey_gate(&self, job: &ServiceJob) -> Result<(), DomainError> {
        if !job.work_type.requires_survey_gate() {
            return Ok(());
        }
        let vessel = self.get_vessel(job.vessel_id).await?;
        let project = self
            .repo
            .get_project(job.project_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("project {}", job.project_id)))?;

        let required = project.survey_required.unwrap_or(vessel.survey_required);
        if !required {
            return Ok(());
        }
        if self
            .repo
            .has_finished_survey(job.vessel_id, job.project_id)
            .await?
        {
            return Ok(());
        }
        if self.repo.has_waiver(job.id, SURVEY_RULE).await? {
            return Ok(());
        }
        Err(DomainError::SurveyRequired {
            vessel: vessel.name,
        })
    }

    /// การระงับอยู่ที่เรือ: งานที่ทับช่วงระงับจะถูกบล็อก เว้นแต่ override
    async fn ensure_not_suspended(
        &self,
        vessel_id: Uuid,
        due: Option<chrono::NaiveDate>,
        end: Option<chrono::NaiveDate>,
        override_allowed: bool,
        vessel_name: &str,
    ) -> Result<(), DomainError> {
        if override_allowed {
            return Ok(());
        }
        if let Some(suspension) = self
            .repo
            .overlapping_suspension(vessel_id, due, end)
            .await?
        {
            return Err(DomainError::VesselSuspended {
                from: suspension.from_date.to_string(),
                to: suspension
                    .to_date
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| "ไม่กำหนด".to_string()),
            });
        }
        let _ = vessel_name;
        Ok(())
    }

    async fn next_job_no(&self) -> Result<String, DomainError> {
        let year = Utc::now().format("%y").to_string();
        let seq = self.repo.next_sequence("JOB_ORDER", &year).await?;
        Ok(format!("{year}{seq:04}"))
    }

    async fn next_plan_no(&self) -> Result<String, DomainError> {
        let year = Utc::now().format("%y").to_string();
        let seq = self.repo.next_sequence("JOB_PLAN", &year).await?;
        Ok(format!("PL{year}{seq:04}"))
    }

    /// ปีของงานปัจจุบัน (ใช้ใน report)
    pub fn current_year(&self) -> i32 {
        Utc::now().year()
    }
}

const EQUIPMENT_ACTIONS: [&str; 4] = ["install", "remove", "replace", "check"];

fn require_text(value: &str, field: &str) -> Result<(), DomainError> {
    if value.trim().is_empty() {
        return Err(DomainError::Validation(format!("{field} ห้ามว่าง")));
    }
    Ok(())
}

fn trim_opt(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn validate_equipment(item: &EquipmentInput) -> Result<(), DomainError> {
    if item.name.trim().is_empty() {
        return Err(DomainError::Validation("ต้องระบุชื่ออุปกรณ์".to_string()));
    }
    let quantity = item.quantity.unwrap_or(1.0);
    if !quantity.is_finite() || quantity <= 0.0 {
        return Err(DomainError::Validation("จำนวนอุปกรณ์ต้องมากกว่า 0".to_string()));
    }
    let action = item.action.as_deref().unwrap_or("install");
    if !EQUIPMENT_ACTIONS.contains(&action) {
        return Err(DomainError::Validation(format!(
            "action ต้องเป็นหนึ่งใน [{}] (ได้รับ: {action})",
            EQUIPMENT_ACTIONS.join(", ")
        )));
    }
    Ok(())
}

const DOCUMENT_KINDS: [&str; 3] = ["quotation", "po", "contract"];

fn validate_document(document: &DocumentInput) -> Result<(), DomainError> {
    if document.number.trim().is_empty() {
        return Err(DomainError::Validation("ต้องระบุเลขที่เอกสาร".to_string()));
    }
    let kind = document.kind.trim().to_lowercase();
    if !DOCUMENT_KINDS.contains(&kind.as_str()) {
        return Err(DomainError::Validation(format!(
            "kind ต้องเป็นหนึ่งใน [{}] (ได้รับ: {kind})",
            DOCUMENT_KINDS.join(", ")
        )));
    }
    Ok(())
}

/// ตัวช่วยค้นหาใน tree (case-insensitive, substring)
fn matches(needle: &Option<String>, haystacks: &[&str]) -> bool {
    match needle {
        None => true,
        Some(needle) => haystacks
            .iter()
            .any(|value| value.to_lowercase().contains(needle)),
    }
}

/// แปลง error ของ inventory → DomainError (422/400 ที่ผู้เรียกเข้าใจ)
fn stock_error(err: StockError) -> DomainError {
    match err {
        StockError::NotFound(message) => DomainError::NotFound(message),
        other => DomainError::Validation(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equipment_must_have_name_and_positive_quantity() {
        let mut item = EquipmentInput {
            sku_id: None,
            code: None,
            name: "  ".to_string(),
            serial_number: None,
            quantity: Some(1.0),
            action: None,
            note: None,
        };
        assert!(validate_equipment(&item).is_err());

        item.name = "NVR HIK DS-7604".to_string();
        item.quantity = Some(0.0);
        assert!(validate_equipment(&item).is_err());

        item.quantity = Some(2.0);
        item.action = Some("explode".to_string());
        assert!(validate_equipment(&item).is_err());

        item.action = Some("install".to_string());
        validate_equipment(&item).unwrap();
    }

    #[test]
    fn document_kind_and_number_are_validated() {
        let mut doc = DocumentInput {
            kind: "quotation".to_string(),
            number: " ".to_string(),
        };
        assert!(validate_document(&doc).is_err());

        doc.number = "QT-2026-001".to_string();
        doc.kind = "invoice".to_string();
        assert!(validate_document(&doc).is_err());

        doc.kind = " QUOTATION ".to_string();
        validate_document(&doc).unwrap();
    }

    #[test]
    fn trim_opt_drops_blank_strings() {
        assert_eq!(trim_opt(Some("  x  ".to_string())), Some("x".to_string()));
        assert_eq!(trim_opt(Some("   ".to_string())), None);
        assert_eq!(trim_opt(None), None);
    }

    #[test]
    fn job_number_format_matches_legacy() {
        // เลขรัน 2 หลักปี + 4 หลัก (240078)
        let year = "24";
        let seq = 78i64;
        assert_eq!(format!("{year}{seq:04}"), "240078");
    }

    #[test]
    fn plan_number_format() {
        let year = "24";
        let seq = 3i64;
        assert_eq!(format!("PL{year}{seq:04}"), "PL240003");
    }
}
