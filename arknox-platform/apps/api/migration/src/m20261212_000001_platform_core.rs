use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "organizations",
            &[
                ("id", ColType::PkAuto),
                ("pid", ColType::UuidUniq),
                ("name", ColType::String),
            ],
            &[],
        )
        .await?;
        create_table(
            m,
            "memberships",
            &[("id", ColType::PkAuto), ("role", ColType::String)],
            &[("organization", ""), ("user", "")],
        )
        .await?;
        m.create_index(
            Index::create()
                .name("idx_memberships_org_user")
                .table(Alias::new("memberships"))
                .col(Alias::new("organization_id"))
                .col(Alias::new("user_id"))
                .unique()
                .to_owned(),
        )
        .await?;
        create_table(
            m,
            "api_keys",
            &[
                ("id", ColType::PkAuto),
                ("pid", ColType::UuidUniq),
                ("name", ColType::String),
                ("prefix", ColType::String),
                ("key_hash", ColType::StringUniq),
                ("last_used_at", ColType::TimestampWithTimeZoneNull),
                ("revoked_at", ColType::TimestampWithTimeZoneNull),
            ],
            &[("organization", "")],
        )
        .await?;
        create_table(
            m,
            "audit_logs",
            &[
                ("id", ColType::PkAuto),
                ("organization_id", ColType::BigIntegerNull),
                ("user_id", ColType::BigIntegerNull),
                ("action", ColType::String),
                ("ip", ColType::StringNull),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for table in ["audit_logs", "api_keys", "memberships", "organizations"] {
            drop_table(m, table).await?;
        }
        Ok(())
    }
}
