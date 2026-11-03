//! Transfer Application Service

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::{DomainError, TransferLineItem, TransferRepository, WarehouseTransfer};

use super::{
    ApproveTransferCommand, CancelTransferCommand, CompleteTransferCommand, CreateTransferCommand,
    CreateTransferResponse, ListTransfersQuery, PaginatedTransferResponse, UpdateTransferResponse,
};

/// Transfer application service
pub struct TransferService {
    repository: Arc<dyn TransferRepository>,
}

impl TransferService {
    pub fn new(repository: Arc<dyn TransferRepository>) -> Self {
        Self { repository }
    }

    /// Create a new transfer
    pub async fn create(
        &self,
        command: CreateTransferCommand,
    ) -> Result<CreateTransferResponse, DomainError> {
        command.validate().map_err(DomainError::Validation)?;

        // Generate transfer number (simplified - in production use sequence)
        let transfer_number = format!(
            "TRF-{}-{:04}",
            chrono::Utc::now().format("%Y%m%d"),
            rand::random::<u16>() % 10000
        );

        let line_items: Vec<TransferLineItem> = command
            .items
            .into_iter()
            .map(|item| TransferLineItem {
                id: Uuid::new_v4(),
                sku_id: item.sku_id,
                requested_quantity: item.quantity,
                transferred_quantity: 0.0,
            })
            .collect();

        let transfer = WarehouseTransfer::new(
            transfer_number,
            command.from_warehouse_id,
            command.to_warehouse_id,
            line_items,
            command.initiated_by,
            command.notes,
        )?;

        self.repository.save(&transfer).await?;

        Ok(CreateTransferResponse {
            transfer: super::TransferResponse::from(transfer),
            message: "Transfer created successfully".to_string(),
        })
    }

    /// Approve a transfer
    pub async fn approve(
        &self,
        id: Uuid,
        command: ApproveTransferCommand,
    ) -> Result<UpdateTransferResponse, DomainError> {
        let mut transfer = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::TransferNotFound(id.to_string()))?;

        transfer.approve(command.approved_by)?;
        self.repository.update(&transfer).await?;

        Ok(UpdateTransferResponse {
            transfer: super::TransferResponse::from(transfer),
            message: "Transfer approved successfully".to_string(),
        })
    }

    /// Complete a transfer
    pub async fn complete(
        &self,
        id: Uuid,
        _command: CompleteTransferCommand,
    ) -> Result<UpdateTransferResponse, DomainError> {
        let mut transfer = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::TransferNotFound(id.to_string()))?;

        transfer.complete()?;
        self.repository.update(&transfer).await?;

        Ok(UpdateTransferResponse {
            transfer: super::TransferResponse::from(transfer),
            message: "Transfer completed successfully".to_string(),
        })
    }

    /// Cancel a transfer
    pub async fn cancel(
        &self,
        id: Uuid,
        command: CancelTransferCommand,
    ) -> Result<UpdateTransferResponse, DomainError> {
        let mut transfer = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::TransferNotFound(id.to_string()))?;

        transfer.cancel(command.reason)?;
        self.repository.update(&transfer).await?;

        Ok(UpdateTransferResponse {
            transfer: super::TransferResponse::from(transfer),
            message: "Transfer cancelled successfully".to_string(),
        })
    }

    /// Get transfer by ID
    pub async fn get_by_id(&self, id: Uuid) -> Result<super::TransferResponse, DomainError> {
        let transfer = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::TransferNotFound(id.to_string()))?;

        Ok(super::TransferResponse::from(transfer))
    }

    /// List transfers
    pub async fn list(
        &self,
        query: ListTransfersQuery,
    ) -> Result<PaginatedTransferResponse, DomainError> {
        let transfers = if let Some(status) = &query.status {
            self.repository.find_by_status(status).await?
        } else {
            self.repository.find_all().await?
        };

        // เดิมคำนวณ page/page_size แล้วคืนรายการทั้งหมด (ไม่ได้ตัดข้อมูลจริง)
        let total = transfers.len() as i64;
        let pagination = query.page.pagination();
        let start = pagination.offset() as usize;
        let page_items: Vec<_> = transfers
            .into_iter()
            .skip(start)
            .take(pagination.page_size as usize)
            .collect();

        Ok(PaginatedTransferResponse::new(
            page_items,
            total,
            pagination.page as i64,
            pagination.page_size as i64,
        ))
    }
}
