use loco_rs::prelude::*;
use rand::random;
use sea_orm::{sea_query::Expr, PaginatorTrait};

pub use super::_entities::staff_backup_codes::{self, ActiveModel, Column, Entity, Model};
use crate::secrets::Keyring;

pub const CODES_PER_PERSON: usize = 10;
const LENGTH: usize = 8;
/// Crockford base32, which leaves out the letters that read like digits.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

impl ActiveModelBehavior for ActiveModel {}

fn generate() -> String {
    random::<[u8; LENGTH]>()
        .iter()
        .map(|byte| char::from(ALPHABET[usize::from(byte % 32)]))
        .collect()
}

#[must_use]
pub fn normalize(input: &str) -> Option<String> {
    let code: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        })
        .collect();
    (code.len() == LENGTH && code.bytes().all(|byte| ALPHABET.contains(&byte))).then_some(code)
}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn replace_all<C: ConnectionTrait>(
        db: &C,
        keys: &Keyring,
        staff_id: i64,
    ) -> ModelResult<Vec<String>> {
        Self::delete_all(db, staff_id).await?;
        let mut codes = Vec::with_capacity(CODES_PER_PERSON);
        for _ in 0..CODES_PER_PERSON {
            let code = generate();
            let (key_id, code_hash) = keys.hash(code.as_bytes());
            ActiveModel {
                staff_id: Set(staff_id),
                code_hash: Set(code_hash),
                key_id: Set(key_id),
                ..Default::default()
            }
            .insert(db)
            .await?;
            codes.push(format!("{}-{}", &code[..4], &code[4..]));
        }
        Ok(codes)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn spend<C: ConnectionTrait>(
        db: &C,
        keys: &Keyring,
        staff_id: i64,
        input: &str,
    ) -> ModelResult<bool> {
        let Some(code) = normalize(input) else {
            return Ok(false);
        };
        for (key_id, code_hash) in keys.hashes(code.as_bytes()) {
            let spent = Entity::update_many()
                .col_expr(Column::UsedAt, Expr::current_timestamp())
                .filter(Column::StaffId.eq(staff_id))
                .filter(Column::KeyId.eq(key_id))
                .filter(Column::CodeHash.eq(code_hash))
                .filter(Column::UsedAt.is_null())
                .exec(db)
                .await?;
            if spent.rows_affected > 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn count_unused<C: ConnectionTrait>(db: &C, staff_id: i64) -> ModelResult<u64> {
        Ok(Entity::find()
            .filter(Column::StaffId.eq(staff_id))
            .filter(Column::UsedAt.is_null())
            .count(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn delete_all<C: ConnectionTrait>(db: &C, staff_id: i64) -> ModelResult<()> {
        Entity::delete_many()
            .filter(Column::StaffId.eq(staff_id))
            .exec(db)
            .await?;
        Ok(())
    }
}
