pub mod m20260707_021838_mig_seed;
mod m20260707_022221_mig_seed2;

use crate::Seeder;
pub use sea_orm_migration::prelude::*;

#[async_trait::async_trait]
impl MigratorTrait for Seeder {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260707_021838_mig_seed::Migration),
            Box::new(m20260707_022221_mig_seed2::Migration),
        ]
    }
}
