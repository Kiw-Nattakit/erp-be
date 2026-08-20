//! Data Transfer Objects

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::{entity::{JobOrder, Priority, JobOrderStatus}, DomainError};

#[derive(Debug, Clone, Deserialize)]
pub struct CreateJobOrderDto {
    pub order_number: String,
    pub title: String,
    pub priority: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobOrderResponse {
    pub id: Uuid,
    pub order_number: String,
    pub title: String,
    pub status: String,
    pub priority: i32,
}

impl From<&JobOrder> for JobOrderResponse {
    fn from(order: &JobOrder) -> Self {
        Self {
            id: order.id,
            order_number: order.order_number.clone(),
            title: order.title.clone(),
            status: order.status.as_str().to_string(),
            priority: order.priority as i32,
        }
    }
}

impl From<&CreateJobOrderDto> for Priority {
    fn from(dto: &CreateJobOrderDto) -> Self {
        match dto.priority {
            0 => Priority::Low,
            1 => Priority::Normal,
            2 => Priority::High,
            _ => Priority::Critical,
        }
    }
}
