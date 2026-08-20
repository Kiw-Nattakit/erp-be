//! Purchase Queries

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
pub struct GetPRQuery {
    pub id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListPRsQuery {
    pub status: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GetPOQuery {
    pub id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListPOsQuery {
    pub status: Option<String>,
    pub supplier_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GetGRQuery {
    pub id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListGRsQuery {
    pub warehouse_id: Option<Uuid>,
}
