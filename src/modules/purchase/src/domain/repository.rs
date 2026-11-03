//! Purchase Repository Trait

use async_trait::async_trait;
use uuid::Uuid;

use super::{
    GRStatus, GoodsReceipt, POStatus, PRStatus, PurchaseOrder, PurchaseRequisition, RepositoryError,
};

/// Purchase Repository trait
#[async_trait]
pub trait PurchaseRepository: Send + Sync {
    // PR operations
    async fn save_pr(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError>;
    async fn update_pr(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError>;
    async fn find_pr_by_id(&self, id: Uuid)
        -> Result<Option<PurchaseRequisition>, RepositoryError>;
    async fn find_prs(
        &self,
        status: Option<PRStatus>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<PurchaseRequisition>, i64), RepositoryError>;

    // PO operations
    async fn save_po(&self, po: &PurchaseOrder) -> Result<(), RepositoryError>;
    async fn update_po(&self, po: &PurchaseOrder) -> Result<(), RepositoryError>;
    async fn find_po_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrder>, RepositoryError>;
    async fn find_pos(
        &self,
        status: Option<POStatus>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<PurchaseOrder>, i64), RepositoryError>;

    // GR operations
    async fn save_gr(&self, gr: &GoodsReceipt) -> Result<(), RepositoryError>;
    async fn update_gr(&self, gr: &GoodsReceipt) -> Result<(), RepositoryError>;
    async fn find_gr_by_id(&self, id: Uuid) -> Result<Option<GoodsReceipt>, RepositoryError>;
    async fn find_grs(
        &self,
        status: Option<GRStatus>,
        warehouse_id: Option<Uuid>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<GoodsReceipt>, i64), RepositoryError>;

    /// ออกเลขเอกสารถัดไปแบบ atomic ตาม (doc_type, วันที่)
    /// คืนค่าในรูปแบบ `{prefix}-{YYYYMMDD}-{ลำดับ 4 หลัก}`
    async fn next_document_number(
        &self,
        doc_type: &str,
        prefix: &str,
    ) -> Result<String, RepositoryError>;
}
