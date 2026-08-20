use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000005_create_purchase_tables"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Purchase Requisitions table
        manager
            .create_table(
                Table::create()
                    .table(PurchaseRequisition::Table)
                    .col(
                        ColumnDef::new(PurchaseRequisition::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(PurchaseRequisition::PrNumber)
                            .string_len(50)
                            .not_null()
                            .unique_key(),
                    )
                    .col(
                        ColumnDef::new(PurchaseRequisition::RequesterId)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PurchaseRequisition::RequesterName)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(PurchaseRequisition::Department).string_len(100).null())
                    .col(
                        ColumnDef::new(PurchaseRequisition::Status)
                            .string_len(50)
                            .not_null()
                            .default("DRAFT".to_owned()),
                    )
                    .col(
                        ColumnDef::new(PurchaseRequisition::RequestedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(ColumnDef::new(PurchaseRequisition::ApprovedAt).timestamp().null())
                    .col(ColumnDef::new(PurchaseRequisition::ApprovedBy).string_len(100).null())
                    .col(ColumnDef::new(PurchaseRequisition::Notes).text().null())
                    .col(
                        ColumnDef::new(PurchaseRequisition::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(PurchaseRequisition::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;
        
        // PR Line Items table
        manager
            .create_table(
                Table::create()
                    .table(PrLineItem::Table)
                    .col(
                        ColumnDef::new(PrLineItem::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(PrLineItem::PrId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PrLineItem::SkuId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PrLineItem::WarehouseId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PrLineItem::RequestedQuantity)
                            .decimal()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PrLineItem::Unit)
                            .string_len(50)
                            .not_null()
                            .default("PCS".to_owned()),
                    )
                    .col(ColumnDef::new(PrLineItem::Notes).text().null())
                    .col(
                        ColumnDef::new(PrLineItem::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;
        
        // Foreign key for PR Line Items
        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_pr_line_item_pr")
                    .from(PrLineItem::Table, PrLineItem::PrId)
                    .to(PurchaseRequisition::Table, PurchaseRequisition::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;
        
        // Purchase Orders table
        manager
            .create_table(
                Table::create()
                    .table(PurchaseOrder::Table)
                    .col(
                        ColumnDef::new(PurchaseOrder::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(PurchaseOrder::PoNumber)
                            .string_len(50)
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(PurchaseOrder::PrId).uuid().null())
                    .col(ColumnDef::new(PurchaseOrder::SupplierId).uuid().null())
                    .col(ColumnDef::new(PurchaseOrder::SupplierName).string().not_null())
                    .col(ColumnDef::new(PurchaseOrder::SupplierContact).string().null())
                    .col(
                        ColumnDef::new(PurchaseOrder::WarehouseId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PurchaseOrder::Status)
                            .string_len(50)
                            .not_null()
                            .default("DRAFT".to_owned()),
                    )
                    .col(
                        ColumnDef::new(PurchaseOrder::OrderDate)
                            .date()
                            .not_null(),
                    )
                    .col(ColumnDef::new(PurchaseOrder::ExpectedDeliveryDate).date().null())
                    .col(ColumnDef::new(PurchaseOrder::ReceivedAt).timestamp().null())
                    .col(
                        ColumnDef::new(PurchaseOrder::TotalAmount)
                            .decimal()
                            .not_null()
                            .default(0),
                    )
                    .col(ColumnDef::new(PurchaseOrder::Notes).text().null())
                    .col(
                        ColumnDef::new(PurchaseOrder::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(PurchaseOrder::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;
        
        // PO Line Items table
        manager
            .create_table(
                Table::create()
                    .table(PoLineItem::Table)
                    .col(
                        ColumnDef::new(PoLineItem::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(PoLineItem::PoId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PoLineItem::SkuId)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PoLineItem::OrderedQuantity)
                            .decimal()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PoLineItem::ReceivedQuantity)
                            .decimal()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(PoLineItem::UnitPrice)
                            .decimal()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(PoLineItem::Unit)
                            .string_len(50)
                            .not_null()
                            .default("PCS".to_owned()),
                    )
                    .col(
                        ColumnDef::new(PoLineItem::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;
        
        // Foreign key for PO Line Items
        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_po_line_item_po")
                    .from(PoLineItem::Table, PoLineItem::PoId)
                    .to(PurchaseOrder::Table, PurchaseOrder::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(PoLineItem::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(PurchaseOrder::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(PrLineItem::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(PurchaseRequisition::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum PurchaseRequisition {
    Table,
    Id,
    PrNumber,
    RequesterId,
    RequesterName,
    Department,
    Status,
    RequestedAt,
    ApprovedAt,
    ApprovedBy,
    Notes,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
pub enum PrLineItem {
    Table,
    Id,
    PrId,
    SkuId,
    WarehouseId,
    RequestedQuantity,
    Unit,
    Notes,
    CreatedAt,
}

#[derive(Iden)]
pub enum PurchaseOrder {
    Table,
    Id,
    PoNumber,
    PrId,
    SupplierId,
    SupplierName,
    SupplierContact,
    WarehouseId,
    Status,
    OrderDate,
    ExpectedDeliveryDate,
    ReceivedAt,
    TotalAmount,
    Notes,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
pub enum PoLineItem {
    Table,
    Id,
    PoId,
    SkuId,
    OrderedQuantity,
    ReceivedQuantity,
    UnitPrice,
    Unit,
    CreatedAt,
}
