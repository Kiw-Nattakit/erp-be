//! Purchase Queries

use common::pagination::PageQuery;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
pub struct GetPRQuery {
    pub id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListPRsQuery {
    pub status: Option<String>,
    #[serde(flatten)]
    pub page: PageQuery,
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
    #[serde(flatten)]
    pub page: PageQuery,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GetGRQuery {
    pub id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListGRsQuery {
    pub warehouse_id: Option<Uuid>,
    #[serde(flatten)]
    pub page: PageQuery,
}
