//! HRM Application Commands

use super::dto::CreateEmployeeDto;
use crate::domain::entity::Employee;
use crate::domain::error::DomainError;

pub struct CreateEmployeeCommand {
    dto: CreateEmployeeDto,
}

impl CreateEmployeeCommand {
    pub fn new(dto: CreateEmployeeDto) -> Self {
        Self { dto }
    }

    pub fn execute(&self) -> Result<Employee, DomainError> {
        Employee::new(
            self.dto.employee_number.clone(),
            self.dto.first_name.clone(),
            self.dto.last_name.clone(),
            self.dto.email.clone(),
            self.dto.department.clone(),
            self.dto.position.clone(),
        )
        .map_err(|e| DomainError::Validation(e.to_string()))
    }
}
