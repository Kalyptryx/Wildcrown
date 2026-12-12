use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    enemy_kingdom::{EnemyGuard, EnemyOutpost},
    inventory::Inventory,
    military::CombatStats,
    slots::{BuildSlot, BuildSlotState, BuildingType},
    villagers::{Job, Villager, VillagerStatus},
};

pub const DAY_LENGTH_SECONDS: f32 = 60.0;
const DAYLIGHT_SECONDS: f32 = 30.0;
const PRODUCTION_INTERVAL_SECONDS: f32 = 10.0;

#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
pub struct DayNightCycle {
    pub day: u32,
    pub elapsed_seconds: f32,
    pub is_day: bool,
    pub(crate) production_elapsed: f32,
    pub(crate) blacksmith_intervals: u32,
    pub(crate) stone_mine_elapsed: f32,
}

impl Default for DayNightCycle {
    fn default() -> Self {
        Self {
            day: 1,
            elapsed_seconds: 0.0,
            is_day: true,
            production_elapsed: 0.0,
            blacksmith_intervals: 0,
            stone_mine_elapsed: 0.0,
        }
    }
}

pub fn advance_economy(
    time: Res<Time>,
    mut cycle: ResMut<DayNightCycle>,
    mut inventory: ResMut<Inventory>,
    slots: Query<&BuildSlot>,
    mut villagers: Query<(Entity, &mut Villager, &mut CombatStats), Without<EnemyGuard>>,
    outposts: Query<&EnemyOutpost>,
    mut commands: Commands,
) {
    let delta = time.delta_secs();
    cycle.elapsed_seconds += delta;
    let new_day = cycle.elapsed_seconds >= DAY_LENGTH_SECONDS;
    if new_day {
        cycle.elapsed_seconds %= DAY_LENGTH_SECONDS;
        cycle.day += 1;
    }
    cycle.is_day = cycle.elapsed_seconds < DAYLIGHT_SECONDS;

    if cycle.is_day {
        cycle.production_elapsed += delta;
        while cycle.production_elapsed >= PRODUCTION_INTERVAL_SECONDS {
            cycle.production_elapsed -= PRODUCTION_INTERVAL_SECONDS;
            cycle.blacksmith_intervals += 1;
            produce_resources(
                &slots,
                &mut villagers,
                &mut inventory,
                cycle.blacksmith_intervals % 2 == 0,
            );
        }

        if has_building(&slots, BuildingType::StoneMine) {
            cycle.stone_mine_elapsed += delta;
            while cycle.stone_mine_elapsed >= 20.0 {
                cycle.stone_mine_elapsed -= 20.0;
                inventory.stone += 2;
            }
        }
    } else {
        cycle.production_elapsed = 0.0;
        cycle.stone_mine_elapsed = 0.0;
    }

    if new_day {
        let captured_outposts = outposts.iter().filter(|outpost| outpost.captured).count() as u32;
        inventory.gold += captured_outposts * 25;
        settle_day(&mut inventory, &mut villagers, &mut commands);
    }
}

pub fn update_day_night_lighting(
    cycle: Res<DayNightCycle>,
    mut last_phase: Local<Option<bool>>,
    mut lights: Query<&mut DirectionalLight>,
) {
    if *last_phase == Some(cycle.is_day) {
        return;
    }

    *last_phase = Some(cycle.is_day);
    let illuminance = if cycle.is_day { 12_000.0 } else { 900.0 };
    for mut light in &mut lights {
        light.illuminance = illuminance;
    }
}

fn produce_resources(
    slots: &Query<&BuildSlot>,
    villagers: &mut Query<(Entity, &mut Villager, &mut CombatStats), Without<EnemyGuard>>,
    inventory: &mut Inventory,
    blacksmith_batch: bool,
) {
    for (_, villager, _) in villagers.iter_mut() {
        if villager.status != VillagerStatus::Satisfied || villager.hunger > 0.0 {
            continue;
        }

        match villager.job {
            Job::Farmer if has_building(slots, BuildingType::Farm) => inventory.food += 3,
            Job::Lumberjack if has_building(slots, BuildingType::LumberMill) => {
                inventory.wood += 2;
            }
            Job::Blacksmith
                if blacksmith_batch
                    && has_building(slots, BuildingType::Blacksmith)
                    && inventory.wood >= 2
                    && inventory.stone >= 3 =>
            {
                inventory.wood -= 2;
                inventory.stone -= 3;
                inventory.weapons += 1;
                inventory.armor += 1;
            }
            Job::Unemployed | Job::Farmer | Job::Lumberjack | Job::Blacksmith | Job::Soldier => {}
        }
    }
}

fn settle_day(
    inventory: &mut Inventory,
    villagers: &mut Query<(Entity, &mut Villager, &mut CombatStats), Without<EnemyGuard>>,
    commands: &mut Commands,
) {
    for (entity, mut villager, combat) in villagers.iter_mut() {
        if inventory.food >= 2 {
            inventory.food -= 2;
            villager.hunger = (villager.hunger - 25.0).max(0.0);
        } else {
            villager.hunger = (villager.hunger + 30.0).min(100.0);
        }

        if villager.hunger >= 100.0 {
            commands.entity(entity).despawn();
            continue;
        }

        villager.daily_wage = match villager.job {
            Job::Soldier => combat.daily_wage(),
            Job::Unemployed => 0,
            Job::Farmer | Job::Lumberjack | Job::Blacksmith => 5,
        };
        if villager.daily_wage > 0 && inventory.gold >= villager.daily_wage {
            inventory.gold -= villager.daily_wage;
            villager.status = if villager.hunger > 0.0 {
                VillagerStatus::Hungry
            } else {
                VillagerStatus::Satisfied
            };
        } else if villager.daily_wage > 0 {
            villager.status = VillagerStatus::Strike;
        } else {
            villager.status = if villager.hunger > 0.0 {
                VillagerStatus::Hungry
            } else {
                VillagerStatus::Satisfied
            };
        }
    }
}

fn has_building(slots: &Query<&BuildSlot>, building: BuildingType) -> bool {
    slots.iter().any(|slot| {
        matches!(
            &slot.state,
            BuildSlotState::Built { building_type } if *building_type == building
        )
    })
}
