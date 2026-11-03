//! Create Warehouse Transfer Table
//! 
//! Migration for warehouse transfer functionality

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000007_create_warehouse_transfer_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Create warehouse_transfers table
        manager
            .create_table(
                Table::create()
                    .table(WarehouseTransfer::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(WarehouseTransfer::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::TransferNumber)
                            .string_len(50)
                            .not_null()
                            .unique_key(),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::FromWarehouseId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::ToWarehouseId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::Status)
                            .string_len(30)
                            .not_null()
                            .default("PENDING"),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::InitiatedBy)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::ApprovedBy)
                            .string_len(100)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::InitiatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::cust("NOW()")),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::ApprovedAt)
                            .timestamp_with_time_zone()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::CompletedAt)
                            .timestamp_with_time_zone()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::Notes)
                            .text()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::cust("NOW()")),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::cust("NOW()")),
                    )
                    .col(
                        ColumnDef::new(WarehouseTransfer::Version)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .to_owned(),
            )
            .await?;

        // Create indexes for warehouse_transfers
        manager
            .create_index(
                Index::create()
                    .name("idx_transfer_number")
                    .table(WarehouseTransfer::Table)
                    .col(WarehouseTransfer::TransferNumber)
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_transfer_status")
                    .table(WarehouseTransfer::Table)
                    .col(WarehouseTransfer::Status)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_transfer_from_warehouse")
                    .table(WarehouseTransfer::Table)
                    .col(WarehouseTransfer::FromWarehouseId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_transfer_to_warehouse")
                    .table(WarehouseTransfer::Table)
                    .col(WarehouseTransfer::ToWarehouseId)
                    .to_owned(),
            )
            .await?;

        // Create transfer_line_items table
        manager
            .create_table(
                Table::create()
                    .table(TransferLineItem::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(TransferLineItem::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(TransferLineItem::TransferId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(TransferLineItem::SkuId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(TransferLineItem::RequestedQuantity)
                            .decimal_len(18, 4)
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(TransferLineItem::TransferredQuantity)
                            .decimal_len(18, 4)
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(TransferLineItem::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::cust("NOW()")),
                    )
                    .to_owned(),
            )
            .await?;

        // Add foreign key for transfer_line_items
        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_transfer_line_items_transfer")
                    .from(TransferLineItem::Table, TransferLineItem::TransferId)
                    .to(WarehouseTransfer::Table, WarehouseTransfer::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(TransferLineItem::Table).to_owned())
            .await?;
        
        manager
            .drop_table(Table::drop().table(WarehouseTransfer::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(Iden)]
#[iden = "warehouse_transfers"]
pub enum WarehouseTransfer {
    Table,
    Id,
    TransferNumber,
    FromWarehouseId,
    ToWarehouseId,
    Status,
    InitiatedBy,
    ApprovedBy,
    InitiatedAt,
    ApprovedAt,
    CompletedAt,
    Notes,
    CreatedAt,
    UpdatedAt,
    Version,
}

#[derive(Iden)]
pub enum TransferLineItem {
    Table,
    Id,
    TransferId,
    SkuId,
    RequestedQuantity,
    TransferredQuantity,
    CreatedAt,
}
