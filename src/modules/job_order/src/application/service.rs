//! Job Order application service
//!
//! รวม use case ของใบสั่งงานไว้ที่เดียว เพื่อไม่ให้ handler แตะ repository ตรง ๆ
//! (เหมือน module inventory / purchase / hrm) และให้ business rule ถูกบังคับที่จุดเดียว

use uuid::Uuid;

use common::pagination::{Page, PageQuery};
use inventory::application::stock_service::{
    self, IssueBatchRequest, IssueItemRequest, ReturnBatchRequest, StockError,
};
use sea_orm::DatabaseConnection;

use crate::domain::{
    entity::{JobOrder, JobOrderStatus, Priority},
    DomainError,
};
use crate::infrastructure::PostgresJobOrderRepository;

use super::dto::{
    CreateJobOrderDto, IssueMaterialsDto, IssuedMaterialResponse, JobOrderResponse,
    MaterialIssueResponse, ReturnMaterialsDto, UpdateJobOrderDto,
};

/// reference type ที่บันทึกลง ledger เมื่อเบิกอะไหล่ให้ใบสั่งงาน
pub const REFERENCE_TYPE: &str = "JOB_ORDER";

pub struct JobOrderService {
    repository: PostgresJobOrderRepository,
    /// ต้องมีเพื่อตัดสต็อก (ถ้าไม่มี = โหมดอ่านอย่างเดียว/tests)
    db: Option<DatabaseConnection>,
}

impl JobOrderService {
    pub fn new(repository: PostgresJobOrderRepository) -> Self {
        Self {
            repository,
            db: None,
        }
    }

    /// service ที่ตัดสต็อกได้ (ใช้ใน production)
    pub fn with_stock(repository: PostgresJobOrderRepository, db: DatabaseConnection) -> Self {
        Self {
            repository,
            db: Some(db),
        }
    }

    fn stock_error(error: StockError) -> DomainError {
        DomainError::Validation(error.to_string())
    }

    /// เติม `assignee_name` ให้ response (query ชื่อพนักงานครั้งเดียวต่อชุด)
    async fn fill_assignee_names(
        &self,
        orders: &[JobOrder],
        responses: &mut [JobOrderResponse],
    ) -> Result<(), DomainError> {
        let ids: Vec<Uuid> = orders
            .iter()
            .filter_map(|order| order.assignee_id)
            .collect();
        if ids.is_empty() {
            return Ok(());
        }

        let names = self
            .repository
            .employee_names(ids)
            .await
            .map_err(Self::repo_err)?;

        for (order, response) in orders.iter().zip(responses.iter_mut()) {
            response.assignee_name = order.assignee_id.and_then(|id| names.get(&id).cloned());
        }
        Ok(())
    }

    /// พนักงานที่มอบหมายงานได้
    pub async fn assignable_employees(
        &self,
    ) -> Result<Vec<crate::application::dto::AssignableEmployeeResponse>, DomainError> {
        let rows = self
            .repository
            .assignable_employees()
            .await
            .map_err(Self::repo_err)?;

        Ok(rows
            .into_iter()
            .map(|(id, employee_number, full_name)| {
                crate::application::dto::AssignableEmployeeResponse {
                    id,
                    employee_number,
                    full_name,
                }
            })
            .collect())
    }

    fn repo_err(error: crate::domain::error::RepositoryError) -> DomainError {
        DomainError::ItemNotFound(error.to_string())
    }

    pub async fn list(
        &self,
        status: Option<&str>,
        page: PageQuery,
    ) -> Result<Page<JobOrderResponse>, DomainError> {
        let status = match status {
            Some(raw) => Some(JobOrderStatus::parse(raw).ok_or_else(|| {
                DomainError::Validation(format!(
                    "Unknown status '{raw}'. Use pending | in_progress | completed | cancelled"
                ))
            })?),
            None => None,
        };

        let pagination = page.pagination();
        let (orders, total) = self
            .repository
            .list(status, pagination.offset(), pagination.limit())
            .await
            .map_err(Self::repo_err)?;

        let mut responses: Vec<JobOrderResponse> =
            orders.iter().map(JobOrderResponse::from).collect();
        self.fill_assignee_names(&orders, &mut responses).await?;

        Ok(Page::new(responses, total, pagination))
    }

