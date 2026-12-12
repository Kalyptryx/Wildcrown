use bevy::prelude::*;

use crate::{
    inventory::Inventory,
    military::{ArmorTier, CombatStats, PlayerCombat, SquadRoster, WeaponTier},
    research::ResearchNotice,
    villagers::{Job, Villager},
};

const OUTPOST_POSITION: Vec3 = Vec3::new(0.0, 0.0, -12.0);
const GUARD_AGGRO_RANGE: f32 = 15.0;
const GUARD_ATTACK_RANGE: f32 = 1.8;
const GUARD_ATTACK_INTERVAL: f32 = 1.5;

#[derive(Component, Debug)]
pub struct EnemyOutpost {
    pub captured: bool,
    pub initial_guard_count: u8,
    pub(crate) flag: Entity,
}

#[derive(Component)]
pub(crate) struct OutpostFlag;

#[derive(Component, Debug)]
pub struct EnemyGuard {
    pub outpost: Entity,
}

#[derive(Resource)]
pub struct EnemyKingdomAssets {
    pub(crate) outpost_mesh: Handle<Mesh>,
    pub(crate) enemy_material: Handle<StandardMaterial>,
    pub(crate) captured_material: Handle<StandardMaterial>,
    pub(crate) guard_mesh: Handle<Mesh>,
    pub(crate) guard_material: Handle<StandardMaterial>,
    pub(crate) chest_mesh: Handle<Mesh>,
    pub(crate) chest_material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(crate) struct RewardChest;

pub fn setup_enemy_outpost(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let assets = EnemyKingdomAssets {
        outpost_mesh: meshes.add(Cuboid::new(2.4, 2.2, 2.4)),
        enemy_material: materials.add(Color::srgb(0.62, 0.12, 0.16)),
        captured_material: materials.add(Color::srgb(0.2, 0.56, 0.32)),
        guard_mesh: meshes.add(Capsule3d::new(0.32, 0.9)),
        guard_material: materials.add(Color::srgb(0.55, 0.12, 0.18)),
        chest_mesh: meshes.add(Cuboid::new(0.8, 0.55, 0.55)),
        chest_material: materials.add(Color::srgb(0.86, 0.62, 0.12)),
    };
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.12, 1.7, 0.12))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.2, 0.15))),
        Transform::from_translation(OUTPOST_POSITION + Vec3::new(0.0, 0.85, -1.1)),
    ));
    let flag = commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(0.9, 0.55, 0.06))),
            MeshMaterial3d(assets.enemy_material.clone()),
            Transform::from_translation(OUTPOST_POSITION + Vec3::new(0.45, 1.45, -1.1)),
            OutpostFlag,
        ))
        .id();
    let outpost = commands
        .spawn((
            Mesh3d(assets.outpost_mesh.clone()),
            MeshMaterial3d(assets.enemy_material.clone()),
            Transform::from_translation(OUTPOST_POSITION + Vec3::Y * 1.1),
            EnemyOutpost {
                captured: false,
                initial_guard_count: 3,
                flag,
            },
        ))
        .id();

    for (index, offset) in [
        Vec3::new(-1.8, 0.75, 1.3),
        Vec3::new(1.8, 0.75, 1.3),
        Vec3::new(0.0, 0.75, -2.0),
    ]
    .into_iter()
    .enumerate()
    {
        let training_level = if index == 2 { 2 } else { 1 };
        commands.spawn((
            Mesh3d(assets.guard_mesh.clone()),
            MeshMaterial3d(assets.guard_material.clone()),
            Transform::from_translation(OUTPOST_POSITION + offset),
            CombatStats {
                hp: 80.0 + f32::from(training_level - 1) * 20.0,
                training_level,
                weapon_tier: WeaponTier::Basic,
                armor_tier: ArmorTier::Leather,
                ..default()
            },
            EnemyGuard { outpost },
        ));
    }

    commands.insert_resource(assets);
}

