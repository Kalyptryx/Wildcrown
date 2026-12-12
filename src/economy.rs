use bevy::prelude::*;

use crate::{
    inventory::Inventory,
    slots::{BuildSlot, BuildSlotState, BuildingType},
    villagers::{Job, Villager, VillagerStatus},
};

pub const DAY_LENGTH_SECONDS: f32 = 60.0;
const DAYLIGHT_SECONDS: f32 = 30.0;
const PRODUCTION_INTERVAL_SECONDS: f32 = 10.0;

#[derive(Resource, Debug)]
pub struct DayNightCycle {
    pub day: u32,
    pub elapsed_seconds: f32,
    pub is_day: bool,
    production_elapsed: f32,
}

impl Default for DayNightCycle {
    fn default() -> Self {
        Self {
            day: 1,
            elapsed_seconds: 0.0,
            is_day: true,
            production_elapsed: 0.0,
        }
    }
}

pub fn advance_economy(
    time: Res<Time>,
    mut cycle: ResMut<DayNightCycle>,
    mut inventory: ResMut<Inventory>,
    slots: Query<&BuildSlot>,
    mut villagers: Query<(Entity, &mut Villager)>,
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
            produce_resources(&slots, &mut villagers, &mut inventory);
        }
    } else {
        cycle.production_elapsed = 0.0;
    }

    if new_day {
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
    villagers: &mut Query<(Entity, &mut Villager)>,
    inventory: &mut Inventory,
) {
    for (_, villager) in villagers.iter_mut() {
        if villager.status != VillagerStatus::Satisfied || villager.hunger > 0.0 {
            continue;
        }

        match villager.job {
            Job::Farmer if has_building(slots, BuildingType::Farm) => inventory.food += 3,
            Job::Lumberjack if has_building(slots, BuildingType::LumberMill) => {
                inventory.wood += 2;
            }
            Job::Unemployed | Job::Farmer | Job::Lumberjack => {}
        }
    }
}

fn settle_day(
    inventory: &mut Inventory,
    villagers: &mut Query<(Entity, &mut Villager)>,
    commands: &mut Commands,
) {
    for (entity, mut villager) in villagers.iter_mut() {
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

        if villager.job != Job::Unemployed {
            if inventory.gold >= villager.daily_wage {
                inventory.gold -= villager.daily_wage;
                villager.status = if villager.hunger > 0.0 {
                    VillagerStatus::Hungry
                } else {
                    VillagerStatus::Satisfied
                };
            } else {
                villager.status = VillagerStatus::Strike;
            }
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