    pub async fn get(&self, id: Uuid) -> Result<JobOrderResponse, DomainError> {
        let order = self
            .repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        let mut responses = vec![JobOrderResponse::from(&order)];
        self.fill_assignee_names(std::slice::from_ref(&order), &mut responses)
            .await?;
        Ok(responses.remove(0))
    }

    pub async fn create(&self, dto: CreateJobOrderDto) -> Result<JobOrderResponse, DomainError> {
        let mut order = JobOrder::with_description(
            dto.order_number.trim().to_string(),
            dto.title,
            dto.description,
            Priority::from_i32(dto.priority),
        )?;

        if dto.assignee_id.is_some() || dto.due_date.is_some() {
            order.update_details(
                order.title.clone(),
                order.description.clone(),
                order.priority,
                dto.assignee_id,
                dto.due_date,
            )?;
        }

        // เลขที่ใบสั่งงานต้องไม่ซ้ำ (unique ที่ DB → 409 จาก handler)
        if self
            .repository
            .find_by_order_number(&order.order_number)
            .await
            .map_err(Self::repo_err)?
            .is_some()
        {
            return Err(DomainError::Validation(format!(
                "Job order number '{}' already exists",
                order.order_number
            )));
        }

        self.repository.save(&order).await.map_err(Self::repo_err)?;
        Ok(JobOrderResponse::from(&order))
    }

    pub async fn update(
        &self,
        id: Uuid,
        dto: UpdateJobOrderDto,
    ) -> Result<JobOrderResponse, DomainError> {
        let mut order = self
            .repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        order.update_details(
            dto.title.unwrap_or_else(|| order.title.clone()),
            dto.description.or_else(|| order.description.clone()),
            dto.priority
                .map(Priority::from_i32)
                .unwrap_or(order.priority),
            dto.assignee_id.or(order.assignee_id),
            dto.due_date.or(order.due_date),
        )?;

        self.repository
            .update(&order)
            .await
            .map_err(Self::repo_err)?;

        Ok(JobOrderResponse::from(&order))
    }

    /// เปลี่ยนสถานะตาม state machine ที่ domain กำหนด
    /// (pending → in_progress → completed, และ pending|in_progress → cancelled)
    pub async fn change_status(
        &self,
        id: Uuid,
        status: &str,
    ) -> Result<JobOrderResponse, DomainError> {
        let mut order = self
            .repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        let new_status = JobOrderStatus::parse(status).ok_or_else(|| {
            DomainError::Validation(format!(
                "Unknown status '{status}'. Use pending | in_progress | completed | cancelled"
            ))
        })?;

        order.change_status(new_status)?;
        self.repository
            .update(&order)
            .await
            .map_err(Self::repo_err)?;

        Ok(JobOrderResponse::from(&order))
    }

    /// เบิกอะไหล่ให้ใบสั่งงาน: ตัดสต็อกจริงผ่าน inventory (ledger อ้าง JOB_ORDER)
    ///
    /// ทำในธุรกรรมเดียวของ inventory → ถ้ารายการใดไม่พอ ไม่มีอะไรถูกตัดเลย
    /// งานที่ปิด/ยกเลิกแล้วเบิกไม่ได้
    pub async fn issue_materials(
        &self,
        id: Uuid,
        dto: IssueMaterialsDto,
        idempotency_key: Option<String>,
        actor: String,
    ) -> Result<Vec<IssuedMaterialResponse>, DomainError> {
        let db = self.db.as_ref().ok_or_else(|| {
            DomainError::Validation(
                "Stock integration is not enabled for this instance".to_string(),
            )
        })?;

        let order = self
            .repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        if matches!(
            order.status,
            JobOrderStatus::Completed | JobOrderStatus::Cancelled
        ) {
            return Err(DomainError::Validation(format!(
                "Cannot issue materials for a {} job order",
                order.status.as_str()
            )));
        }

        let balances = stock_service::issue_batch(
            db,
            IssueBatchRequest {
                warehouse_id: dto.warehouse_id,
                items: dto
                    .items
                    .into_iter()
                    .map(|item| IssueItemRequest {
                        sku_id: item.sku_id,
                        quantity: item.quantity,
                    })
                    .collect(),
                reason: dto
                    .reason
                    .unwrap_or_else(|| format!("Job order {}", order.order_number)),
                reference_type: Some(REFERENCE_TYPE.to_string()),
                reference_id: Some(order.id),
                reference_number: Some(order.order_number.clone()),
                notes: dto.notes,
            },
            idempotency_key,
            actor,
        )
        .await
        .map_err(Self::stock_error)?;

        Ok(balances
            .into_iter()
            .map(|balance| IssuedMaterialResponse {
                sku_id: balance.inventory.sku_id,
                sku_code: balance.sku_code,
                sku_name: balance.sku_name,
                warehouse_code: balance.warehouse_code,
                quantity_after: balance.inventory.quantity,
            })
            .collect())
    }

