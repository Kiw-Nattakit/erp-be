//! Service Job Order domain — entity + state machine + กติกาธุรกิจ
//!
//! สถานะ (ตกลงกับผู้ใช้แล้ว): `planned → created → verify → approve → wait → completed`
//! (`fixed`/`done` ของระบบเดิมถูกรวมเป็น `completed`) + `cancel`
//!
//! ทุก transition อยู่ใน [`ServiceJob::transition`] ที่เดียว เพื่อให้ API และเทสต์
//! ใช้กติกาเดียวกัน

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;

/// สถานะของใบงาน/แผนงาน
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    /// แผนงาน (ยังไม่มีเลขใบงาน)
    Planned,
    /// สร้างใบงานแล้ว — "Add Service"
    Created,
    /// รอผู้ตรวจสอบ
    Verify,
    /// รออนุมัติ
    Approve,
    /// อนุมัติแล้ว/กำลังทำงานหน้างาน — "In Progress"
    Wait,
    /// ปิดงานแล้ว (ต้องมีไฟล์แนบ)
    Completed,
    /// ยกเลิก
    Cancel,
}

impl JobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            JobStatus::Planned => "planned",
            JobStatus::Created => "created",
            JobStatus::Verify => "verify",
            JobStatus::Approve => "approve",
            JobStatus::Wait => "wait",
            JobStatus::Completed => "completed",
            JobStatus::Cancel => "cancel",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "planned" => Some(JobStatus::Planned),
            "created" => Some(JobStatus::Created),
            "verify" => Some(JobStatus::Verify),
            "approve" => Some(JobStatus::Approve),
            "wait" => Some(JobStatus::Wait),
            "completed" | "fixed" | "done" => Some(JobStatus::Completed),
            "cancel" | "cancelled" | "canceled" => Some(JobStatus::Cancel),
            _ => None,
        }
    }

    /// สถานะที่จบแล้ว (แก้ไข/ตีกลับไม่ได้)
    pub fn is_terminal(&self) -> bool {
        matches!(self, JobStatus::Completed | JobStatus::Cancel)
    }
}

/// ประเภทงาน (ของเดิม `ves_maintenance`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkType {
    Survey,
    Installation,
    Uninstall,
    PreventiveMaintenance,
    CorrectiveMaintenance,
}

impl WorkType {
    pub fn as_str(&self) -> &'static str {
        match self {
            WorkType::Survey => "survey",
            WorkType::Installation => "installation",
            WorkType::Uninstall => "uninstall",
            WorkType::PreventiveMaintenance => "preventive_maintenance",
            WorkType::CorrectiveMaintenance => "corrective_maintenance",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "survey" => Some(WorkType::Survey),
            "installation" | "install" => Some(WorkType::Installation),
            "uninstall" => Some(WorkType::Uninstall),
            "preventive_maintenance" | "pm" => Some(WorkType::PreventiveMaintenance),
            "corrective_maintenance" | "cm" => Some(WorkType::CorrectiveMaintenance),
            _ => None,
        }
    }

    /// งานติดตั้งต้องผ่าน Survey ก่อน (ถ้าเรือ/โปรเจกต์กำหนดว่า required)
    pub fn requires_survey_gate(&self) -> bool {
        matches!(self, WorkType::Installation)
    }
}

/// การกระทำที่ทำให้สถานะเปลี่ยน
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobAction {
    /// created → verify
    Submit,
    /// verify → approve
    Verify,
    /// approve → wait
    Approve,
    /// wait → completed (ต้องมีไฟล์แนบ)
    Complete,
    /// verify|approve|wait → created (ตีกลับ)
    Return,
    /// สถานะใดก็ได้ที่ยังไม่จบ → cancel
    Cancel,
}

