use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000004_create_supplier_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Supplier::Table)
                    .col(
                        ColumnDef::new(Supplier::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(Supplier::SupplierCode)
                            .string_len(50)
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(Supplier::Name).string().not_null())
                    .col(ColumnDef::new(Supplier::ContactPerson).string().null())
                    .col(ColumnDef::new(Supplier::Email).string().null())
                    .col(ColumnDef::new(Supplier::Phone).string_len(50).null())
                    .col(ColumnDef::new(Supplier::Address).text().null())
                    .col(ColumnDef::new(Supplier::TaxId).string_len(20).null())
                    .col(
                        ColumnDef::new(Supplier::PaymentTerms)
                            .string_len(100)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(Supplier::IsActive)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .col(
                        ColumnDef::new(Supplier::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Supplier::UpdatedAt)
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
            .drop_table(Table::drop().table(Supplier::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
#[iden = "suppliers"]
pub enum Supplier {
    Table,
    Id,
    SupplierCode,
    Name,
    ContactPerson,
    Email,
    Phone,
    Address,
    TaxId,
    PaymentTerms,
    IsActive,
    CreatedAt,
    UpdatedAt,
}