    /// คืนอะไหล่ของใบสั่งงาน (เพิ่มสต็อกกลับ) — คืนเกินที่เบิกไปไม่ได้
    pub async fn return_materials(
        &self,
        id: Uuid,
        dto: ReturnMaterialsDto,
        idempotency_key: Option<String>,
        actor: String,
    ) -> Result<Vec<IssuedMaterialResponse>, DomainError> {
        let db = self.db.as_ref().ok_or_else(|| {
            DomainError::Validation(
                "Stock integration is not enabled for this instance".to_string(),
            )
        })?;

        let order = self
            .repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        if order.status == JobOrderStatus::Cancelled {
            return Err(DomainError::Validation(
                "Cannot return materials for a cancelled job order".to_string(),
            ));
        }

        let balances = stock_service::return_batch(
            db,
            ReturnBatchRequest {
                warehouse_id: dto.warehouse_id,
                items: dto
                    .items
                    .into_iter()
                    .map(|item| IssueItemRequest {
                        sku_id: item.sku_id,
                        quantity: item.quantity,
                    })
                    .collect(),
                reason: dto
                    .reason
                    .unwrap_or_else(|| format!("Job order {} (return)", order.order_number)),
                reference_type: Some(REFERENCE_TYPE.to_string()),
                reference_id: Some(order.id),
                reference_number: Some(order.order_number.clone()),
                notes: dto.notes,
            },
            idempotency_key,
            actor,
        )
        .await
        .map_err(Self::stock_error)?;

        Ok(balances
            .into_iter()
            .map(|balance| IssuedMaterialResponse {
                sku_id: balance.inventory.sku_id,
                sku_code: balance.sku_code,
                sku_name: balance.sku_name,
                warehouse_code: balance.warehouse_code,
                quantity_after: balance.inventory.quantity,
            })
            .collect())
    }

    /// อะไหล่ที่เบิกไปแล้วของใบสั่งงาน (อ่านจาก ledger)
    pub async fn list_materials(
        &self,
        id: Uuid,
    ) -> Result<Vec<MaterialIssueResponse>, DomainError> {
        let db = self.db.as_ref().ok_or_else(|| {
            DomainError::Validation(
                "Stock integration is not enabled for this instance".to_string(),
            )
        })?;

        // ต้องมีใบสั่งงานจริงก่อน (404 ถ้าไม่พบ)
        self.repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        let rows = stock_service::list_issues_by_reference(db, REFERENCE_TYPE, id)
            .await
            .map_err(Self::stock_error)?;

        Ok(rows
            .into_iter()
            .map(|row| MaterialIssueResponse {
                transaction_id: row.id,
                transaction_number: row.transaction_number,
                transaction_type: row.transaction_type,
                sku_id: row.sku_id,
                warehouse_id: row.warehouse_id,
                quantity: row.quantity.abs(),
                notes: row.notes,
                created_by: row.created_by,
                created_at: row.created_at.to_string(),
            })
            .collect())
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        self.repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        self.repository.delete(id).await.map_err(Self::repo_err)
    }
}