impl JobAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            JobAction::Submit => "submit",
            JobAction::Verify => "verify",
            JobAction::Approve => "approve",
            JobAction::Complete => "complete",
            JobAction::Return => "return",
            JobAction::Cancel => "cancel",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceJob {
    pub id: Uuid,
    pub plan_no: Option<String>,
    pub job_no: Option<String>,
    pub project_id: Uuid,
    pub vessel_id: Uuid,
    pub group_id: Uuid,
    pub work_type: WorkType,
    pub status: JobStatus,
    pub priority: i16,
    pub description: Option<String>,
    pub remark: Option<String>,
    /// ท่าเรือที่นัด (ของเดิมเก็บต่อใบงาน)
    pub port_name: Option<String>,
    pub port_province: Option<String>,
    /// ผู้ติดต่อบนเรือที่ใช้ในใบงานนี้
    pub contact_id: Option<Uuid>,
    pub due_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub eta: Option<DateTime<Utc>>,
    pub etd: Option<DateTime<Utc>>,
    pub return_count: i32,
    /// monthly | quarterly | semiannual | annual
    pub recurrence_rule: Option<String>,
    pub recurrence_until: Option<NaiveDate>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ServiceJob {
    /// สร้างใบงานใหม่ (ยังไม่บันทึก) — job_no มาจาก document_sequences
    #[allow(clippy::too_many_arguments)]
    pub fn new_job(
        job_no: String,
        project_id: Uuid,
        vessel_id: Uuid,
        group_id: Uuid,
        work_type: WorkType,
        description: Option<String>,
        due_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
        created_by: String,
    ) -> Result<Self, DomainError> {
        Self::validate_dates(due_date, end_date)?;
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            plan_no: None,
            job_no: Some(job_no),
            project_id,
            vessel_id,
            group_id,
            work_type,
            status: JobStatus::Created,
            priority: 1,
            description: normalise(description),
            remark: None,
            port_name: None,
            port_province: None,
            contact_id: None,
            due_date,
            end_date,
            eta: None,
            etd: None,
            return_count: 0,
            recurrence_rule: None,
            recurrence_until: None,
            created_by,
            created_at: now,
            updated_at: now,
        })
    }

    /// สร้างแผนงาน (planned) — ยังไม่มีเลขใบงาน
    #[allow(clippy::too_many_arguments)]
    pub fn new_plan(
        plan_no: String,
        project_id: Uuid,
        vessel_id: Uuid,
        group_id: Uuid,
        work_type: WorkType,
        description: Option<String>,
        due_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
        created_by: String,
    ) -> Result<Self, DomainError> {
        let mut job = Self::new_job(
            String::new(),
            project_id,
            vessel_id,
            group_id,
            work_type,
            description,
            due_date,
            end_date,
            created_by,
        )?;
        job.job_no = None;
        job.plan_no = Some(plan_no);
        job.status = JobStatus::Planned;
        Ok(job)
    }

    fn validate_dates(due: Option<NaiveDate>, end: Option<NaiveDate>) -> Result<(), DomainError> {
        if let (Some(due), Some(end)) = (due, end) {
            if end < due {
                return Err(DomainError::Validation(
                    "end_date ต้องไม่น้อยกว่า due_date".to_string(),
                ));
            }
        }
        Ok(())
    }

    /// ตรวจว่าปิดงานได้หรือไม่ — ต้องมีไฟล์แนบอย่างน้อย 1 ไฟล์
    pub fn ensure_can_complete(&self, attachment_count: usize) -> Result<(), DomainError> {
        if self.status != JobStatus::Wait {
            return Err(DomainError::InvalidTransition {
                from: self.status.as_str().to_string(),
                to: JobStatus::Completed.as_str().to_string(),
            });
        }
        if attachment_count == 0 {
            return Err(DomainError::AttachmentRequired);
        }
        Ok(())
    }

    /// เปลี่ยนสถานะตาม state machine
    pub fn transition(&mut self, action: JobAction) -> Result<JobStatus, DomainError> {
        let next = match (self.status, action) {
            (JobStatus::Created, JobAction::Submit) => JobStatus::Verify,
            (JobStatus::Verify, JobAction::Verify) => JobStatus::Approve,
            (JobStatus::Approve, JobAction::Approve) => JobStatus::Wait,
            (JobStatus::Wait, JobAction::Complete) => JobStatus::Completed,
            (JobStatus::Verify | JobStatus::Approve | JobStatus::Wait, JobAction::Return) => {
                self.return_count += 1;
                JobStatus::Created
            }
            (status, JobAction::Cancel) if !status.is_terminal() => JobStatus::Cancel,
            (from, action) => {
                return Err(DomainError::InvalidTransition {
                    from: from.as_str().to_string(),
                    to: action.as_str().to_string(),
                })
            }
        };

        self.status = next;
        self.updated_at = Utc::now();
        Ok(next)
    }

    /// แผนงาน → ใบงานจริง (ได้เลขใบงาน + เริ่มที่สถานะ created)
    pub fn convert_plan(&mut self, job_no: String) -> Result<(), DomainError> {
        if self.status != JobStatus::Planned {
            return Err(DomainError::InvalidTransition {
                from: self.status.as_str().to_string(),
                to: JobStatus::Created.as_str().to_string(),
            });
        }
        if job_no.trim().is_empty() {
            return Err(DomainError::Validation("job_no ว่างไม่ได้".to_string()));
        }
        self.job_no = Some(job_no);
        self.status = JobStatus::Created;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// จำนวนเดือนต่อรอบของ recurrence rule
    pub fn recurrence_months(rule: &str) -> Option<u32> {
        match rule.trim().to_lowercase().as_str() {
            "monthly" => Some(1),
            "quarterly" => Some(3),
            "semiannual" => Some(6),
            "annual" => Some(12),
            _ => None,
        }
    }

    pub fn set_recurrence(
        &mut self,
        rule: Option<String>,
        until: Option<NaiveDate>,
    ) -> Result<(), DomainError> {
        let rule = rule
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty());
        match &rule {
            Some(value) if Self::recurrence_months(value).is_none() => {
                return Err(DomainError::Validation(format!(
                    "recurrence_rule ต้องเป็น monthly|quarterly|semiannual|annual (ได้รับ: {value})"
                )));
            }
            _ => {}
        }
        if let (Some(until), Some(due)) = (until, self.due_date) {
            if until < due {
                return Err(DomainError::Validation(
                    "recurrence_until ต้องไม่น้อยกว่าวันเริ่มงาน".to_string(),
                ));
            }
        }
        self.recurrence_rule = rule;
        self.recurrence_until = until;
        Ok(())
    }

    /// วันนัดของรอบถัดไป (month-end ปลอดภัย: 31 Jan + 1 เดือน = 28/29 Feb)
    pub fn recurrence_next_date(date: NaiveDate, rule: &str) -> Option<NaiveDate> {
        let months = Self::recurrence_months(rule)?;
        date.checked_add_months(chrono::Months::new(months))
    }

    /// ต้นทุนของบรรทัดวัสดุ (quantity × unit_cost, 0 เมื่อยังไม่ตั้งราคา)
    pub fn material_line_cost(quantity: f64, unit_cost: Option<f64>) -> f64 {
        let unit_cost = unit_cost.unwrap_or(0.0);
        if !quantity.is_finite() || !unit_cost.is_finite() {
            return 0.0;
        }
        quantity.abs() * unit_cost
    }

    pub fn reschedule(
        &mut self,
        due_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
    ) -> Result<(), DomainError> {
        if self.status.is_terminal() {
            return Err(DomainError::InvalidTransition {
                from: self.status.as_str().to_string(),
                to: "reschedule".to_string(),
            });
        }
        Self::validate_dates(due_date, end_date)?;
        self.due_date = due_date;
        self.end_date = end_date;
        self.updated_at = Utc::now();
        Ok(())
    }
}

