//! Atomic document numbering for PR / PO / GR.
//!
//! Previously the numbers were generated with `rand()` inside the service, so two
//! requests in the same day could collide and blow up on the unique constraint
//! (a 500 to the user). The counter now lives in `document_sequences` and is
//! incremented atomically with `INSERT … ON CONFLICT DO UPDATE … RETURNING`.

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240103_000002_create_document_sequences"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(DocumentSequences::Table)
                    .col(
                        ColumnDef::new(DocumentSequences::DocType)
                            .string_len(20)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(DocumentSequences::Period)
                            .string_len(8)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(DocumentSequences::LastNumber)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(DocumentSequences::UpdatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .primary_key(
                        Index::create()
                            .col(DocumentSequences::DocType)
                            .col(DocumentSequences::Period),
                    )
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(DocumentSequences::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(Iden)]
pub enum DocumentSequences {
    Table,
    DocType,
    Period,
    LastNumber,
    UpdatedAt,
}
