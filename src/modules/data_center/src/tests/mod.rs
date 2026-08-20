//! Unit Tests for Data Center Module

#[cfg(test)]
mod domain_tests {
    use crate::domain::entity::{DataCenter, DataCenterStatus};
    use crate::domain::value_object::{Location, Capacity};

    #[test]
    fn test_create_valid_data_center() {
        let result = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        );

        assert!(result.is_ok());
        let dc = result.unwrap();
        assert_eq!(dc.name, "DC-001");
        assert_eq!(dc.location, "US East");
        assert_eq!(dc.capacity, 100);
        assert_eq!(dc.current_usage, 0);
        assert!(matches!(dc.status, DataCenterStatus::Active));
    }

    #[test]
    fn test_create_data_center_empty_name() {
        let result = DataCenter::new(
            "".to_string(),
            "US East".to_string(),
            100,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_create_data_center_zero_capacity() {
        let result = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            0,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_create_data_center_negative_capacity() {
        let result = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            -10,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_add_usage() {
        let mut dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        let result = dc.add_usage(30);
        assert!(result.is_ok());
        assert_eq!(dc.current_usage, 30);
    }

    #[test]
    fn test_add_usage_exceeds_capacity() {
        let mut dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        let result = dc.add_usage(150);
        assert!(result.is_err());
        assert_eq!(dc.current_usage, 0);
    }

    #[test]
    fn test_reduce_usage() {
        let mut dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        dc.add_usage(50).unwrap();
        let result = dc.reduce_usage(20);
        assert!(result.is_ok());
        assert_eq!(dc.current_usage, 30);
    }

    #[test]
    fn test_reduce_usage_below_zero() {
        let mut dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        dc.add_usage(10).unwrap();
        let result = dc.reduce_usage(50);
        assert!(result.is_err());
        assert_eq!(dc.current_usage, 10);
    }

    #[test]
    fn test_usage_percentage() {
        let mut dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        dc.add_usage(50).unwrap();
        assert_eq!(dc.usage_percentage(), 50.0);
    }

    #[test]
    fn test_usage_percentage_zero_capacity() {
        let dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        assert_eq!(dc.usage_percentage(), 0.0);
    }

    #[test]
    fn test_available_capacity() {
        let mut dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        dc.add_usage(70).unwrap();
        assert_eq!(dc.available_capacity(), 30);
    }

    #[test]
    fn test_data_center_status_deactivate() {
        let mut dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        assert!(dc.deactivate().is_ok());
        assert!(matches!(dc.status, DataCenterStatus::Inactive));
    }

    #[test]
    fn test_data_center_status_activate() {
        let mut dc = DataCenter::new(
            "DC-001".to_string(),
            "US East".to_string(),
            100,
        ).unwrap();

        dc.deactivate().unwrap();
        assert!(dc.activate().is_ok());
        assert!(matches!(dc.status, DataCenterStatus::Active));
    }
}

#[cfg(test)]
mod application_tests {
    use crate::application::dto::{CreateDataCenterDto, DataCenterResponse};
    use crate::application::command::CreateDataCenterCommand;
    use crate::domain::entity::DataCenter;

    #[test]
    fn test_create_data_center_dto() {
        let dto = CreateDataCenterDto {
            name: "DC-US-1".to_string(),
            location: "New York".to_string(),
            capacity: 200,
        };

        assert_eq!(dto.name, "DC-US-1");
        assert_eq!(dto.capacity, 200);
    }

    #[test]
    fn test_create_data_center_command() {
        let dto = CreateDataCenterDto {
            name: "DC-US-1".to_string(),
            location: "New York".to_string(),
            capacity: 200,
        };

        let command = CreateDataCenterCommand::new(dto);
        let result = command.execute();

        assert!(result.is_ok());
        let dc = result.unwrap();
        assert_eq!(dc.name, "DC-US-1");
        assert_eq!(dc.location, "New York");
    }

    #[test]
    fn test_create_data_center_command_invalid() {
        let dto = CreateDataCenterDto {
            name: "".to_string(),
            location: "New York".to_string(),
            capacity: 0,
        };

        let command = CreateDataCenterCommand::new(dto);
        assert!(command.execute().is_err());
    }

    #[test]
    fn test_data_center_response_from_entity() {
        let dc = DataCenter::new(
            "DC-US-1".to_string(),
            "New York".to_string(),
            200,
        ).unwrap();

        let response = DataCenterResponse::from(&dc);

        assert_eq!(response.name, "DC-US-1");
        assert_eq!(response.location, "New York");
        assert_eq!(response.capacity, 200);
        assert_eq!(response.current_usage, 0);
    }
}
