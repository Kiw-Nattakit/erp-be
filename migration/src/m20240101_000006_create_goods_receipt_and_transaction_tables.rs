use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000006_create_goods_receipt_and_transaction_tables"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Goods Receipts table
        manager
            .create_table(
                Table::create()
                    .table(GoodsReceipt::Table)
                    .col(
                        ColumnDef::new(GoodsReceipt::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(GoodsReceipt::GrNumber)
                            .string_len(50)
                            .not_null()
                            .unique_key(),
                    )
                    .col(
                        ColumnDef::new(GoodsReceipt::PoId)
                            .uuid()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(GoodsReceipt::WarehouseId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(GoodsReceipt::ReceivedBy)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(GoodsReceipt::ReceivedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(GoodsReceipt::Status)
                            .string_len(50)
                            .not_null()
                            .default("RECEIVED".to_owned()),
                    )
                    .col(ColumnDef::new(GoodsReceipt::Notes).text().null())
                    .col(
                        ColumnDef::new(GoodsReceipt::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(GoodsReceipt::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;
        
        // GR Line Items table
        manager
            .create_table(
                Table::create()
                    .table(GrLineItem::Table)
                    .col(
                        ColumnDef::new(GrLineItem::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(GrLineItem::GrId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(GrLineItem::SkuId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(GrLineItem::ReceivedQuantity)
                            .decimal()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(GrLineItem::Unit)
                            .string_len(50)
                            .not_null()
                            .default("PCS".to_owned()),
                    )
                    .col(ColumnDef::new(GrLineItem::ConditionNotes).text().null())
                    .col(
                        ColumnDef::new(GrLineItem::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;
        
        // Foreign key for GR Line Items
        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_gr_line_item_gr")
                    .from(GrLineItem::Table, GrLineItem::GrId)
                    .to(GoodsReceipt::Table, GoodsReceipt::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;
        
        // Inventory Transactions table
        manager
            .create_table(
                Table::create()
                    .table(InventoryTransaction::Table)
                    .col(
                        ColumnDef::new(InventoryTransaction::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::TransactionNumber)
                            .string_len(50)
                            .not_null()
                            .unique_key(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::TransactionType)
                            .string_len(30)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::SkuId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::WarehouseId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::Quantity)
                            .decimal()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::ReferenceType)
                            .string_len(50)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::ReferenceId)
                            .uuid()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::ReferenceNumber)
                            .string_len(100)
                            .null(),
                    )
                    .col(ColumnDef::new(InventoryTransaction::Notes).text().null())
                    .col(
                        ColumnDef::new(InventoryTransaction::CreatedBy)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::IdempotencyKey)
                            .string_len(100)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(InventoryTransaction::RelatedTransactionId)
                            .uuid()
                            .null(),
                    )
                    .to_owned(),
            )
            .await?;
        
        // Add indexes
        manager
            .create_index(
                Index::create()
                    .name("idx_gr_line_items_gr_id")
                    .table(GrLineItem::Table)
                    .col(GrLineItem::GrId)
                    .to_owned(),
            )
            .await?;
        
        manager
            .create_index(
                Index::create()
                    .name("idx_tx_sku")
                    .table(InventoryTransaction::Table)
                    .col(InventoryTransaction::SkuId)
                    .to_owned(),
            )
            .await?;
        
        manager
            .create_index(
                Index::create()
                    .name("idx_tx_warehouse")
                    .table(InventoryTransaction::Table)
                    .col(InventoryTransaction::WarehouseId)
                    .to_owned(),
            )
            .await?;
        
        manager
            .create_index(
                Index::create()
                    .name("idx_tx_type")
                    .table(InventoryTransaction::Table)
                    .col(InventoryTransaction::TransactionType)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(InventoryTransaction::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(GrLineItem::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(GoodsReceipt::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum GoodsReceipt {
    Table,
    Id,
    GrNumber,
    PoId,
    WarehouseId,
    ReceivedBy,
    ReceivedAt,
    Status,
    Notes,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
pub enum GrLineItem {
    Table,
    Id,
    GrId,
    SkuId,
    ReceivedQuantity,
    Unit,
    ConditionNotes,
    CreatedAt,
}

#[derive(Iden)]
#[iden = "inventory_transactions"]
pub enum InventoryTransaction {
    Table,
    Id,
    TransactionNumber,
    TransactionType,
    SkuId,
    WarehouseId,
    Quantity,
    ReferenceType,
    ReferenceId,
    ReferenceNumber,
    Notes,
    CreatedBy,
    CreatedAt,
    IdempotencyKey,
    RelatedTransactionId,
}
