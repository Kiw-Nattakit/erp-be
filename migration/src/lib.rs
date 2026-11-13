pub use sea_orm_migration::prelude::*;

pub mod m20240101_000001_create_inventory_table;
pub mod m20240101_000001_create_warehouse_table;
pub mod m20240101_000002_create_job_order_table;
pub mod m20240101_000002_create_sku_table;
pub mod m20240101_000003_create_data_center_table;
pub mod m20240101_000003_create_inventory_level_table;
pub mod m20240101_000004_create_employee_table;
pub mod m20240101_000004_create_supplier_table;
pub mod m20240101_000005_create_purchase_tables;
pub mod m20240101_000006_create_goods_receipt_and_transaction_tables;
pub mod m20240101_000007_create_warehouse_transfer_table;
pub mod m20240101_000010_create_leave_tables;
pub mod m20240101_000011_create_notification_table;
pub mod m20240101_000012_create_approval_chain_table;
pub mod m20240102_000000_repair_legacy_table_names;
pub mod m20240102_000001_stock_constraints;
pub mod m20240102_000002_hrm_constraints;
pub mod m20240103_000001_create_users_table;
pub mod m20240103_000002_create_document_sequences;
pub mod m20240103_000003_inventory_level_foreign_keys;
pub mod m20240103_000004_job_order_assignment;
pub mod m20240104_000001_align_sku_quantity_types;
pub mod m20240105_000001_create_service_job_tables;
pub mod m20240105_000002_drop_legacy_job_orders;
pub mod m20240106_000001_create_job_reports;
pub mod m20240106_000002_job_detail_fields;
pub mod m20240107_000001_f4_costs_recurrence_registry;
pub mod m20240107_000002_job_notification_recipient;
pub mod m20240108_000001_create_service_companies;
pub mod m20240109_000001_service_master_data;
pub mod m20240110_000001_gr_line_serials;
pub mod m20240111_000001_inventory_location_writeoff;
pub mod m20240112_000001_sku_tracking_warranty;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Original migrations
            Box::new(m20240101_000001_create_inventory_table::Migration),
            Box::new(m20240101_000002_create_job_order_table::Migration),
            Box::new(m20240101_000003_create_data_center_table::Migration),
            Box::new(m20240101_000004_create_employee_table::Migration),
            // New inventory management migrations
            Box::new(m20240101_000001_create_warehouse_table::Migration),
            Box::new(m20240101_000002_create_sku_table::Migration),
            Box::new(m20240101_000003_create_inventory_level_table::Migration),
            Box::new(m20240101_000004_create_supplier_table::Migration),
            Box::new(m20240101_000005_create_purchase_tables::Migration),
            Box::new(m20240101_000006_create_goods_receipt_and_transaction_tables::Migration),
            Box::new(m20240101_000007_create_warehouse_transfer_table::Migration),
            // HRM Leave Management migrations
            Box::new(m20240101_000010_create_leave_tables::Migration),
            Box::new(m20240101_000011_create_notification_table::Migration),
            Box::new(m20240101_000012_create_approval_chain_table::Migration),
            // Heal DBs migrated before the plural-table-names commit (be6ac96):
            // they still have `warehouse`/`sku`/`inventory_level`/… while these
            // versions are already recorded as applied.
            Box::new(m20240102_000000_repair_legacy_table_names::Migration),
            // Integrity constraints on the stock tables
            Box::new(m20240102_000001_stock_constraints::Migration),
            // Integrity constraints on the HRM leave tables
            Box::new(m20240102_000002_hrm_constraints::Migration),
            // Application users (replaces hard-coded demo credentials)
            Box::new(m20240103_000001_create_users_table::Migration),
            // Atomic document numbering (PR/PO/GR) + missing stock foreign keys
            Box::new(m20240103_000002_create_document_sequences::Migration),
            Box::new(m20240103_000003_inventory_level_foreign_keys::Migration),
            Box::new(m20240103_000004_job_order_assignment::Migration),
            // Fix skus.reorder_point/safety_stock numeric -> bigint (entity is i64)
            Box::new(m20240104_000001_align_sku_quantity_types::Migration),
            // Service Job Order v2: Group -> Vessel -> Project -> Job (+ vessel suspensions)
            Box::new(m20240105_000001_create_service_job_tables::Migration),
            // Legacy job_orders table replaced by service_jobs
            Box::new(m20240105_000002_drop_legacy_job_orders::Migration),
            // F2: report engine (template + answers jsonb) — แทน tbl_report_{pms,cctv,tvro,voip,vsat}
            Box::new(m20240106_000001_create_job_reports::Migration),
            // port / contact / voip_no / remark-at-create (ข้อมูลที่ระบบเดิมกรอกครบทุกใบ)
            Box::new(m20240106_000002_job_detail_fields::Migration),
            // F4: material cost snapshot + PM recurrence + vessel equipment registry + ATP templates
            Box::new(m20240107_000001_f4_costs_recurrence_registry::Migration),
            // F4: notifications ของใบงานส่งถึง user (HRM ยังส่งถึง employee)
            Box::new(m20240107_000002_job_notification_recipient::Migration),
            // Group -> Company -> Vessel: ชั้นบริษัทใต้ Group + ย้ายเรือเดิมเข้า company
            Box::new(m20240108_000001_create_service_companies::Migration),
            // Service master data: ท่าเรือ/จังหวัด, ผลิตภัณฑ์, ทะเบียน SN (sync SKU)
            Box::new(m20240109_000001_service_master_data::Migration),
            // GR line: SN ที่รับเข้าคลัง (sync กับ sku_serials)
            Box::new(m20240110_000001_gr_line_serials::Migration),
            // inventory location (vessel) + write-off (expired/damaged) + SN expiry
            Box::new(m20240111_000001_inventory_location_writeoff::Migration),
            // SKU tracking mode + หน่วยกล่อง (UOM) + lot/expiry + warranty + เครื่องมือช่าง
            Box::new(m20240112_000001_sku_tracking_warranty::Migration),
        ]
    }
}
