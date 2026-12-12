use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::inventory::ResourceType;
use crate::research::BlueprintId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildingType {
    Hut,
    Farm,
    LumberMill,
    Storage,
    Blacksmith,
    Barracks,
    StoneMine,
}

#[derive(Component)]
pub struct JobBoard;

#[derive(Component)]
pub struct ResearchTable;

#[derive(Component)]
pub struct Storage;

impl BuildingType {
    pub fn costs(self) -> (u32, u32) {
        match self {
            Self::Hut => (10, 0),
            Self::Farm => (5, 5),
            Self::LumberMill => (8, 4),
            Self::Storage => (8, 5),
            Self::Blacksmith => (12, 8),
            Self::Barracks => (10, 10),
            Self::StoneMine => (8, 12),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Hut => "Hütte",
            Self::Farm => "Bauernhof",
            Self::LumberMill => "Holzfällerlager",
            Self::Storage => "Proviant- & Schatzlager",
            Self::Blacksmith => "Schmiede",
            Self::Barracks => "Kaserne",
            Self::StoneMine => "Steinbruch",
        }
    }

    pub fn blueprint(self) -> Option<BlueprintId> {
        match self {
            Self::Blacksmith => Some(BlueprintId::Blacksmith),
            Self::Barracks => Some(BlueprintId::Barracks),
            Self::StoneMine => Some(BlueprintId::StoneMine),
            Self::Hut | Self::Farm | Self::LumberMill | Self::Storage => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildSlotState {
    Blocked {
        resource_type: ResourceType,
        hits_remaining: u8,
    },
    Empty,
    Built {
        building_type: BuildingType,
    },
}

#[derive(Component)]
pub struct BuildSlot {
    pub state: BuildSlotState,
}

#[derive(Component)]
pub(crate) struct SlotIndex(pub(crate) u32);

#[derive(Component)]
pub(crate) struct SlotVisuals {
    outline: [Entity; 4],
    hut: Entity,
    farm: Entity,
    lumbermill: Entity,
    storage: Entity,
    blacksmith: Entity,
    barracks: Entity,
    stone_mine: Entity,
}

pub fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(30.0, 30.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.18, 0.28, 0.18))),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            ..default()
        },
        Transform::from_xyz(-4.0, 8.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // The village starts with a central storehouse and an interactable job board.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.6, 1.5, 1.6))),
        MeshMaterial3d(materials.add(Color::srgb(0.48, 0.35, 0.20))),
        Transform::from_xyz(-2.2, 0.75, 0.2),
        Storage,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.2, 1.0, 0.16))),
        MeshMaterial3d(materials.add(Color::srgb(0.34, 0.22, 0.12))),
        Transform::from_xyz(0.0, 1.15, 2.4),
        JobBoard,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.12, 0.8, 0.12))),
        MeshMaterial3d(materials.add(Color::srgb(0.28, 0.19, 0.12))),
        Transform::from_xyz(0.0, 0.4, 2.4),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.2, 0.8, 0.8))),
        MeshMaterial3d(materials.add(Color::srgb(0.42, 0.29, 0.18))),
        Transform::from_xyz(2.2, 0.4, 0.2),
        ResearchTable,
    ));

    let wood_blocker = materials.add(Color::srgb(0.48, 0.25, 0.12));
    let stone_blocker = materials.add(Color::srgb(0.38, 0.42, 0.44));
    let outline_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.25, 0.9, 0.7, 0.45),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let hut_material = materials.add(Color::srgb(0.58, 0.32, 0.16));
    let farm_material = materials.add(Color::srgb(0.22, 0.56, 0.28));
    let lumbermill_material = materials.add(Color::srgb(0.52, 0.38, 0.23));
    let storage_material = materials.add(Color::srgb(0.48, 0.35, 0.20));
    let blacksmith_material = materials.add(Color::srgb(0.36, 0.38, 0.42));
    let barracks_material = materials.add(Color::srgb(0.46, 0.25, 0.20));
    let stone_mine_material = materials.add(Color::srgb(0.40, 0.48, 0.46));
    let blocker_mesh = meshes.add(Cuboid::new(1.25, 1.0, 1.25));
    let hut_mesh = meshes.add(Cuboid::new(1.25, 1.7, 1.25));
    let farm_mesh = meshes.add(Cuboid::new(1.35, 0.3, 1.35));
    let lumbermill_mesh = meshes.add(Cuboid::new(1.35, 1.0, 1.35));
    let storage_mesh = meshes.add(Cuboid::new(1.5, 1.4, 1.5));
    let blacksmith_mesh = meshes.add(Cuboid::new(1.4, 1.3, 1.4));
    let barracks_mesh = meshes.add(Cuboid::new(1.5, 1.6, 1.5));
    let stone_mine_mesh = meshes.add(Cuboid::new(1.4, 0.9, 1.4));

    // Each obstacle takes two hits; two plots of each kind yield enough for both recipes.
    let plots = [
        (-3.0, ResourceType::Wood),
        (-1.0, ResourceType::Wood),
        (1.0, ResourceType::Stone),
        (3.0, ResourceType::Stone),
        (5.0, ResourceType::Wood),
    ];

    for (index, (x, resource_type)) in plots.into_iter().enumerate() {
        let position = Vec3::new(x, 0.5, -3.0);
        let blocker_material = if resource_type == ResourceType::Wood {
            wood_blocker.clone()
        } else {
            stone_blocker.clone()
        };
        let blocker = commands
            .spawn((
                Mesh3d(blocker_mesh.clone()),
                MeshMaterial3d(blocker_material),
                Transform::from_translation(position),
                Visibility::Visible,
                BuildSlot {
                    state: BuildSlotState::Blocked {
                        resource_type,
                        hits_remaining: 2,
                    },
                },
                SlotIndex(index as u32),
            ))
            .id();

        let bar_dimensions = [
            (Vec3::new(1.6, 0.08, 0.08), Vec3::new(0.0, 0.08, -0.75)),
            (Vec3::new(1.6, 0.08, 0.08), Vec3::new(0.0, 0.08, 0.75)),
            (Vec3::new(0.08, 0.08, 1.4), Vec3::new(-0.75, 0.08, 0.0)),
            (Vec3::new(0.08, 0.08, 1.4), Vec3::new(0.75, 0.08, 0.0)),
        ];
        let outline = bar_dimensions.map(|(size, offset)| {
            commands
                .spawn((
                    Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
                    MeshMaterial3d(outline_material.clone()),
                    Transform::from_translation(position + offset),
                    Visibility::Hidden,
                ))
                .id()
        });
        let hut = commands
            .spawn((
                Mesh3d(hut_mesh.clone()),
                MeshMaterial3d(hut_material.clone()),
                Transform::from_translation(position + Vec3::Y * 0.35),
                Visibility::Hidden,
            ))
            .id();
        let farm = commands
            .spawn((
                Mesh3d(farm_mesh.clone()),
                MeshMaterial3d(farm_material.clone()),
                Transform::from_translation(position - Vec3::Y * 0.35),
                Visibility::Hidden,
            ))
            .id();
        let lumbermill = commands
            .spawn((
                Mesh3d(lumbermill_mesh.clone()),
                MeshMaterial3d(lumbermill_material.clone()),
                Transform::from_translation(position),
                Visibility::Hidden,
            ))
            .id();
        let storage = commands
            .spawn((
                Mesh3d(storage_mesh.clone()),
                MeshMaterial3d(storage_material.clone()),
                Transform::from_translation(position + Vec3::Y * 0.2),
                Visibility::Hidden,
            ))
            .id();
        let blacksmith = commands
            .spawn((
                Mesh3d(blacksmith_mesh.clone()),
                MeshMaterial3d(blacksmith_material.clone()),
                Transform::from_translation(position + Vec3::Y * 0.15),
                Visibility::Hidden,
            ))
            .id();
        let barracks = commands
            .spawn((
                Mesh3d(barracks_mesh.clone()),
                MeshMaterial3d(barracks_material.clone()),
                Transform::from_translation(position + Vec3::Y * 0.3),
                Visibility::Hidden,
            ))
            .id();
        let stone_mine = commands
            .spawn((
                Mesh3d(stone_mine_mesh.clone()),
                MeshMaterial3d(stone_mine_material.clone()),
                Transform::from_translation(position - Vec3::Y * 0.05),
                Visibility::Hidden,
            ))
            .id();

        commands.entity(blocker).insert(SlotVisuals {
            outline,
            hut,
            farm,
            lumbermill,
            storage,
            blacksmith,
            barracks,
            stone_mine,
        });

        // The last plot begins clear so the player can see the blueprint state immediately.
        if index == plots.len() - 1 {
            commands.entity(blocker).insert(BuildSlot {
                state: BuildSlotState::Empty,
            });
        }
    }
}

