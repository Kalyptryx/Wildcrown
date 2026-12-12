use bevy::prelude::*;

/// Materials awarded when a blocked building plot is cleared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceType {
    Wood,
    Stone,
}

/// Player-owned crafting materials.
#[derive(Resource, Debug, Default)]
pub struct Inventory {
    pub wood: u32,
    pub stone: u32,
}

impl Inventory {
    pub fn add(&mut self, kind: ResourceType, amount: u32) {
        match kind {
            ResourceType::Wood => self.wood += amount,
            ResourceType::Stone => self.stone += amount,
        }
    }
}
