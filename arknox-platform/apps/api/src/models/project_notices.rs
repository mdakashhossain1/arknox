use sea_orm::entity::prelude::*;

pub use super::_entities::project_notices::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}
