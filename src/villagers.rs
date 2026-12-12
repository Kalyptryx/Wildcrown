use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::military::CombatStats;
use crate::slots::{BuildSlot, BuildSlotState, BuildingType, Storage};

const VILLAGER_SPEED: f32 = 1.5;
const VILLAGER_HEIGHT: f32 = 0.68;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Job {
    #[default]
    Unemployed,
    Farmer,
    Lumberjack,
    Blacksmith,
    Soldier,
}

impl Job {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unemployed => "Arbeitslos",
            Self::Farmer => "Bauer",
            Self::Lumberjack => "Holzfäller",
            Self::Blacksmith => "Schmied",
            Self::Soldier => "Soldat",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Unemployed => Self::Farmer,
            Self::Farmer => Self::Lumberjack,
            Self::Lumberjack => Self::Blacksmith,
            Self::Blacksmith | Self::Soldier => Self::Unemployed,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VillagerStatus {
    #[default]
    Satisfied,
    Hungry,
    Strike,
}

impl VillagerStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Satisfied => "Zufrieden",
            Self::Hungry => "Hungrig",
            Self::Strike => "Streik",
        }
    }
}

#[derive(Component, Debug)]
pub struct Villager {
    pub name: String,
    pub job: Job,
    pub hunger: f32,
    pub daily_wage: u32,
    pub target_position: Vec3,
    pub status: VillagerStatus,
    pub home_position: Vec3,
    pub work_position: Vec3,
    pub route_index: usize,
}

#[derive(Resource)]
pub struct VillagerAssets {
    pub(crate) capsule: Handle<Mesh>,
    pub(crate) unemployed: Handle<StandardMaterial>,
    pub(crate) farmer: Handle<StandardMaterial>,
    pub(crate) lumberjack: Handle<StandardMaterial>,
    pub(crate) blacksmith: Handle<StandardMaterial>,
    pub(crate) soldier: Handle<StandardMaterial>,
}

#[derive(Resource, Default)]
pub(crate) struct SpawnSequence(pub(crate) u64);

#[derive(Resource)]
pub(crate) struct VillagerSpawnTimer(pub(crate) Timer);

impl Default for VillagerSpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(15.0, TimerMode::Repeating))
    }
}

pub fn setup_villager_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(VillagerAssets {
        capsule: meshes.add(Capsule3d::new(0.28, 0.8)),
        unemployed: materials.add(Color::srgb(0.68, 0.70, 0.66)),
        farmer: materials.add(Color::srgb(0.27, 0.68, 0.34)),
        lumberjack: materials.add(Color::srgb(0.66, 0.39, 0.20)),
        blacksmith: materials.add(Color::srgb(0.42, 0.48, 0.58)),
        soldier: materials.add(Color::srgb(0.62, 0.18, 0.22)),
    });
}

/// Adds one villager every 15 seconds while housing and food requirements are met.
pub(crate) fn spawn_villagers(
    time: Res<Time>,
    mut timer: ResMut<VillagerSpawnTimer>,
    mut sequence: ResMut<SpawnSequence>,
    mut commands: Commands,
    mut inventory: ResMut<crate::inventory::Inventory>,
    assets: Res<VillagerAssets>,
    slots: Query<(&Transform, &BuildSlot), Without<Villager>>,
    villagers: Query<Entity, With<Villager>>,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() || inventory.food < 10 {
        return;
    }

    let mut homes = Vec::new();
    for (transform, slot) in &slots {
        if matches!(
            &slot.state,
            BuildSlotState::Built {
                building_type: BuildingType::Hut
            }
        ) {
            homes.push(transform.translation);
        }
    }

    if villagers.iter().count() >= homes.len() * 2 {
        return;
    }
    let Some(home_position) = homes.first().copied() else {
        return;
    };

    sequence.0 = sequence.0.wrapping_add(1);
    let seed = time.elapsed_secs().to_bits() as u64 ^ sequence.0.wrapping_mul(0x9E37_79B9);
    let name = random_name(seed);
    let position = home_position
        + Vec3::new((seed % 3) as f32 * 0.35 - 0.35, VILLAGER_HEIGHT, 0.0);

    commands.spawn((
        Mesh3d(assets.capsule.clone()),
        MeshMaterial3d(assets.unemployed.clone()),
        Transform::from_translation(position),
        Villager {
            name,
            job: Job::Unemployed,
            hunger: 0.0,
            daily_wage: 5,
            target_position: home_position,
            status: VillagerStatus::Satisfied,
            home_position,
            work_position: home_position,
            route_index: 0,
        },
        CombatStats::default(),
    ));

    // Recruiting consumes the food that enabled the new villager to settle.
    inventory.food -= 10;
}

