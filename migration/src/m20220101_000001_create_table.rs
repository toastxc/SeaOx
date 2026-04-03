use crate::extension::postgres::Type;
use crate::sea_orm::{DbBackend, EnumIter, Schema};
use sea_orm_migration::{prelude::*, schema::*};
// use sea_orm_migration::prelude::extension::postgres::Type;

use crate::sea_orm::DeriveActiveEnum;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "category")]
pub enum Category {
    #[sea_orm(string_value = "Feed")]
    Feed,
    #[sea_orm(string_value = "Store")]
    Store,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace the sample below with your own migration scripts
        // todo!();

        let schema = Schema::new(DbBackend::Postgres);
        manager
            .create_type(
                schema
                    .create_enum_from_active_enum::<Category>()
                    .expect("Postgres only"),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table("post")
                    .if_not_exists()
                    .col(pk_auto("id"))
                    .col(string("title"))
                    .col(string("text"))
                    .col(enumeration_null("category", "category", ["Feed", "Store"]))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace the sample below with your own migration scripts
        manager
            .drop_table(Table::drop().table("post").to_owned())
            .await
    }
}
