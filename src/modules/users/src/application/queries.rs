//! Users Queries (input DTOs ของ read operations)

use serde::Deserialize;

use common::PageQuery;

/// `GET /api/users?page=1&page_size=20&search=inv&active_only=true`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ListUsersQuery {
    pub page: Option<u64>,
    pub page_size: Option<u64>,
    /// จับกับ username (ILIKE %...%)
    pub search: Option<String>,
    /// ค่าเริ่มต้น: แสดงทั้งหมด
    pub active_only: Option<bool>,
}

impl ListUsersQuery {
    pub fn page_query(&self) -> PageQuery {
        PageQuery {
            page: self.page,
            page_size: self.page_size,
        }
    }

    pub fn active_only(&self) -> bool {
        self.active_only.unwrap_or(false)
    }

    pub fn search_term(&self) -> Option<String> {
        self.search
            .as_ref()
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty())
    }
}
