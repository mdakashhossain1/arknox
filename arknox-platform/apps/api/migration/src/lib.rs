#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod m20220101_000001_users;
mod m20261212_000001_platform_core;
mod m20261213_000001_staff_auth;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_users::Migration),
            Box::new(m20261212_000001_platform_core::Migration),
            Box::new(m20261213_000001_staff_auth::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
