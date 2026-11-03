use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000002_create_sku_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Sku::Table)
                    .col(
                        ColumnDef::new(Sku::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(Sku::SkuCode)
                            .string_len(100)
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(Sku::Name).string().not_null())
                    .col(ColumnDef::new(Sku::Description).text().null())
                    .col(
                        ColumnDef::new(Sku::Unit)
                            .string_len(50)
                            .not_null()
                            .default("PCS".to_owned()),
                    )
                    .col(ColumnDef::new(Sku::Category).string_len(100).null())
                    .col(
                        ColumnDef::new(Sku::ReorderPoint)
                            .decimal()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(Sku::SafetyStock)
                            .decimal()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(Sku::IsActive)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .col(
                        ColumnDef::new(Sku::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Sku::UpdatedAt)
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
            .drop_table(Table::drop().table(Sku::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
#[iden = "skus"]
pub enum Sku {
    Table,
    Id,
    SkuCode,
    Name,
    Description,
    Unit,
    Category,
    ReorderPoint,
    SafetyStock,
    IsActive,
    CreatedAt,
    UpdatedAt,
}
