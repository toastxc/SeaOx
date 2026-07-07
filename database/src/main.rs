use sea_orm_migration::prelude::*;
// use dotenv;
use dotenv::dotenv;
use sea_orm_migration::cli::run_cli;
use std::env;
pub struct Migrator;
pub struct Seeder;
pub mod migration;
pub mod seeder;

struct Both;
#[async_trait::async_trait]
impl MigratorTrait for Both {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        let mut both = Migrator::migrations();
        both.append(&mut Seeder::migrations());
        both
    }
}

#[tokio::main]
async fn main() {
    dotenv().unwrap();
    cli::run_cli(Both).await;
}
