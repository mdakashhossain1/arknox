use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// An order line keeps its product's title in every language it had when the order was
/// placed, so a Hindi or Arabic client reads it in their language. Lines placed before keep
/// the product's translations as they are now; English stays the line's own title.
const UP: &str = r"
ALTER TABLE store_order_items ADD COLUMN title_hi varchar, ADD COLUMN title_ar varchar;
UPDATE store_order_items i
    SET title_hi = nullif(p.title_hi, ''), title_ar = nullif(p.title_ar, '')
    FROM store_products p WHERE p.id = i.product_id;
";

const DOWN: &str = r"
ALTER TABLE store_order_items DROP COLUMN title_hi, DROP COLUMN title_ar;
";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(UP).await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(DOWN).await?;
        Ok(())
    }
}
