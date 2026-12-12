use std::{
    fs,
    io,
    path::PathBuf,
    time::Duration,
};

use bevy::{
    ecs::system::SystemParam,
    prelude::*,
};
use serde::{Deserialize, Serialize};

use crate::{
    economy::DayNightCycle,
    enemy_kingdom::{
        EnemyGuard, EnemyKingdomAssets, EnemyOutpost, OutpostFlag, RewardChest,
    },
    inventory::{Inventory, ResourceType},
    military::{CombatStats, PlayerCombat, SquadRoster, SquadState, WeaponTier},
    player::{Player, PlayerLook, PlayerMotion},
    research::{
        BlueprintId, FragmentAssets, FragmentPickup, ResearchNotice, ResearchState,
    },
    slots::{BuildSlot, BuildSlotState, SlotIndex},
    villagers::{
        Job, SpawnSequence, Villager, VillagerAssets, VillagerSpawnTimer, VillagerStatus,
    },
    AppState,
};

const SAVE_FORMAT_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuAction {
    NewGame,
    LoadGame,
    Save,
}

#[derive(Resource, Default)]
pub(crate) struct MenuActionQueue(pub(crate) Option<MenuAction>);

#[derive(Resource, Debug)]
pub(crate) struct SaveStatus {
    pub(crate) has_save: bool,
    pub(crate) message: String,
}

