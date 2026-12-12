use loco_rs::prelude::*;

pub use super::_entities::memberships::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}
