//! Pagination ที่ใช้ร่วมกันทุก module
//!
//! รูปแบบ response มาตรฐาน (เหมือน warehouse/sku/supplier):
//!
//! ```json
//! { "data": [...], "total": 123, "page": 1, "page_size": 20, "total_pages": 7 }
//! ```
//!
//! กติกา: `page` เริ่มที่ 1, `page_size` ถูก clamp ที่ 1..=100 (default 20)
//! เพื่อไม่ให้ผู้ใช้ขอข้อมูลก้อนใหญ่จน DB หนัก

use serde::{Deserialize, Serialize};

pub const DEFAULT_PAGE_SIZE: u64 = 20;
pub const MAX_PAGE_SIZE: u64 = 100;

/// query string มาตรฐาน: `?page=2&page_size=50`
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct PageQuery {
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

impl PageQuery {
    pub fn pagination(&self) -> Pagination {
        Pagination::new(self.page, self.page_size)
    }
}

/// ค่าที่ใช้ query ลง DB
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pagination {
    pub page: u64,
    pub page_size: u64,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }
}

impl Pagination {
    pub fn new(page: Option<u64>, page_size: Option<u64>) -> Self {
        Self {
            page: page.unwrap_or(1).max(1),
            page_size: page_size
                .unwrap_or(DEFAULT_PAGE_SIZE)
                .clamp(1, MAX_PAGE_SIZE),
        }
    }

    pub fn offset(&self) -> u64 {
        (self.page - 1) * self.page_size
    }

    pub fn limit(&self) -> u64 {
        self.page_size
    }
}

/// envelope มาตรฐานของ list endpoint
#[derive(Debug, Clone, Serialize)]
pub struct Page<T> {
    pub data: Vec<T>,
    pub total: i64,
    pub page: u64,
    pub page_size: u64,
    pub total_pages: u64,
}

impl<T> Page<T> {
    pub fn new(data: Vec<T>, total: i64, pagination: Pagination) -> Self {
        let total_pages = if pagination.page_size == 0 {
            0
        } else {
            ((total.max(0) as u64).div_ceil(pagination.page_size)).max(1)
        };

        Self {
            data,
            total,
            page: pagination.page,
            page_size: pagination.page_size,
            total_pages,
        }
    }

    /// แปลงรายการข้างใน (เช่น domain → DTO) โดยคงตัวเลขเดิม
    pub fn map<U, F>(self, f: F) -> Page<U>
    where
        F: FnMut(T) -> U,
    {
        Page {
            data: self.data.into_iter().map(f).collect(),
            total: self.total,
            page: self.page,
            page_size: self.page_size,
            total_pages: self.total_pages,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_page_and_size() {
        let p = Pagination::new(Some(0), Some(9999));
        assert_eq!(p.page, 1);
        assert_eq!(p.page_size, MAX_PAGE_SIZE);

        let p = Pagination::new(None, None);
        assert_eq!(p.page, 1);
        assert_eq!(p.page_size, DEFAULT_PAGE_SIZE);
    }

    #[test]
    fn computes_offset_and_pages() {
        let p = Pagination::new(Some(3), Some(10));
        assert_eq!(p.offset(), 20);
        assert_eq!(p.limit(), 10);

        let page = Page::new(vec![1, 2, 3], 25, p);
        assert_eq!(page.total_pages, 3);
    }

    #[test]
    fn empty_result_has_one_page() {
        let page: Page<u8> = Page::new(vec![], 0, Pagination::default());
        assert_eq!(page.total_pages, 1);
        assert_eq!(page.total, 0);
    }
}