impl Default for SaveStatus {
    fn default() -> Self {
        Self {
            has_save: false,
            message: "Noch kein Spielstand vorhanden.".to_owned(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct SaveGameData {
    format_version: u32,
    player: PlayerSave,
    inventory: InventorySave,
    cycle: DayNightCycle,
    slots: Vec<SlotSave>,
    villagers: Vec<VillagerSave>,
    research: ResearchState,
    player_squad_command: SquadState,
    villager_spawn_elapsed: f32,
    spawn_sequence: u64,
    outposts: Vec<OutpostSave>,
    fragments: Vec<FragmentSave>,
    reward_chests: Vec<TransformSave>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PlayerSave {
    position: [f32; 3],
    rotation: [f32; 4],
    yaw: f32,
    pitch: f32,
    vertical_speed: f32,
    hp: f32,
    attack_cooldown: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct InventorySave {
    wood: u32,
    stone: u32,
    food: u32,
    gold: u32,
    weapons: u32,
    armor: u32,
}

impl From<&Inventory> for InventorySave {
    fn from(inventory: &Inventory) -> Self {
        Self {
            wood: inventory.wood,
            stone: inventory.stone,
            food: inventory.food,
            gold: inventory.gold,
            weapons: inventory.weapons,
            armor: inventory.armor,
        }
    }
}

impl InventorySave {
    fn apply_to(&self, inventory: &mut Inventory) {
        inventory.wood = self.wood;
        inventory.stone = self.stone;
        inventory.food = self.food;
        inventory.gold = self.gold;
        inventory.weapons = self.weapons;
        inventory.armor = self.armor;
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SlotSave {
    id: u32,
    position: [f32; 3],
    state: BuildSlotState,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct VillagerSave {
    position: [f32; 3],
    rotation: [f32; 4],
    name: String,
    job: Job,
    hunger: f32,
    daily_wage: u32,
    target_position: [f32; 3],
    status: VillagerStatus,
    home_position: [f32; 3],
    work_position: [f32; 3],
    route_index: usize,
    combat: CombatStats,
    in_squad: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TransformSave {
    position: [f32; 3],
    rotation: [f32; 4],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct GuardSave {
    transform: TransformSave,
    combat: CombatStats,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct OutpostSave {
    position: [f32; 3],
    captured: bool,
    initial_guard_count: u8,
    guards: Vec<GuardSave>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct FragmentSave {
    blueprint: BlueprintId,
    transform: TransformSave,
}

#[derive(SystemParam)]
pub(crate) struct SaveWorld<'w, 's> {
    inventory: Res<'w, Inventory>,
    cycle: Res<'w, DayNightCycle>,
    research: Res<'w, ResearchState>,
    roster: Res<'w, SquadRoster>,
    spawn_timer: Res<'w, VillagerSpawnTimer>,
    spawn_sequence: Res<'w, SpawnSequence>,
    player: Query<
        'w,
        's,
        (
            &'static Transform,
            &'static PlayerLook,
            &'static PlayerMotion,
            &'static PlayerCombat,
        ),
        With<Player>,
    >,
    slots: Query<'w, 's, (&'static SlotIndex, &'static Transform, &'static BuildSlot)>,
    villagers: Query<
        'w,
        's,
        (
            Entity,
            &'static Transform,
            &'static Villager,
            &'static CombatStats,
        ),
        Without<EnemyGuard>,
    >,
    outposts: Query<
        'w,
        's,
        (Entity, &'static Transform, &'static EnemyOutpost),
        Without<OutpostFlag>,
    >,
    guards: Query<'w, 's, (&'static Transform, &'static CombatStats, &'static EnemyGuard)>,
    fragments: Query<'w, 's, (&'static Transform, &'static FragmentPickup)>,
    reward_chests: Query<'w, 's, &'static Transform, With<RewardChest>>,
}

#[derive(SystemParam)]
struct RestoreAssets<'w> {
    villagers: Res<'w, VillagerAssets>,
    enemies: Res<'w, EnemyKingdomAssets>,
    fragments: Res<'w, FragmentAssets>,
}

#[derive(SystemParam)]
struct DynamicEntities<'w, 's> {
    villagers: Query<'w, 's, Entity, With<Villager>>,
    guards: Query<'w, 's, Entity, With<EnemyGuard>>,
    fragments: Query<'w, 's, Entity, With<FragmentPickup>>,
    reward_chests: Query<'w, 's, Entity, With<RewardChest>>,
}

#[derive(SystemParam)]
pub(crate) struct RestoreWorld<'w, 's> {
    commands: Commands<'w, 's>,
    inventory: ResMut<'w, Inventory>,
    cycle: ResMut<'w, DayNightCycle>,
    research: ResMut<'w, ResearchState>,
    notice: ResMut<'w, ResearchNotice>,
    roster: ResMut<'w, SquadRoster>,
    spawn_timer: ResMut<'w, VillagerSpawnTimer>,
    spawn_sequence: ResMut<'w, SpawnSequence>,
    assets: RestoreAssets<'w>,
    slots: Query<
        'w,
        's,
        (&'static SlotIndex, &'static mut Transform, &'static mut BuildSlot),
        Without<Player>,
    >,
    player: Query<
        'w,
        's,
        (
            &'static mut Transform,
            &'static mut PlayerLook,
            &'static mut PlayerMotion,
            &'static mut PlayerCombat,
        ),
        With<Player>,
    >,
    dynamic_entities: DynamicEntities<'w, 's>,
    outposts: Query<
        'w,
        's,
        (
            Entity,
            &'static mut Transform,
            &'static mut EnemyOutpost,
            &'static mut MeshMaterial3d<StandardMaterial>,
        ),
        (Without<OutpostFlag>, Without<Player>, Without<BuildSlot>),
    >,
    flags: Query<
        'w,
        's,
        &'static mut MeshMaterial3d<StandardMaterial>,
        (With<OutpostFlag>, Without<EnemyOutpost>),
    >,
}

pub(crate) fn refresh_save_status(mut status: ResMut<SaveStatus>) {
    match save_path() {
        Ok(path) => {
            status.has_save = path.is_file();
            if status.has_save {
                status.message = "Spielstand gefunden.".to_owned();
            }
        }
        Err(error) => {
            status.has_save = false;
            status.message = format!("Speicherort nicht verfügbar: {error}");
            bevy::log::error!("{}", status.message);
        }
    }
}

pub(crate) fn process_save_action(
    mut actions: ResMut<MenuActionQueue>,
    world: SaveWorld,
    mut status: ResMut<SaveStatus>,
) {
    if actions.0 != Some(MenuAction::Save) {
        return;
    }
    actions.0 = None;
    let data = match capture_save_data(&world) {
        Ok(data) => data,
        Err(error) => {
            report_error(&mut status, format!("Speichern fehlgeschlagen: {error}"));
            return;
        }
    };
    match write_save(&data) {
        Ok(path) => {
            status.has_save = true;
            status.message = format!("Spiel gespeichert: {}", path.display());
        }
        Err(error) => report_error(
            &mut status,
            format!("Speichern fehlgeschlagen: {error}"),
        ),
    }
}

pub(crate) fn process_new_or_load_action(
    mut actions: ResMut<MenuActionQueue>,
    mut world: RestoreWorld,
    mut status: ResMut<SaveStatus>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Some(action) = actions.0 else {
        return;
    };
    if action == MenuAction::Save {
        return;
    }
    actions.0 = None;

    let data = match action {
        MenuAction::NewGame => new_game_data(),
        MenuAction::LoadGame => match read_save() {
            Ok(data) => data,
            Err(error) => {
                report_error(&mut status, format!("Laden fehlgeschlagen: {error}"));
                return;
            }
        },
        MenuAction::Save => return,
    };

    if let Err(error) = apply_save_data(&mut world, &data) {
        report_error(&mut status, format!("Spielstand konnte nicht angewendet werden: {error}"));
        return;
    }
    status.has_save = save_path().is_ok_and(|path| path.is_file());
    status.message = if action == MenuAction::NewGame {
        "Neues Spiel gestartet.".to_owned()
    } else {
        "Spielstand geladen.".to_owned()
    };
    next_state.set(AppState::InGame);
}

fn capture_save_data(world: &SaveWorld) -> Result<SaveGameData, String> {
    let (player_transform, player_look, player_motion, player_combat) = world
        .player
        .single()
        .map_err(|error| format!("Spieler nicht verfügbar: {error}"))?;

    let player = PlayerSave {
        position: vec3_to_array(player_transform.translation),
        rotation: quat_to_array(player_transform.rotation),
        yaw: player_look.yaw,
        pitch: player_look.pitch,
        vertical_speed: player_motion.vertical_speed,
        hp: player_combat.hp,
        attack_cooldown: player_combat.attack_cooldown,
    };

    let mut slots: Vec<_> = world
        .slots
        .iter()
        .map(|(index, transform, slot)| SlotSave {
            id: index.0,
            position: vec3_to_array(transform.translation),
            state: slot.state.clone(),
        })
        .collect();
    slots.sort_by_key(|slot| slot.id);

    let villagers = world
        .villagers
        .iter()
        .map(|(entity, transform, villager, combat)| VillagerSave {
            position: vec3_to_array(transform.translation),
            rotation: quat_to_array(transform.rotation),
            name: villager.name.clone(),
            job: villager.job,
            hunger: villager.hunger,
            daily_wage: villager.daily_wage,
            target_position: vec3_to_array(villager.target_position),
            status: villager.status,
            home_position: vec3_to_array(villager.home_position),
            work_position: vec3_to_array(villager.work_position),
            route_index: villager.route_index,
            combat: *combat,
            in_squad: world.roster.members.contains(&entity),
        })
        .collect();

    let outpost_entities: Vec<_> = world.outposts.iter().collect();
    let outposts = outpost_entities
        .iter()
        .map(|(entity, transform, outpost)| {
            let guards = world
                .guards
                .iter()
                .filter(|(_, _, guard)| guard.outpost == *entity)
                .map(|(transform, combat, _)| GuardSave {
                    transform: transform_save(transform),
                    combat: *combat,
                })
                .collect();
            OutpostSave {
                position: vec3_to_array(transform.translation),
                captured: outpost.captured,
                initial_guard_count: outpost.initial_guard_count,
                guards,
            }
        })
        .collect();

    Ok(SaveGameData {
        format_version: SAVE_FORMAT_VERSION,
        player,
        inventory: InventorySave::from(&world.inventory),
        cycle: world.cycle.clone(),
        slots,
        villagers,
        research: world.research.clone(),
        player_squad_command: world.roster.command,
        villager_spawn_elapsed: world.spawn_timer.0.elapsed().as_secs_f32(),
        spawn_sequence: world.spawn_sequence.0,
        outposts,
        fragments: world
            .fragments
            .iter()
            .map(|(transform, fragment)| FragmentSave {
                blueprint: fragment.blueprint,
                transform: transform_save(transform),
            })
            .collect(),
        reward_chests: world.reward_chests.iter().map(transform_save).collect(),
    })
}

fn apply_save_data(world: &mut RestoreWorld, data: &SaveGameData) -> Result<(), String> {
    if data.format_version != SAVE_FORMAT_VERSION {
        return Err(format!(
            "nicht unterstützte Spielstand-Version {} (erwartet {})",
            data.format_version, SAVE_FORMAT_VERSION
        ));
    }

    let mut saved_slot_ids: Vec<_> = data.slots.iter().map(|slot| slot.id).collect();
    let mut current_slot_ids: Vec<_> = world.slots.iter().map(|(index, _, _)| index.0).collect();
    saved_slot_ids.sort_unstable();
    current_slot_ids.sort_unstable();
    if saved_slot_ids != current_slot_ids {
        return Err("die gespeicherten Bauplätze passen nicht zu dieser Spielversion".to_owned());
    }
    let outpost_count = world.outposts.iter().count();
    if data.outposts.len() != outpost_count {
        return Err("die gespeicherten Außenposten passen nicht zu dieser Spielversion".to_owned());
    }

    {
        let (mut transform, mut look, mut motion, mut combat) = world
            .player
            .single_mut()
            .map_err(|error| format!("Spieler nicht verfügbar: {error}"))?;
        transform.translation = array_to_vec3(data.player.position);
        transform.rotation = array_to_quat(data.player.rotation);
        look.yaw = data.player.yaw;
        look.pitch = data.player.pitch;
        motion.vertical_speed = data.player.vertical_speed;
        combat.hp = data.player.hp;
        combat.attack_cooldown = data.player.attack_cooldown;
    }

    data.inventory.apply_to(&mut world.inventory);
    *world.cycle = data.cycle.clone();
    *world.research = data.research.clone();
    world.roster.members.clear();
    world.roster.command = data.player_squad_command;
    world.roster.status_message.clear();
    world.roster.message_timer = 0.0;
    world.notice.message.clear();
    world.notice.seconds_remaining = 0.0;
    world.spawn_timer.0.reset();
    world.spawn_timer.0.set_elapsed(Duration::from_secs_f32(
        data.villager_spawn_elapsed.clamp(0.0, 14.999),
    ));
    world.spawn_sequence.0 = data.spawn_sequence;

    for (index, mut transform, mut slot) in &mut world.slots {
        let saved = data
            .slots
            .iter()
            .find(|saved| saved.id == index.0)
            .ok_or_else(|| format!("Bauplatz {} fehlt im Spielstand", index.0))?;
        transform.translation = array_to_vec3(saved.position);
        slot.state = saved.state.clone();
    }

    for entity in &world.dynamic_entities.villagers {
        world.commands.entity(entity).despawn();
    }
    for entity in &world.dynamic_entities.guards {
        world.commands.entity(entity).despawn();
    }
    for entity in &world.dynamic_entities.fragments {
        world.commands.entity(entity).despawn();
    }
    for entity in &world.dynamic_entities.reward_chests {
        world.commands.entity(entity).despawn();
    }

    for saved in &data.villagers {
        let position = array_to_vec3(saved.position);
        let material = match saved.job {
            Job::Unemployed => world.assets.villagers.unemployed.clone(),
            Job::Farmer => world.assets.villagers.farmer.clone(),
            Job::Lumberjack => world.assets.villagers.lumberjack.clone(),
            Job::Blacksmith => world.assets.villagers.blacksmith.clone(),
            Job::Soldier => world.assets.villagers.soldier.clone(),
        };
        let villager = world
            .commands
            .spawn((
                Mesh3d(world.assets.villagers.capsule.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(position)
                    .with_rotation(array_to_quat(saved.rotation)),
                Villager {
                    name: saved.name.clone(),
                    job: saved.job,
                    hunger: saved.hunger,
                    daily_wage: saved.daily_wage,
                    target_position: array_to_vec3(saved.target_position),
                    status: saved.status,
                    home_position: array_to_vec3(saved.home_position),
                    work_position: array_to_vec3(saved.work_position),
                    route_index: saved.route_index,
                },
                saved.combat,
            ))
            .id();
        if saved.in_squad {
            world.roster.members.push(villager);
        }
    }
    for (entity, mut transform, mut outpost, mut material) in &mut world.outposts {
        let saved = data
            .outposts
            .iter()
            .min_by(|left, right| {
                distance_squared(left.position, transform.translation)
                    .total_cmp(&distance_squared(right.position, transform.translation))
            })
            .ok_or_else(|| "Außenposten fehlt im Spielstand".to_owned())?;
        transform.translation = array_to_vec3(saved.position);
        outpost.captured = saved.captured;
        outpost.initial_guard_count = saved.initial_guard_count;
        let wanted_material = if saved.captured {
            world.assets.enemies.captured_material.clone()
        } else {
            world.assets.enemies.enemy_material.clone()
        };
        material.0 = wanted_material.clone();
        if let Ok(mut flag_material) = world.flags.get_mut(outpost.flag) {
            flag_material.0 = wanted_material;
        } else {
            return Err(format!("Flagge für Außenposten {entity:?} fehlt"));
        }
        for guard in &saved.guards {
            world.commands.spawn((
                Mesh3d(world.assets.enemies.guard_mesh.clone()),
                MeshMaterial3d(world.assets.enemies.guard_material.clone()),
                Transform::from_translation(array_to_vec3(guard.transform.position))
                    .with_rotation(array_to_quat(guard.transform.rotation)),
                guard.combat,
                EnemyGuard { outpost: entity },
            ));
        }
    }

    for saved in &data.fragments {
        crate::research::spawn_fragment(
            &mut world.commands,
            &world.assets.fragments,
            saved.blueprint,
            array_to_vec3(saved.transform.position),
            array_to_quat(saved.transform.rotation),
            0.0,
        );
    }
    for saved in &data.reward_chests {
        world.commands.spawn((
            Mesh3d(world.assets.enemies.chest_mesh.clone()),
            MeshMaterial3d(world.assets.enemies.chest_material.clone()),
            Transform::from_translation(array_to_vec3(saved.position))
                .with_rotation(array_to_quat(saved.rotation)),
            RewardChest,
        ));
    }
    Ok(())
}

fn new_game_data() -> SaveGameData {
    let positions = [
        Vec3::new(-3.0, 0.5, -3.0),
        Vec3::new(-1.0, 0.5, -3.0),
        Vec3::new(1.0, 0.5, -3.0),
        Vec3::new(3.0, 0.5, -3.0),
        Vec3::new(5.0, 0.5, -3.0),
    ];
    let slot_states = [
        BuildSlotState::Blocked {
            resource_type: ResourceType::Wood,
            hits_remaining: 2,
        },
        BuildSlotState::Blocked {
            resource_type: ResourceType::Wood,
            hits_remaining: 2,
        },
        BuildSlotState::Blocked {
            resource_type: ResourceType::Stone,
            hits_remaining: 2,
        },
        BuildSlotState::Blocked {
            resource_type: ResourceType::Stone,
            hits_remaining: 2,
        },
        BuildSlotState::Empty,
    ];
    let slots = positions
        .into_iter()
        .zip(slot_states)
        .enumerate()
        .map(|(id, (position, state))| SlotSave {
            id: id as u32,
            position: vec3_to_array(position),
            state,
        })
        .collect();
    let outpost_position = Vec3::new(0.0, 1.1, -12.0);
    let guard_offsets = [
        Vec3::new(-1.8, 0.75, 1.3),
        Vec3::new(1.8, 0.75, 1.3),
        Vec3::new(0.0, 0.75, -2.0),
    ];
    let guards = guard_offsets
        .into_iter()
        .enumerate()
        .map(|(index, offset)| {
            let training_level = if index == 2 { 2 } else { 1 };
            GuardSave {
                transform: TransformSave {
                    position: vec3_to_array(outpost_position - Vec3::Y * 1.1 + offset),
                    rotation: quat_to_array(Quat::IDENTITY),
                },
                combat: CombatStats {
                    hp: 80.0 + f32::from(training_level - 1) * 20.0,
                    training_level,
                    weapon_tier: WeaponTier::Basic,
                    armor_tier: ArmorTier::Leather,
                    ..default()
                },
            }
        })
        .collect();
    let fragment_rotation = Quat::from_rotation_x(std::f32::consts::FRAC_PI_4);
    let fragment_positions = [
        (BlueprintId::Blacksmith, Vec3::new(-7.0, 0.58, -6.0)),
        (BlueprintId::Blacksmith, Vec3::new(-7.0, 0.58, 0.0)),
        (BlueprintId::Blacksmith, Vec3::new(-7.0, 0.58, 6.0)),
        (BlueprintId::Barracks, Vec3::new(7.0, 0.58, -6.0)),
        (BlueprintId::Barracks, Vec3::new(7.0, 0.58, 0.0)),
        (BlueprintId::Barracks, Vec3::new(7.0, 0.58, 6.0)),
    ];

    SaveGameData {
        format_version: SAVE_FORMAT_VERSION,
        player: PlayerSave {
            position: vec3_to_array(Vec3::new(0.0, 1.65, 5.0)),
            rotation: quat_to_array(Quat::IDENTITY),
            yaw: 0.0,
            pitch: 0.0,
            vertical_speed: 0.0,
            hp: 150.0,
            attack_cooldown: 0.0,
        },
        inventory: InventorySave {
            wood: 30,
            stone: 15,
            food: 20,
            gold: 50,
            weapons: 0,
            armor: 0,
        },
        cycle: DayNightCycle::default(),
        slots,
        villagers: Vec::new(),
        research: ResearchState::default(),
        player_squad_command: SquadState::FollowPlayer,
        villager_spawn_elapsed: 0.0,
        spawn_sequence: 0,
        outposts: vec![OutpostSave {
            position: vec3_to_array(outpost_position),
            captured: false,
            initial_guard_count: 3,
            guards,
        }],
        fragments: fragment_positions
            .into_iter()
            .map(|(blueprint, position)| FragmentSave {
                blueprint,
                transform: TransformSave {
                    position: vec3_to_array(position),
                    rotation: quat_to_array(fragment_rotation),
                },
            })
            .collect(),
        reward_chests: Vec::new(),
    }
}

fn write_save(data: &SaveGameData) -> Result<PathBuf, String> {
    let path = save_path().map_err(|error| error.to_string())?;
    let serialized = serde_json::to_vec_pretty(data).map_err(|error| error.to_string())?;
    fs::write(&path, serialized).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path)
}

fn read_save() -> Result<SaveGameData, String> {
    let path = save_path().map_err(|error| error.to_string())?;
    let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()))
}

fn save_path() -> io::Result<PathBuf> {
    let base = dirs::data_local_dir()
        .or_else(dirs::data_dir)
        .or_else(|| std::env::current_dir().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "kein App-Datenordner gefunden"))?;
    let directory = base.join("Wildcrown");
    fs::create_dir_all(&directory)?;
    Ok(directory.join("savegame.json"))
}

fn report_error(status: &mut SaveStatus, message: String) {
    bevy::log::error!("{message}");
    status.message = message;
    status.has_save = save_path().is_ok_and(|path| path.is_file());
}

fn transform_save(transform: &Transform) -> TransformSave {
    TransformSave {
        position: vec3_to_array(transform.translation),
        rotation: quat_to_array(transform.rotation),
    }
}

fn distance_squared(position: [f32; 3], other: Vec3) -> f32 {
    array_to_vec3(position).distance_squared(other)
}

fn vec3_to_array(value: Vec3) -> [f32; 3] {
    [value.x, value.y, value.z]
}

fn array_to_vec3(value: [f32; 3]) -> Vec3 {
    Vec3::new(value[0], value[1], value[2])
}

fn quat_to_array(value: Quat) -> [f32; 4] {
    [value.x, value.y, value.z, value.w]
}

fn array_to_quat(value: [f32; 4]) -> Quat {
    Quat::from_xyzw(value[0], value[1], value[2], value[3]).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_game_data_round_trips_with_all_resources_and_world_state() {
        let original = new_game_data();
        let json = serde_json::to_string(&original).expect("save should serialize");
        let restored: SaveGameData =
            serde_json::from_str(&json).expect("save should deserialize");

        assert_eq!(restored.format_version, SAVE_FORMAT_VERSION);
        assert_eq!(restored.inventory.wood, 30);
        assert_eq!(restored.inventory.food, 20);
        assert_eq!(restored.inventory.gold, 50);
        assert_eq!(restored.slots.len(), 5);
        assert_eq!(restored.outposts[0].guards.len(), 3);
        assert_eq!(restored.fragments.len(), 6);
    }
}
