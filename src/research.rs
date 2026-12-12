use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BlueprintId {
    Blacksmith,
    Barracks,
    StoneMine,
}

impl BlueprintId {
    pub const ALL: [Self; 3] = [Self::Blacksmith, Self::Barracks, Self::StoneMine];

    pub fn label(self) -> &'static str {
        match self {
            Self::Blacksmith => "Schmiede",
            Self::Barracks => "Kaserne",
            Self::StoneMine => "Steinbruch",
        }
    }

    pub fn required_shards(self) -> u32 {
        3
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct BlueprintProgress {
    pub collected_shards: u32,
    pub required_shards: u32,
    pub unlocked: bool,
}

#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
pub struct ResearchState {
    pub blueprints: BTreeMap<BlueprintId, BlueprintProgress>,
}

impl Default for ResearchState {
    fn default() -> Self {
        let blueprints = BlueprintId::ALL
            .into_iter()
            .map(|id| {
                (
                    id,
                    BlueprintProgress {
                        collected_shards: 0,
                        required_shards: id.required_shards(),
                        unlocked: false,
                    },
                )
            })
            .collect();
        Self { blueprints }
    }
}

impl ResearchState {
    pub fn progress(&self, id: BlueprintId) -> Option<&BlueprintProgress> {
        self.blueprints.get(&id)
    }

    pub fn is_unlocked(&self, id: BlueprintId) -> bool {
        self.progress(id).is_some_and(|progress| progress.unlocked)
    }

    pub fn collect_shard(&mut self, id: BlueprintId) -> Option<(u32, u32)> {
        let progress = self.blueprints.get_mut(&id)?;
        progress.collected_shards = (progress.collected_shards + 1).min(progress.required_shards);
        Some((progress.collected_shards, progress.required_shards))
    }

    pub fn unlock(&mut self, id: BlueprintId) -> bool {
        let Some(progress) = self.blueprints.get_mut(&id) else {
            return false;
        };
        if progress.collected_shards < progress.required_shards || progress.unlocked {
            return false;
        }
        progress.unlocked = true;
        true
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct FragmentPickup {
    pub blueprint: BlueprintId,
}

#[derive(Resource, Clone)]
pub(crate) struct FragmentAssets {
    pub(crate) mesh: Handle<Mesh>,
    pub(crate) materials: BTreeMap<BlueprintId, Handle<StandardMaterial>>,
}

#[derive(Component)]
pub(crate) struct FragmentAnimation {
    base_height: f32,
    phase: f32,
}

#[derive(Resource, Debug, Default)]
pub struct ResearchNotice {
    pub message: String,
    pub seconds_remaining: f32,
}

impl ResearchNotice {
    pub fn show(&mut self, message: impl Into<String>) {
        self.message = message.into();
        self.seconds_remaining = 4.0;
    }
}

/// Spawns six collectible fragments around the outer edge of the test map.
pub fn setup_fragments(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::new(0.42, 0.42, 0.42));
    let colors = [
        (BlueprintId::Blacksmith, Color::srgb(1.0, 0.45, 0.12)),
        (BlueprintId::Barracks, Color::srgb(0.25, 0.7, 1.0)),
    ];
    let placements = [
        (BlueprintId::Blacksmith, Vec3::new(-7.0, 0.58, -6.0)),
        (BlueprintId::Blacksmith, Vec3::new(-7.0, 0.58, 0.0)),
        (BlueprintId::Blacksmith, Vec3::new(-7.0, 0.58, 6.0)),
        (BlueprintId::Barracks, Vec3::new(7.0, 0.58, -6.0)),
        (BlueprintId::Barracks, Vec3::new(7.0, 0.58, 0.0)),
        (BlueprintId::Barracks, Vec3::new(7.0, 0.58, 6.0)),
    ];
    let materials: BTreeMap<_, _> = colors
        .into_iter()
        .map(|(id, color)| {
            (
                id,
                materials.add(StandardMaterial {
                    base_color: color,
                    unlit: true,
                    ..default()
                }),
            )
        })
        .collect();

    let assets = FragmentAssets {
        mesh: mesh.clone(),
        materials: materials.clone(),
    };
    commands.insert_resource(assets.clone());

    for (index, (blueprint, position)) in placements.into_iter().enumerate() {
        spawn_fragment(
            &mut commands,
            &assets,
            blueprint,
            position,
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_4),
            index as f32 * 0.8,
        );
    }
}

pub(crate) fn spawn_fragment(
    commands: &mut Commands,
    assets: &FragmentAssets,
    blueprint: BlueprintId,
    position: Vec3,
    rotation: Quat,
    phase: f32,
) {
    let Some(material) = assets.materials.get(&blueprint) else {
        bevy::log::error!("Kein Fragment-Material für Bauplan {}.", blueprint.label());
        return;
    };
    commands.spawn((
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(position).with_rotation(rotation),
        FragmentPickup { blueprint },
        FragmentAnimation {
            base_height: position.y,
            phase,
        },
    ));
}

pub(crate) fn animate_fragments(
    time: Res<Time>,
    mut fragments: Query<(&mut Transform, &mut FragmentAnimation)>,
) {
    let delta = time.delta_secs();
    for (mut transform, mut animation) in &mut fragments {
        animation.phase += delta;
        transform.rotate_y(delta * 0.8);
        transform.translation.y = animation.base_height + animation.phase.sin() * 0.12;
    }
}

pub fn update_notice_timer(time: Res<Time>, mut notice: ResMut<ResearchNotice>) {
    notice.seconds_remaining = (notice.seconds_remaining - time.delta_secs()).max(0.0);
    if notice.seconds_remaining == 0.0 {
        notice.message.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blueprint_unlock_requires_all_shards_and_is_one_time() {
        let mut research = ResearchState::default();
        let blueprint = BlueprintId::Blacksmith;

        assert!(!research.unlock(blueprint));
        assert_eq!(research.collect_shard(blueprint), Some((1, 3)));
        assert_eq!(research.collect_shard(blueprint), Some((2, 3)));
        assert_eq!(research.collect_shard(blueprint), Some((3, 3)));
        assert!(research.unlock(blueprint));
        assert!(research.is_unlocked(blueprint));
        assert!(!research.unlock(blueprint));
        assert_eq!(research.collect_shard(blueprint), Some((3, 3)));
    }
}
