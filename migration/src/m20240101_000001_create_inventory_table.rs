use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000001_create_inventory_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(InventoryItem::Table)
                    .col(
                        ColumnDef::new(InventoryItem::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(InventoryItem::Sku)
                            .string()
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(InventoryItem::Name).string().not_null())
                    .col(ColumnDef::new(InventoryItem::Description).text().null())
                    .col(
                        ColumnDef::new(InventoryItem::Quantity)
                            .integer()
                            .not_null()
                            .default("0".to_owned()),
                    )
                    .col(ColumnDef::new(InventoryItem::Location).string().not_null())
                    .col(ColumnDef::new(InventoryItem::WarehouseId).uuid().not_null())
                    .col(
                        ColumnDef::new(InventoryItem::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(InventoryItem::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(InventoryItem::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
#[iden = "inventory_items"]
pub enum InventoryItem {
    Table,
    Id,
    Sku,
    Name,
    Description,
    Quantity,
    Location,
    WarehouseId,
    CreatedAt,
    UpdatedAt,
}
