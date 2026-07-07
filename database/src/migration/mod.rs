pub mod m20260324_020602_user;

use crate::Migrator;
pub use sea_orm_migration::prelude::*;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20260324_020602_user::Migration)]
    }
}
