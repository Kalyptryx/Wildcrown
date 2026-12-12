use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Materials awarded when a blocked building plot is cleared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceType {
    Wood,
    Stone,
}

/// Shared village stock used for construction and daily upkeep.
#[derive(Resource, Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub wood: u32,
    pub stone: u32,
    pub food: u32,
    pub gold: u32,
    pub weapons: u32,
    pub armor: u32,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            wood: 30,
            stone: 15,
            food: 20,
            gold: 50,
            weapons: 0,
            armor: 0,
        }
    }
}

impl Inventory {
    pub fn add(&mut self, kind: ResourceType, amount: u32) {
        match kind {
            ResourceType::Wood => self.wood += amount,
            ResourceType::Stone => self.stone += amount,
        }
    }
}
