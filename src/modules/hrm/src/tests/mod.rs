//! Unit Tests for HRM Module

#[cfg(test)]
mod domain_tests {
    use crate::domain::entity::{Employee, EmployeeStatus};

    #[test]
    fn test_create_valid_employee() {
        let result = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "john.doe@company.com".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        );

        assert!(result.is_ok());
        let emp = result.unwrap();
        assert_eq!(emp.employee_number, "EMP001");
        assert_eq!(emp.full_name(), "John Doe");
        assert!(matches!(emp.status, EmployeeStatus::Active));
    }

    #[test]
    fn test_create_employee_empty_first_name() {
        let result = Employee::new(
            "EMP001".to_string(),
            "".to_string(),
            "Doe".to_string(),
            "john@company.com".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("First name"));
    }

    #[test]
    fn test_create_employee_empty_last_name() {
        let result = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "".to_string(),
            "john@company.com".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Last name"));
    }

    #[test]
    fn test_create_employee_invalid_email_no_at() {
        let result = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "invalid-email".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("email"));
    }

    #[test]
    fn test_create_employee_invalid_email_no_domain() {
        let result = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "john@".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_employee_full_name() {
        let emp = Employee::new(
            "EMP001".to_string(),
            "Jane".to_string(),
            "Smith".to_string(),
            "jane@company.com".to_string(),
            "HR".to_string(),
            "Manager".to_string(),
        ).unwrap();

        assert_eq!(emp.full_name(), "Jane Smith");
    }

    #[test]
    fn test_employee_default_status() {
        let emp = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "john@company.com".to_string(),
            "IT".to_string(),
            "Admin".to_string(),
        ).unwrap();

        assert!(matches!(emp.status, EmployeeStatus::Active));
    }

    #[test]
    fn test_employee_id_is_uuid() {
        let emp = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "john@company.com".to_string(),
            "IT".to_string(),
            "Admin".to_string(),
        ).unwrap();

        assert!(!emp.id.is_nil());
    }

    #[test]
    fn test_employee_timestamps() {
        let emp = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "john@company.com".to_string(),
            "IT".to_string(),
            "Admin".to_string(),
        ).unwrap();

        assert!(emp.hire_date <= chrono::Utc::now());
        assert!(emp.created_at <= chrono::Utc::now());
        assert!(emp.updated_at <= chrono::Utc::now());
    }
}

#[cfg(test)]
mod application_tests {
    use crate::application::dto::{CreateEmployeeDto, EmployeeResponse};
    use crate::application::command::CreateEmployeeCommand;
    use crate::domain::entity::Employee;

    #[test]
    fn test_create_employee_dto() {
        let dto = CreateEmployeeDto {
            employee_number: "EMP001".to_string(),
            first_name: "John".to_string(),
            last_name: "Doe".to_string(),
            email: "john@company.com".to_string(),
            department: "Engineering".to_string(),
            position: "Developer".to_string(),
        };

        assert_eq!(dto.employee_number, "EMP001");
        assert_eq!(dto.first_name, "John");
    }

    #[test]
    fn test_create_employee_command() {
        let dto = CreateEmployeeDto {
            employee_number: "EMP001".to_string(),
            first_name: "John".to_string(),
            last_name: "Doe".to_string(),
            email: "john@company.com".to_string(),
            department: "Engineering".to_string(),
            position: "Developer".to_string(),
        };

        let command = CreateEmployeeCommand::new(dto);
        let result = command.execute();

        assert!(result.is_ok());
        let emp = result.unwrap();
        assert_eq!(emp.first_name, "John");
    }

    #[test]
    fn test_create_employee_command_validation() {
        let dto = CreateEmployeeDto {
            employee_number: "EMP001".to_string(),
            first_name: "".to_string(),
            last_name: "Doe".to_string(),
            email: "invalid".to_string(),
            department: "Engineering".to_string(),
            position: "Developer".to_string(),
        };

        let command = CreateEmployeeCommand::new(dto);
        let result = command.execute();

        assert!(result.is_err());
    }

    #[test]
    fn test_employee_response_from_entity() {
        let emp = Employee::new(
            "EMP001".to_string(),
            "John".to_string(),
            "Doe".to_string(),
            "john@company.com".to_string(),
            "Engineering".to_string(),
            "Developer".to_string(),
        ).unwrap();

        let response = EmployeeResponse::from(&emp);

        assert_eq!(response.employee_number, "EMP001");
        assert_eq!(response.full_name, "John Doe");
        assert_eq!(response.email, "john@company.com");
        assert_eq!(response.department, "Engineering");
        assert!(!response.id.is_nil());
    }
}
