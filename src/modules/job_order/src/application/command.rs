//! Command Handlers

use super::dto::CreateJobOrderDto;
use crate::domain::{entity::Priority, DomainError, JobOrder};

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("Validation: {0}")]
    Validation(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

impl From<DomainError> for CommandError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::ItemNotFound(id) => CommandError::NotFound(id),
            DomainError::InvalidTitle => CommandError::Validation("Invalid title".to_string()),
            DomainError::InvalidStatusTransition => {
                CommandError::Validation("Invalid status transition".to_string())
            }
            DomainError::Validation(msg) => CommandError::Validation(msg),
            DomainError::Duplicate(msg) => CommandError::Validation(msg),
        }
    }
}

pub struct CreateJobOrderCommand {
    pub dto: CreateJobOrderDto,
}

impl CreateJobOrderCommand {
    pub fn new(dto: CreateJobOrderDto) -> Self {
        Self { dto }
    }

    pub fn execute(&self) -> Result<JobOrder, CommandError> {
        let priority = Priority::from(&self.dto);
        JobOrder::with_description(
            self.dto.order_number.clone(),
            self.dto.title.clone(),
            self.dto.description.clone(),
            priority,
        )
        .map_err(CommandError::from)
    }
}
