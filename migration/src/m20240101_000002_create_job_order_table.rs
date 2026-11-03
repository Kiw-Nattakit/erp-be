use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000002_create_job_order_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(JobOrder::Table)
                    .col(
                        ColumnDef::new(JobOrder::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(
                        ColumnDef::new(JobOrder::OrderNumber)
                            .string()
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(JobOrder::Title).string().not_null())
                    .col(ColumnDef::new(JobOrder::Description).text().null())
                    .col(
                        ColumnDef::new(JobOrder::Status)
                            .string()
                            .not_null()
                            .default("'pending'".to_owned()),
                    )
                    .col(
                        ColumnDef::new(JobOrder::Priority)
                            .integer()
                            .not_null()
                            .default("1".to_owned()),
                    )
                    .col(
                        ColumnDef::new(JobOrder::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(JobOrder::UpdatedAt)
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
            .drop_table(Table::drop().table(JobOrder::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
#[iden = "job_orders"]
pub enum JobOrder {
    Table,
    Id,
    OrderNumber,
    Title,
    Description,
    Status,
    Priority,
    CreatedAt,
    UpdatedAt,
}
