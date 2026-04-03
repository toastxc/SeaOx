use sea_orm_migration::prelude::*;
// use dotenv;
use dotenv::dotenv;
use sea_orm_migration::cli::run_cli;
use std::env;

#[tokio::main]
async fn main() {
    dotenv().unwrap();
    println!("{}", env::var("DB_USERNAME").unwrap());

    cli::run_cli(migration::Migrator).await;
}