/// Walks villagers between home, a matching work building, and the central storehouse.
pub fn move_villagers(
    time: Res<Time>,
    mut villagers: Query<(&mut Transform, &mut Villager)>,
    slots: Query<(&Transform, &BuildSlot), Without<Villager>>,
    storehouses: Query<&Transform, (With<Storage>, Without<Villager>, Without<BuildSlot>)>,
) {
    let delta = time.delta_secs();
    let mut store_position = storehouses
        .iter()
        .next()
        .map_or(Vec3::new(-2.2, VILLAGER_HEIGHT, 0.2), |transform| {
            transform.translation
        });
    store_position.y = VILLAGER_HEIGHT;

    for (mut transform, mut villager) in &mut villagers {
        if villager.job == Job::Soldier {
            continue;
        }
        let wanted_building = match villager.job {
            Job::Farmer => Some(BuildingType::Farm),
            Job::Lumberjack => Some(BuildingType::LumberMill),
            Job::Blacksmith => Some(BuildingType::Blacksmith),
            Job::Unemployed => None,
            Job::Soldier => None,
        };
        villager.work_position = wanted_building
            .and_then(|wanted| {
                slots.iter().find_map(|(slot_transform, slot)| {
                    matches!(
                        &slot.state,
                        BuildSlotState::Built { building_type } if *building_type == wanted
                    )
                    .then_some(slot_transform.translation)
                })
            })
            .unwrap_or(villager.home_position);

        let mut waypoint = match villager.route_index {
            0 => villager.home_position,
            1 => villager.work_position,
            _ => store_position,
        };
        waypoint.y = VILLAGER_HEIGHT;
        villager.target_position = waypoint;
        let offset = waypoint - transform.translation;
        let distance = offset.length();
        if distance < 0.2 {
            villager.route_index = (villager.route_index + 1) % 3;
            continue;
        }

        let step = (VILLAGER_SPEED * delta).min(distance);
        transform.translation += offset / distance * step;
        transform.translation.y = VILLAGER_HEIGHT;
    }
}

pub fn update_villager_colors(
    assets: Res<VillagerAssets>,
    mut villagers: Query<(&Villager, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (villager, mut material) in &mut villagers {
        let wanted = match villager.job {
            Job::Unemployed => assets.unemployed.clone(),
            Job::Farmer => assets.farmer.clone(),
            Job::Lumberjack => assets.lumberjack.clone(),
            Job::Blacksmith => assets.blacksmith.clone(),
            Job::Soldier => assets.soldier.clone(),
        };
        if material.0 != wanted {
            material.0 = wanted;
        }
    }
}

fn random_name(seed: u64) -> String {
    const FIRST: &[&str] = &[
        "Mira", "Tarin", "Lena", "Borin", "Kaya", "Edda", "Rurik", "Nia", "Jorin", "Sela",
        "Oren", "Fara",
    ];
    const LAST: &[&str] = &[
        "Waldhain", "Eichenfels", "Dämmerbach", "Moosgrund", "Birkenau", "Frosttal",
        "Hohenrain", "Silberquell",
    ];

    let mixed = seed ^ (seed >> 12) ^ seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    format!(
        "{} {}",
        FIRST[(mixed as usize) % FIRST.len()],
        LAST[((mixed >> 17) as usize) % LAST.len()]
    )
}