pub fn enemy_guard_ai(
    time: Res<Time>,
    mut commands: Commands,
    mut roster: ResMut<SquadRoster>,
    mut guards: Query<
        (&mut Transform, &mut CombatStats),
        (With<EnemyGuard>, Without<Villager>, Without<PlayerCombat>),
    >,
    mut players: Query<(Entity, &Transform, &mut PlayerCombat)>,
    mut soldiers: Query<
        (Entity, &Transform, &Villager, &mut CombatStats),
        (With<Villager>, Without<EnemyGuard>, Without<PlayerCombat>),
    >,
) {
    let delta = time.delta_secs();
    for (mut guard_transform, mut guard_stats) in &mut guards {
        guard_stats.attack_cooldown =
            (guard_stats.attack_cooldown - delta).max(0.0);

        let mut nearest: Option<(Entity, Vec3, f32, bool)> = None;
        if let Ok((player_entity, player_transform, _)) = players.single() {
            let distance = guard_transform
                .translation
                .distance(player_transform.translation);
            if distance <= GUARD_AGGRO_RANGE {
                nearest = Some((
                    player_entity,
                    player_transform.translation,
                    distance,
                    true,
                ));
            }
        }
        for (entity, transform, villager, _) in &soldiers {
            if villager.job != Job::Soldier {
                continue;
            }
            let distance = guard_transform.translation.distance(transform.translation);
            if distance <= GUARD_AGGRO_RANGE
                && nearest.is_none_or(|(_, _, closest, _)| distance < closest)
            {
                nearest = Some((entity, transform.translation, distance, false));
            }
        }

        let Some((target, target_position, distance, is_player)) = nearest else {
            continue;
        };
        if distance > GUARD_ATTACK_RANGE {
            move_guard_toward(&mut guard_transform, target_position, delta);
            continue;
        }
        if guard_stats.attack_cooldown > 0.0 {
            continue;
        }

        guard_stats.attack_cooldown = GUARD_ATTACK_INTERVAL;
        let damage = guard_stats.attack_damage();
        if is_player {
            if let Ok((_, _, mut player_combat)) = players.get_mut(target) {
                player_combat.hp = (player_combat.hp - damage).max(0.0);
            }
        } else if let Ok((_, _, _, mut soldier_stats)) = soldiers.get_mut(target) {
            if soldier_stats.take_damage(damage) {
                roster.dismiss(target);
                commands.entity(target).despawn();
            }
        }
    }
}

pub(crate) fn capture_cleared_outposts(
    mut commands: Commands,
    mut outposts: Query<(
        Entity,
        &Transform,
        &mut EnemyOutpost,
        &mut MeshMaterial3d<StandardMaterial>,
    ), Without<OutpostFlag>>,
    mut flags: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (With<OutpostFlag>, Without<EnemyOutpost>),
    >,
    guards: Query<&EnemyGuard>,
    assets: Res<EnemyKingdomAssets>,
    mut inventory: ResMut<Inventory>,
    mut notice: ResMut<ResearchNotice>,
) {
    for (entity, transform, mut outpost, mut material) in &mut outposts {
        if outpost.captured
            || outpost.initial_guard_count == 0
            || guards.iter().any(|guard| guard.outpost == entity)
        {
            continue;
        }

        let Ok(mut flag) = flags.get_mut(outpost.flag) else {
            bevy::log::error!("Flagge für Außenposten {entity:?} fehlt; Eroberung abgebrochen.");
            continue;
        };
        outpost.captured = true;
        material.0 = assets.captured_material.clone();
        flag.0 = assets.captured_material.clone();
        inventory.gold += 100;
        inventory.wood += 20;
        inventory.stone += 20;
        notice.show("Außenposten erobert! +100 Gold, +20 Holz, +20 Stein");
        commands.spawn((
            Mesh3d(assets.chest_mesh.clone()),
            MeshMaterial3d(assets.chest_material.clone()),
            Transform::from_translation(transform.translation + Vec3::new(1.8, -0.5, 0.0)),
            RewardChest,
        ));
    }
}

fn move_guard_toward(transform: &mut Transform, target: Vec3, delta: f32) {
    let mut offset = target - transform.translation;
    offset.y = 0.0;
    let distance = offset.length();
    if distance > GUARD_ATTACK_RANGE {
        let step = (2.1 * delta).min(distance - GUARD_ATTACK_RANGE);
        transform.translation += offset / distance * step;
    }
    transform.translation.y = 0.75;
}
