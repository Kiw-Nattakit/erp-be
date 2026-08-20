//! Employee Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmployeeStatus {
    Active,
    Inactive,
    OnLeave,
    Terminated,
}

impl Default for EmployeeStatus {
    fn default() -> Self {
        EmployeeStatus::Active
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Employee {
    pub id: Uuid,
    pub employee_number: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub department: String,
    pub position: String,
    pub status: EmployeeStatus,
    pub hire_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Employee {
    pub fn new(
        employee_number: String,
        first_name: String,
        last_name: String,
        email: String,
        department: String,
        position: String,
    ) -> Result<Self, &'static str> {
        if first_name.is_empty() {
            return Err("First name cannot be empty");
        }
        if last_name.is_empty() {
            return Err("Last name cannot be empty");
        }
        if email.is_empty() || !email.contains('@') {
            return Err("Invalid email address");
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            employee_number,
            first_name,
            last_name,
            email,
            department,
            position,
            status: EmployeeStatus::Active,
            hire_date: now,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_employee() {
        let employee = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "john.doe@company.com".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        );

        assert!(employee.is_ok());
        let emp = employee.unwrap();
        assert_eq!(emp.full_name(), "John Doe");
        assert!(matches!(emp.status, EmployeeStatus::Active));
    }

    #[test]
    fn test_invalid_email() {
        let employee = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "invalid-email".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        );

        assert!(employee.is_err());
    }

    #[test]
    fn test_empty_first_name() {
        let employee = Employee::new(
            "EMP001".to_string(),
            "".to_string(),
            "Doe".to_string(),
            "john@company.com".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        );

        assert!(employee.is_err());
    }
}
