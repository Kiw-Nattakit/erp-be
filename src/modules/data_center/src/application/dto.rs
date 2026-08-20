//! Data Transfer Objects

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::DataCenter;

#[derive(Debug, Clone, Deserialize)]
pub struct CreateDataCenterDto {
    pub name: String,
    pub location: String,
    pub capacity: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct DataCenterResponse {
    pub id: Uuid,
    pub name: String,
    pub location: String,
    pub capacity: i32,
    pub current_usage: i32,
    pub usage_percentage: f64,
}

impl From<&DataCenter> for DataCenterResponse {
    fn from(dc: &DataCenter) -> Self {
        Self {
            id: dc.id,
            name: dc.name.clone(),
            location: dc.location.clone(),
            capacity: dc.capacity,
            current_usage: dc.current_usage,
            usage_percentage: dc.usage_percentage(),
        }
    }
}
