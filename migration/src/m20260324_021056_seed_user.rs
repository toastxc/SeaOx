use crate::sea_orm::{ActiveModelTrait, Set, TransactionTrait};
use entity::user;
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        let txn = db.begin().await?;
        let a = user::ActiveModel {
            id: Set(0),
            username: Set("ava".to_owned()),
            password: Set("big-password".to_owned()),
            ..Default::default()
        };
        println!("{:?}", a);
        a.insert(db).await?;
        txn.commit().await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace the sample below with your own migration scripts
        // todo!();
        //
        // manager
        //     .drop_table(Table::drop().table("post").to_owned())
        //     .await
        Ok(())
    }
}