fn normalise(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> ServiceJob {
        ServiceJob::new_job(
            "240001".to_string(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            WorkType::Survey,
            Some("survey".to_string()),
            None,
            None,
            "tester".to_string(),
        )
        .unwrap()
    }

    #[test]
    fn full_happy_path() {
        let mut j = job();
        assert_eq!(j.status, JobStatus::Created);
        j.transition(JobAction::Submit).unwrap();
        j.transition(JobAction::Verify).unwrap();
        j.transition(JobAction::Approve).unwrap();
        assert_eq!(j.status, JobStatus::Wait);
        j.ensure_can_complete(2).unwrap();
        j.transition(JobAction::Complete).unwrap();
        assert_eq!(j.status, JobStatus::Completed);
        assert!(j.status.is_terminal());
    }

    #[test]
    fn complete_requires_attachment() {
        let mut j = job();
        j.transition(JobAction::Submit).unwrap();
        j.transition(JobAction::Verify).unwrap();
        j.transition(JobAction::Approve).unwrap();
        assert!(matches!(
            j.ensure_can_complete(0),
            Err(DomainError::AttachmentRequired)
        ));
        assert_eq!(j.status, JobStatus::Wait);
    }

    #[test]
    fn invalid_transition_is_rejected() {
        let mut j = job();
        assert!(matches!(
            j.transition(JobAction::Approve),
            Err(DomainError::InvalidTransition { .. })
        ));
        assert!(matches!(
            j.transition(JobAction::Complete),
            Err(DomainError::InvalidTransition { .. })
        ));
    }

    #[test]
    fn return_goes_back_to_created_and_counts() {
        let mut j = job();
        j.transition(JobAction::Submit).unwrap();
        j.transition(JobAction::Return).unwrap();
        assert_eq!(j.status, JobStatus::Created);
        assert_eq!(j.return_count, 1);
    }

    #[test]
    fn cancel_from_any_open_state_but_not_after_finish() {
        let mut j = job();
        j.transition(JobAction::Submit).unwrap();
        j.transition(JobAction::Cancel).unwrap();
        assert_eq!(j.status, JobStatus::Cancel);
        assert!(j.transition(JobAction::Submit).is_err());
    }

    #[test]
    fn plan_has_no_job_number_until_converted() {
        let mut p = ServiceJob::new_plan(
            "PL000001".to_string(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            WorkType::PreventiveMaintenance,
            None,
            None,
            None,
            "tester".to_string(),
        )
        .unwrap();
        assert!(p.job_no.is_none());
        assert_eq!(p.status, JobStatus::Planned);
        p.convert_plan("240007".to_string()).unwrap();
        assert_eq!(p.job_no.as_deref(), Some("240007"));
        assert_eq!(p.status, JobStatus::Created);
        // แปลงซ้ำไม่ได้
        assert!(p.convert_plan("240008".to_string()).is_err());
    }

    #[test]
    fn dates_must_be_ordered() {
        let due = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 5, 9).unwrap();
        let err = ServiceJob::new_job(
            "240002".to_string(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            WorkType::Survey,
            None,
            Some(due),
            Some(end),
            "tester".to_string(),
        );
        assert!(err.is_err());
    }

    #[test]
    fn recurrence_rule_maps_to_months() {
        assert_eq!(ServiceJob::recurrence_months("monthly"), Some(1));
        assert_eq!(ServiceJob::recurrence_months("Quarterly"), Some(3));
        assert_eq!(ServiceJob::recurrence_months(" semiannual "), Some(6));
        assert_eq!(ServiceJob::recurrence_months("ANNUAL"), Some(12));
        assert_eq!(ServiceJob::recurrence_months("weekly"), None);
        assert_eq!(ServiceJob::recurrence_months(""), None);
    }

    #[test]
    fn set_recurrence_rejects_invalid_rule_and_bad_until() {
        let due = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let mut job = ServiceJob::new_job(
            "260001".to_string(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            WorkType::PreventiveMaintenance,
            None,
            Some(due),
            None,
            "tester".to_string(),
        )
        .unwrap();

        assert!(job
            .set_recurrence(Some("every_week".to_string()), None)
            .is_err());
        assert!(job
            .set_recurrence(
                Some("monthly".to_string()),
                Some(NaiveDate::from_ymd_opt(2025, 12, 31).unwrap())
            )
            .is_err());

        // ตัวพิมพ์/ช่องว่าง normalize, ค่าว่าง = งานครั้งเดียว
        job.set_recurrence(Some("  Monthly ".to_string()), Some(due))
            .unwrap();
        assert_eq!(job.recurrence_rule.as_deref(), Some("monthly"));
        job.set_recurrence(Some("   ".to_string()), None).unwrap();
        assert_eq!(job.recurrence_rule, None);
    }

    #[test]
    fn next_occurrence_uses_rule_and_clamps_month_end() {
        let jan31 = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        assert_eq!(
            ServiceJob::recurrence_next_date(jan31, "monthly"),
            NaiveDate::from_ymd_opt(2026, 2, 28)
        );
        assert_eq!(
            ServiceJob::recurrence_next_date(jan31, "quarterly"),
            NaiveDate::from_ymd_opt(2026, 4, 30)
        );
        assert_eq!(
            ServiceJob::recurrence_next_date(jan31, "annual"),
            NaiveDate::from_ymd_opt(2027, 1, 31)
        );
        assert_eq!(ServiceJob::recurrence_next_date(jan31, "daily"), None);
    }

    #[test]
    fn material_cost_is_quantity_times_snapshot_price() {
        assert_eq!(ServiceJob::material_line_cost(3.0, Some(12.5)), 37.5);
        // คืนของเป็นค่าลบใน ledger → ต้นทุนต้องเป็นบวก
        assert_eq!(ServiceJob::material_line_cost(-2.0, Some(10.0)), 20.0);
        assert_eq!(ServiceJob::material_line_cost(4.0, None), 0.0);
        assert_eq!(ServiceJob::material_line_cost(f64::NAN, Some(10.0)), 0.0);
    }
}
