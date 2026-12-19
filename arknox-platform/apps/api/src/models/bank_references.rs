use sea_orm::entity::prelude::*;

pub use super::_entities::bank_references::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}
