//! Purchase Repository Trait

use async_trait::async_trait;
use uuid::Uuid;

use super::{
    DomainError, RepositoryError, GoodsReceipt, PurchaseOrder, PurchaseRequisition,
    PRStatus, POStatus, GRStatus,
};

/// Purchase Repository trait
#[async_trait]
pub trait PurchaseRepository: Send + Sync {
    // PR operations
    async fn save_pr(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError>;
    async fn update_pr(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError>;
    async fn find_pr_by_id(&self, id: Uuid) -> Result<Option<PurchaseRequisition>, RepositoryError>;
    async fn find_prs(&self, status: Option<PRStatus>) -> Result<Vec<PurchaseRequisition>, RepositoryError>;
    
    // PO operations
    async fn save_po(&self, po: &PurchaseOrder) -> Result<(), RepositoryError>;
    async fn update_po(&self, po: &PurchaseOrder) -> Result<(), RepositoryError>;
    async fn find_po_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrder>, RepositoryError>;
    async fn find_pos(&self, status: Option<POStatus>) -> Result<Vec<PurchaseOrder>, RepositoryError>;
    
    // GR operations
    async fn save_gr(&self, gr: &GoodsReceipt) -> Result<(), RepositoryError>;
    async fn update_gr(&self, gr: &GoodsReceipt) -> Result<(), RepositoryError>;
    async fn find_gr_by_id(&self, id: Uuid) -> Result<Option<GoodsReceipt>, RepositoryError>;
    async fn find_grs(&self, status: Option<GRStatus>) -> Result<Vec<GoodsReceipt>, RepositoryError>;
}
