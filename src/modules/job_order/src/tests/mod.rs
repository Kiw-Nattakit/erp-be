//! Unit Tests for Job Order Module

#[cfg(test)]
mod domain_tests {
    use crate::domain::entity::{JobOrder, Priority, JobOrderStatus};

    #[test]
    fn test_create_valid_job_order() {
        let result = JobOrder::new(
            "ORD001".to_string(),
            "Fix login bug".to_string(),
            "Users cannot login".to_string(),
            Priority::High,
        );

        assert!(result.is_ok());
        let order = result.unwrap();
        assert_eq!(order.order_number, "ORD001");
        assert_eq!(order.title, "Fix login bug");
        assert!(matches!(order.status, JobOrderStatus::Pending));
        assert!(matches!(order.priority, Priority::High));
    }

    #[test]
    fn test_create_job_order_empty_title() {
        let result = JobOrder::new(
            "ORD001".to_string(),
            "".to_string(),
            "Some description".to_string(),
            Priority::Normal,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_create_job_order_empty_order_number() {
        let result = JobOrder::new(
            "".to_string(),
            "Valid title".to_string(),
            "Some description".to_string(),
            Priority::Normal,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_job_order_status_transitions() {
        let mut order = JobOrder::new(
            "ORD001".to_string(),
            "Test order".to_string(),
            "Description".to_string(),
            Priority::Normal,
        ).unwrap();

        // Test valid transitions
        assert!(order.start().is_ok());
        assert!(matches!(order.status, JobOrderStatus::InProgress));

        assert!(order.complete().is_ok());
        assert!(matches!(order.status, JobOrderStatus::Completed));

        // Cannot start already completed
        assert!(order.start().is_err());
    }

    #[test]
    fn test_job_order_cancel_from_pending() {
        let mut order = JobOrder::new(
            "ORD001".to_string(),
            "Test order".to_string(),
            "Description".to_string(),
            Priority::Low,
        ).unwrap();

        assert!(order.cancel().is_ok());
        assert!(matches!(order.status, JobOrderStatus::Cancelled));
    }

    #[test]
    fn test_job_order_cannot_complete_when_cancelled() {
        let mut order = JobOrder::new(
            "ORD001".to_string(),
            "Test order".to_string(),
            "Description".to_string(),
            Priority::Normal,
        ).unwrap();

        order.cancel().unwrap();
        assert!(order.complete().is_err());
    }

    #[test]
    fn test_job_order_default_priority() {
        let order = JobOrder::new(
            "ORD001".to_string(),
            "Test order".to_string(),
            "Description".to_string(),
            Priority::Normal,
        ).unwrap();

        assert!(matches!(order.priority, Priority::Normal));
    }

    #[test]
    fn test_job_order_all_priorities() {
        for priority in [Priority::Low, Priority::Normal, Priority::High, Priority::Critical] {
            let result = JobOrder::new(
                "ORD001".to_string(),
                "Test".to_string(),
                "Desc".to_string(),
                priority,
            );
            assert!(result.is_ok());
        }
    }
}

#[cfg(test)]
mod application_tests {
    use crate::application::dto::CreateJobOrderDto;
    use crate::application::command::CreateJobOrderCommand;
    use crate::domain::entity::JobOrder;

    #[test]
    fn test_create_job_order_dto() {
        let dto = CreateJobOrderDto {
            order_number: "ORD001".to_string(),
            title: "New feature".to_string(),
            description: Some("Implement new feature".to_string()),
            priority: 2,
        };

        assert_eq!(dto.order_number, "ORD001");
        assert_eq!(dto.title, "New feature");
        assert!(dto.description.is_some());
    }

    #[test]
    fn test_create_job_order_command() {
        let dto = CreateJobOrderDto {
            order_number: "ORD001".to_string(),
            title: "New feature".to_string(),
            description: Some("Implement it".to_string()),
            priority: 1,
        };

        let command = CreateJobOrderCommand::new(dto);
        let result = command.execute();

        assert!(result.is_ok());
        let order = result.unwrap();
        assert_eq!(order.title, "New feature");
    }

    #[test]
    fn test_create_job_order_command_empty_title() {
        let dto = CreateJobOrderDto {
            order_number: "ORD001".to_string(),
            title: "".to_string(),
            description: None,
            priority: 1,
        };

        let command = CreateJobOrderCommand::new(dto);
        assert!(command.execute().is_err());
    }

    #[test]
    fn test_priority_from_number() {
        let dto = CreateJobOrderDto {
            order_number: "ORD001".to_string(),
            title: "Test".to_string(),
            description: None,
            priority: 3,
        };

        let command = CreateJobOrderCommand::new(dto);
        let order = command.execute().unwrap();
        assert!(matches!(order.priority, crate::domain::entity::Priority::High));
    }
}
