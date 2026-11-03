//! Job Order application service
//!
//! รวม use case ของใบสั่งงานไว้ที่เดียว เพื่อไม่ให้ handler แตะ repository ตรง ๆ
//! (เหมือน module inventory / purchase / hrm) และให้ business rule ถูกบังคับที่จุดเดียว

use uuid::Uuid;

use crate::domain::{
    entity::{JobOrder, JobOrderStatus, Priority},
    DomainError,
};
use crate::infrastructure::PostgresJobOrderRepository;

use super::dto::{CreateJobOrderDto, JobOrderResponse, UpdateJobOrderDto};

pub struct JobOrderService {
    repository: PostgresJobOrderRepository,
}

impl JobOrderService {
    pub fn new(repository: PostgresJobOrderRepository) -> Self {
        Self { repository }
    }

    fn repo_err(error: crate::domain::error::RepositoryError) -> DomainError {
        DomainError::ItemNotFound(error.to_string())
    }

    pub async fn list(&self, status: Option<&str>) -> Result<Vec<JobOrderResponse>, DomainError> {
        let status = match status {
            Some(raw) => Some(JobOrderStatus::parse(raw).ok_or_else(|| {
                DomainError::Validation(format!(
                    "Unknown status '{raw}'. Use pending | in_progress | completed | cancelled"
                ))
            })?),
            None => None,
        };

        let orders = self.repository.list(status).await.map_err(Self::repo_err)?;

        Ok(orders.iter().map(JobOrderResponse::from).collect())
    }

    pub async fn get(&self, id: Uuid) -> Result<JobOrderResponse, DomainError> {
        let order = self
            .repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        Ok(JobOrderResponse::from(&order))
    }

    pub async fn create(&self, dto: CreateJobOrderDto) -> Result<JobOrderResponse, DomainError> {
        let order = JobOrder::with_description(
            dto.order_number.trim().to_string(),
            dto.title,
            dto.description,
            Priority::from_i32(dto.priority),
        )?;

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

    pub async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        self.repository
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::ItemNotFound(id.to_string()))?;

        self.repository.delete(id).await.map_err(Self::repo_err)
    }
}