pub(crate) fn sync_slot_visuals(
    mut commands: Commands,
    slots: Query<(Entity, Ref<BuildSlot>, &SlotVisuals)>,
) {
    for (entity, slot, visuals) in &slots {
        if !slot.is_changed() {
            continue;
        }

        match &slot.state {
            BuildSlotState::Blocked { .. } => {
                commands.entity(entity).insert(Visibility::Visible);
                for outline in visuals.outline {
                    commands.entity(outline).insert(Visibility::Hidden);
                }
                commands.entity(visuals.hut).insert(Visibility::Hidden);
                commands.entity(visuals.farm).insert(Visibility::Hidden);
                commands.entity(visuals.lumbermill).insert(Visibility::Hidden);
                commands.entity(visuals.storage).insert(Visibility::Hidden);
                commands.entity(visuals.blacksmith).insert(Visibility::Hidden);
                commands.entity(visuals.barracks).insert(Visibility::Hidden);
                commands.entity(visuals.stone_mine).insert(Visibility::Hidden);
            }
            BuildSlotState::Empty => {
                commands
                    .entity(entity)
                    .remove::<Mesh3d>()
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    .remove::<Storage>()
                    .insert(Visibility::Hidden);
                for outline in visuals.outline {
                    commands.entity(outline).insert(Visibility::Visible);
                }
                commands.entity(visuals.hut).insert(Visibility::Hidden);
                commands.entity(visuals.farm).insert(Visibility::Hidden);
                commands.entity(visuals.lumbermill).insert(Visibility::Hidden);
                commands.entity(visuals.storage).insert(Visibility::Hidden);
                commands.entity(visuals.blacksmith).insert(Visibility::Hidden);
                commands.entity(visuals.barracks).insert(Visibility::Hidden);
                commands.entity(visuals.stone_mine).insert(Visibility::Hidden);
            }
            BuildSlotState::Built { building_type } => {
                commands
                    .entity(entity)
                    .remove::<Mesh3d>()
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    .insert(Visibility::Hidden);
                if *building_type == BuildingType::Storage {
                    commands.entity(entity).insert(Storage);
                } else {
                    commands.entity(entity).remove::<Storage>();
                }
                for outline in visuals.outline {
                    commands.entity(outline).insert(Visibility::Hidden);
                }
                commands
                    .entity(visuals.hut)
                    .insert(visibility_for(*building_type == BuildingType::Hut));
                commands
                    .entity(visuals.farm)
                    .insert(visibility_for(*building_type == BuildingType::Farm));
                commands
                    .entity(visuals.lumbermill)
                    .insert(visibility_for(*building_type == BuildingType::LumberMill));
                commands
                    .entity(visuals.storage)
                    .insert(visibility_for(*building_type == BuildingType::Storage));
                commands.entity(visuals.blacksmith).insert(visibility_for(
                    *building_type == BuildingType::Blacksmith,
                ));
                commands.entity(visuals.barracks).insert(visibility_for(
                    *building_type == BuildingType::Barracks,
                ));
                commands.entity(visuals.stone_mine).insert(visibility_for(
                    *building_type == BuildingType::StoneMine,
                ));
            }
        }
    }
}

fn visibility_for(visible: bool) -> Visibility {
    if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}
