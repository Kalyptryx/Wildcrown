use bevy::prelude::*;

use crate::inventory::ResourceType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingType {
    Hut,
    Garden,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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
struct SlotVisuals {
    outline: [Entity; 4],
    hut: Entity,
    garden: Entity,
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
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(-4.0, 8.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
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
    let garden_material = materials.add(Color::srgb(0.22, 0.56, 0.28));
    let blocker_mesh = meshes.add(Cuboid::new(1.25, 1.0, 1.25));
    let hut_mesh = meshes.add(Cuboid::new(1.25, 1.7, 1.25));
    let garden_mesh = meshes.add(Cuboid::new(1.35, 0.3, 1.35));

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
        let garden = commands
            .spawn((
                Mesh3d(garden_mesh.clone()),
                MeshMaterial3d(garden_material.clone()),
                Transform::from_translation(position - Vec3::Y * 0.35),
                Visibility::Hidden,
            ))
            .id();

        commands.entity(blocker).insert(SlotVisuals {
            outline,
            hut,
            garden,
        });

        // The last plot begins clear so the player can see the blueprint state immediately.
        if index == plots.len() - 1 {
            commands.entity(blocker).insert(BuildSlot {
                state: BuildSlotState::Empty,
            });
        }
    }
}

pub fn sync_slot_visuals(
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
                commands.entity(visuals.garden).insert(Visibility::Hidden);
            }
            BuildSlotState::Empty => {
                commands
                    .entity(entity)
                    .remove::<Mesh3d>()
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    .insert(Visibility::Hidden);
                for outline in visuals.outline {
                    commands.entity(outline).insert(Visibility::Visible);
                }
                commands.entity(visuals.hut).insert(Visibility::Hidden);
                commands.entity(visuals.garden).insert(Visibility::Hidden);
            }
            BuildSlotState::Built { building_type } => {
                commands
                    .entity(entity)
                    .remove::<Mesh3d>()
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    .insert(Visibility::Hidden);
                for outline in visuals.outline {
                    commands.entity(outline).insert(Visibility::Hidden);
                }
                commands
                    .entity(visuals.hut)
                    .insert(if *building_type == BuildingType::Hut {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    });
                commands
                    .entity(visuals.garden)
                    .insert(if *building_type == BuildingType::Garden {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    });
            }
        }
    }
}
