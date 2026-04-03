use crate::sea_orm::{ActiveModelTrait, Set, TransactionTrait};
use ::entity::post;
use ::entity::post::Entity as Post;
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        let txn = db.begin().await?;
        let a = post::ActiveModel {
            id: Set(0),
            title: Set("cake is so good".to_owned()),
            text: Set("stay manic queen".to_owned()),
            ..Default::default()
        };
        println!("{:?}", a);
        a.insert(db).await?;
        txn.commit().await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
