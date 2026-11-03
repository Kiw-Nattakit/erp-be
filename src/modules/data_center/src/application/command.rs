//! Command Handlers

use super::dto::CreateDataCenterDto;
use crate::domain::{DataCenter, DomainError};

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
            other => CommandError::Validation(other.to_string()),
        }
    }
}

pub struct CreateDataCenterCommand {
    pub dto: CreateDataCenterDto,
}

impl CreateDataCenterCommand {
    pub fn new(dto: CreateDataCenterDto) -> Self {
        Self { dto }
    }

    pub fn execute(&self) -> Result<DataCenter, CommandError> {
        DataCenter::new(
            self.dto.name.clone(),
            self.dto.location.clone(),
            self.dto.capacity,
        )
        .map_err(CommandError::from)
    }
}
