pub use sea_orm_migration::prelude::*;

mod m20220101_000001_create_table;
mod m20260314_082758_seed_post;
mod m20260324_020602_user;
mod m20260324_021056_seed_user;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_create_table::Migration),
            Box::new(m20260314_082758_seed_post::Migration),
            Box::new(m20260324_020602_user::Migration),
            Box::new(m20260324_021056_seed_user::Migration),
        ]
    }
}
