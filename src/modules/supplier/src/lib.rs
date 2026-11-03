//! Supplier Module

// `Supplier::new` / `update` รับ field ตรงกับ entity (8 ตัว) — แยกเป็น struct
// ย่อยจะทำให้เรียกใช้ง่ายน้อยลงโดยไม่ได้อะไร
#![allow(clippy::too_many_arguments)]
pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

pub use application::{
    CreateSupplierCommand, DeleteSupplierCommand, GetSupplierByCodeQuery, GetSupplierQuery,
    ListSuppliersQuery, PaginatedSupplierResponse, SupplierResponse, SupplierService,
    UpdateSupplierCommand,
};
pub use domain::{DomainError as SupplierDomainError, Supplier, SupplierCode, SupplierRepository};
pub use infrastructure::PostgresSupplierRepository;
pub use presentation::create_router;
