use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000003_create_data_center_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(DataCenter::Table)
                    .col(
                        ColumnDef::new(DataCenter::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(ColumnDef::new(DataCenter::Name).string().not_null())
                    .col(ColumnDef::new(DataCenter::Location).string().not_null())
                    .col(
                        ColumnDef::new(DataCenter::Capacity)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(DataCenter::CurrentUsage)
                            .integer()
                            .not_null()
                            .default("0".to_owned()),
                    )
                    .col(
                        ColumnDef::new(DataCenter::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(DataCenter::UpdatedAt)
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
            .drop_table(Table::drop().table(DataCenter::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
#[iden = "data_centers"]
pub enum DataCenter {
    Table,
    Id,
    Name,
    Location,
    Capacity,
    CurrentUsage,
    CreatedAt,
    UpdatedAt,
}
