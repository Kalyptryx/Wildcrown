use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use serde::{Deserialize, Serialize};

use crate::{
    enemy_kingdom::EnemyGuard,
    player::Player,
    ui::{BarracksMenu, BuildMenu, JobBoardMenu, ResearchMenu},
    villagers::{Job, Villager},
};

const FOLLOW_SPEED: f32 = 3.2;
const SOLDIER_ATTACK_RANGE: f32 = 1.7;
const SOLDIER_TARGET_RANGE: f32 = 18.0;
const PLAYER_ATTACK_RANGE: f32 = 3.0;
const PLAYER_BASE_DAMAGE: f32 = 30.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeaponTier {
    #[default]
    None,
    Basic,
    Steel,
}

impl WeaponTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Keine",
            Self::Basic => "Einfach",
            Self::Steel => "Stahl",
        }
    }

    pub fn next(self) -> Option<(Self, u32)> {
        match self {
            Self::None => Some((Self::Basic, 1)),
            Self::Basic => Some((Self::Steel, 2)),
            Self::Steel => None,
        }
    }

    fn attack_bonus(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Basic => 10.0,
            Self::Steel => 22.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmorTier {
    #[default]
    None,
    Leather,
    Plate,
}

impl ArmorTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Keine",
            Self::Leather => "Leder",
            Self::Plate => "Platte",
        }
    }

    pub fn next(self) -> Option<(Self, u32)> {
        match self {
            Self::None => Some((Self::Leather, 1)),
            Self::Leather => Some((Self::Plate, 2)),
            Self::Plate => None,
        }
    }

    fn damage_reduction(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Leather => 0.25,
            Self::Plate => 0.5,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SquadState {
    #[default]
    IdleAtBarracks,
    FollowPlayer,
    AttackTarget,
    HoldPosition,
}

impl SquadState {
    pub fn label(self) -> &'static str {
        match self {
            Self::IdleAtBarracks => "Kasernenwache",
            Self::FollowPlayer => "Folgt",
            Self::AttackTarget => "Greift an",
            Self::HoldPosition => "Hält Position",
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct CombatStats {
    pub hp: f32,
    pub training_level: u8,
    pub weapon_tier: WeaponTier,
    pub armor_tier: ArmorTier,
    pub squad_state: SquadState,
    pub attack_cooldown: f32,
}

impl Default for CombatStats {
    fn default() -> Self {
        Self {
            hp: 100.0,
            training_level: 1,
            weapon_tier: WeaponTier::None,
            armor_tier: ArmorTier::None,
            squad_state: SquadState::IdleAtBarracks,
            attack_cooldown: 0.0,
        }
    }
}

impl CombatStats {
    pub fn max_hp(self) -> f32 {
        100.0 + f32::from(self.training_level.saturating_sub(1)) * 25.0
    }

    pub fn attack_damage(self) -> f32 {
        10.0 + f32::from(self.training_level.saturating_sub(1)) * 7.0
            + self.weapon_tier.attack_bonus()
    }

    pub fn daily_wage(self) -> u32 {
        15 + u32::from(self.training_level.saturating_sub(1)) * 5
            + match self.weapon_tier {
                WeaponTier::None => 0,
                WeaponTier::Basic => 5,
                WeaponTier::Steel => 10,
            }
            + match self.armor_tier {
                ArmorTier::None => 0,
                ArmorTier::Leather => 5,
                ArmorTier::Plate => 10,
            }
    }

    pub fn take_damage(&mut self, damage: f32) -> bool {
        let reduced = damage * (1.0 - self.armor_tier.damage_reduction());
        self.hp = (self.hp - reduced.max(1.0)).max(0.0);
        self.hp == 0.0
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct PlayerCombat {
    pub hp: f32,
    pub(crate) attack_cooldown: f32,
}

impl Default for PlayerCombat {
    fn default() -> Self {
        Self {
            hp: 150.0,
            attack_cooldown: 0.0,
        }
    }
}

#[derive(Resource, Debug)]
pub struct SquadRoster {
    pub members: Vec<Entity>,
    pub command: SquadState,
    pub status_message: String,
    pub message_timer: f32,
}

impl Default for SquadRoster {
    fn default() -> Self {
        Self {
            members: Vec::new(),
            command: SquadState::FollowPlayer,
            status_message: String::from("Kein aktiver Trupp"),
            message_timer: 0.0,
        }
    }
}

impl SquadRoster {
    pub fn enlist(&mut self, entity: Entity) -> bool {
        if self.members.contains(&entity) || self.members.len() >= 5 {
            return false;
        }
        self.members.push(entity);
        true
    }

    pub fn dismiss(&mut self, entity: Entity) {
        self.members.retain(|member| *member != entity);
    }

    pub fn set_message(&mut self, message: impl Into<String>) {
        self.status_message = message.into();
        self.message_timer = 3.0;
    }
}

pub fn handle_squad_commands(
    keyboard: Res<ButtonInput<KeyCode>>,
    menu: Res<BuildMenu>,
    job_board: Res<JobBoardMenu>,
    research_menu: Res<ResearchMenu>,
    barracks_menu: Res<BarracksMenu>,
    mut roster: ResMut<SquadRoster>,
    mut soldiers: Query<&mut CombatStats, With<Villager>>,
) {
    if menu.open || job_board.open || research_menu.open || barracks_menu.open {
        return;
    }

    let command = if keyboard.just_pressed(KeyCode::Digit1) {
        Some((SquadState::FollowPlayer, "Trupp folgt dem Spieler"))
    } else if keyboard.just_pressed(KeyCode::Digit2) {
        Some((SquadState::AttackTarget, "Trupp greift Gegner an"))
    } else if keyboard.just_pressed(KeyCode::Digit3) {
        Some((SquadState::HoldPosition, "Trupp hält die Position"))
    } else {
        None
    };

    let Some((command, message)) = command else {
        return;
    };
    roster.command = command;
    roster.members.retain(|entity| {
        if let Ok(mut stats) = soldiers.get_mut(*entity) {
            stats.squad_state = command;
            true
        } else {
            false
        }
    });
    let squad_size = roster.members.len();
    roster.set_message(format!("{message} ({squad_size}/5)"));
}

pub fn update_squad(
    time: Res<Time>,
    mut commands: Commands,
    mut roster: ResMut<SquadRoster>,
    players: Query<&Transform, With<Player>>,
    mut soldiers: Query<
        (Entity, &mut Transform, &Villager, &mut CombatStats),
        (Without<Player>, Without<EnemyGuard>),
    >,
    mut enemies: Query<
        (Entity, &Transform, &mut CombatStats),
        (With<EnemyGuard>, Without<Villager>),
    >,
) {
    let Ok(player_transform) = players.single() else {
        return;
    };
    let delta = time.delta_secs();
    roster
        .members
        .retain(|entity| soldiers.get(*entity).is_ok());

    for (entity, mut transform, villager, mut stats) in &mut soldiers {
        if villager.job != Job::Soldier || !roster.members.contains(&entity) {
            continue;
        }
        stats.squad_state = roster.command;
        match roster.command {
            SquadState::FollowPlayer => {
                let Some(index) = roster
                    .members
                    .iter()
                    .position(|member| *member == entity)
                else {
                    continue;
                };
                let forward = player_transform.forward().as_vec3();
                let right = player_transform.right().as_vec3();
                let target = player_transform.translation
                    - forward * (2.0 + (index / 3) as f32 * 1.4)
                    + right * ((index % 3) as f32 - 1.0) * 1.3;
                move_toward(&mut transform, target, delta, FOLLOW_SPEED, 1.0);
            }
            SquadState::AttackTarget => {
                let nearest = enemies
                    .iter()
                    .filter_map(|(enemy, enemy_transform, _)| {
                        let distance = transform.translation.distance(enemy_transform.translation);
                        (distance <= SOLDIER_TARGET_RANGE).then_some((enemy, distance))
                    })
                    .min_by(|left, right| left.1.total_cmp(&right.1));

                if let Some((enemy, distance)) = nearest {
                    if let Ok((_, enemy_transform, _)) = enemies.get(enemy) {
                        if distance > SOLDIER_ATTACK_RANGE {
                            move_toward(
                                &mut transform,
                                enemy_transform.translation,
                                delta,
                                FOLLOW_SPEED,
                                SOLDIER_ATTACK_RANGE * 0.8,
                            );
                        } else {
                            stats.attack_cooldown =
                                (stats.attack_cooldown - delta).max(0.0);
                            if stats.attack_cooldown == 0.0 {
                                stats.attack_cooldown = 1.0;
                                if let Ok((enemy, _, mut enemy_stats)) = enemies.get_mut(enemy) {
                                    if enemy_stats.take_damage(stats.attack_damage()) {
                                        commands.entity(enemy).despawn();
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SquadState::IdleAtBarracks | SquadState::HoldPosition => {}
        }
    }
}

pub fn player_melee_attack(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu: Res<BuildMenu>,
    job_board: Res<JobBoardMenu>,
    research_menu: Res<ResearchMenu>,
    barracks_menu: Res<BarracksMenu>,
    cursor: Query<&CursorOptions, With<Window>>,
    mut players: Query<(&Transform, &mut PlayerCombat), With<Player>>,
    mut enemies: Query<(Entity, &Transform, &mut CombatStats), With<EnemyGuard>>,
    mut commands: Commands,
) {
    let Ok((player_transform, mut combat)) = players.single_mut() else {
        return;
    };
    combat.attack_cooldown = (combat.attack_cooldown - time.delta_secs()).max(0.0);
    if menu.open
        || job_board.open
        || research_menu.open
        || barracks_menu.open
        || !mouse.just_pressed(MouseButton::Left)
        || combat.attack_cooldown > 0.0
        || !cursor
            .single()
            .is_ok_and(|cursor| cursor.grab_mode == CursorGrabMode::Locked)
    {
        return;
    }

    let origin = player_transform.translation;
    let forward = player_transform.forward().as_vec3();
    let target = enemies
        .iter()
        .filter_map(|(entity, transform, _)| {
            let offset = transform.translation - origin;
            let distance = offset.length();
            let facing = offset.normalize_or_zero().dot(forward);
            (distance <= PLAYER_ATTACK_RANGE && facing > 0.25).then_some((entity, distance))
        })
        .min_by(|left, right| left.1.total_cmp(&right.1));

    if let Some((target, _)) = target {
        combat.attack_cooldown = 0.7;
        if let Ok((entity, _, mut stats)) = enemies.get_mut(target) {
            if stats.take_damage(PLAYER_BASE_DAMAGE) {
                commands.entity(entity).despawn();
            }
        }
    }
}

pub fn update_squad_message(time: Res<Time>, mut roster: ResMut<SquadRoster>) {
    if roster.message_timer > 0.0 {
        roster.message_timer = (roster.message_timer - time.delta_secs()).max(0.0);
        if roster.message_timer == 0.0 {
            roster.status_message.clear();
        }
    }
}

fn move_toward(
    transform: &mut Transform,
    target: Vec3,
    delta: f32,
    speed: f32,
    stopping_distance: f32,
) {
    let mut offset = target - transform.translation;
    offset.y = 0.0;
    let distance = offset.length();
    if distance <= stopping_distance || distance <= f32::EPSILON {
        return;
    }
    transform.translation += offset / distance * (speed * delta).min(distance - stopping_distance);
    transform.translation.y = 0.68;
}

pub fn release_menu_cursor(
    cursor_query: &mut Query<&mut CursorOptions, With<Window>>,
) -> bool {
    cursor_query.single_mut().is_ok_and(|mut cursor| {
        let was_locked = cursor.grab_mode == CursorGrabMode::Locked;
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
        was_locked
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn training_and_equipment_scale_combat_and_wages() {
        let mut stats = CombatStats::default();
        assert_eq!(stats.max_hp(), 100.0);
        assert_eq!(stats.daily_wage(), 15);

        stats.training_level = 3;
        stats.weapon_tier = WeaponTier::Steel;
        stats.armor_tier = ArmorTier::Plate;

        assert_eq!(stats.max_hp(), 150.0);
        assert_eq!(stats.daily_wage(), 45);
        assert_eq!(stats.attack_damage(), 46.0);
    }

    #[test]
    fn armor_reduces_damage_and_hp_never_goes_negative() {
        let mut stats = CombatStats {
            armor_tier: ArmorTier::Plate,
            ..default()
        };
        assert!(!stats.take_damage(40.0));
        assert_eq!(stats.hp, 80.0);
        assert!(stats.take_damage(200.0));
        assert_eq!(stats.hp, 0.0);
    }
}
