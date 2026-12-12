use std::collections::HashMap;

use bevy::{
    input::{
        mouse::AccumulatedMouseMotion,
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use crate::{
    inventory::{Inventory, ResourceType},
    slots::{BuildSlot, BuildSlotState, JobBoard},
    ui::{BuildMenu, JobBoardMenu},
};

const WALK_SPEED: f32 = 5.0;
const JUMP_SPEED: f32 = 5.5;
const GRAVITY: f32 = 15.0;
const EYE_HEIGHT: f32 = 1.65;
const INTERACTION_RANGE: f32 = 3.0;
const LOOK_SENSITIVITY: f32 = 0.0025;

#[derive(Component)]
struct Player;

#[derive(Component, Default)]
struct PlayerMotion {
    vertical_speed: f32,
}

#[derive(Component, Default)]
struct PlayerLook {
    yaw: f32,
    pitch: f32,
}

/// Input values collected from the Android touch zones.
#[derive(Resource, Default)]
pub struct TouchControls {
    move_axis: Vec2,
    look_delta: Vec2,
    jump: bool,
    interact: bool,
}

#[derive(Resource, Default)]
pub struct InteractionPrompt(pub bool, pub bool);

#[derive(Clone, Copy)]
struct ActiveTouch {
    origin: Vec2,
    position: Vec2,
}

pub fn setup_player(mut commands: Commands) {
    let camera = commands
        .spawn((
            Camera3d::default(),
            Transform::from_xyz(0.0, EYE_HEIGHT, 5.0),
            Player,
            PlayerMotion::default(),
            PlayerLook::default(),
        ))
        .id();

    // MSAA can cause device-specific rendering failures on some Android GPUs.
    #[cfg(target_os = "android")]
    commands.entity(camera).insert(Msaa::Off);
    #[cfg(not(target_os = "android"))]
    let _ = camera;
}

/// Builds a left-side virtual joystick, a right-side look pad, and two action zones.
pub fn collect_touch_input(
    mut events: MessageReader<TouchInput>,
    windows: Query<&Window, With<PrimaryWindow>>,
    menu: Res<BuildMenu>,
    job_board: Res<JobBoardMenu>,
    mut controls: ResMut<TouchControls>,
    mut active: Local<HashMap<u64, ActiveTouch>>,
) {
    controls.look_delta = Vec2::ZERO;
    controls.jump = false;
    controls.interact = false;

    if menu.open || job_board.open {
        active.clear();
        controls.move_axis = Vec2::ZERO;
        let _ = events.read().count();
        return;
    }

    let Ok(window) = windows.single() else {
        let _ = events.read().count();
        return;
    };
    let size = Vec2::new(window.width(), window.height());

    for event in events.read() {
        match event.phase {
            TouchPhase::Started => {
                active.insert(
                    event.id,
                    ActiveTouch {
                        origin: event.position,
                        position: event.position,
                    },
                );

                if event.position.x > size.x * 0.75 && event.position.y > size.y * 0.72 {
                    controls.interact = true;
                } else if event.position.x > size.x * 0.5
                    && event.position.y > size.y * 0.72
                {
                    controls.jump = true;
                }
            }
            TouchPhase::Moved => {
                if let Some(touch) = active.get_mut(&event.id) {
                    let delta = event.position - touch.position;
                    if touch.origin.x >= size.x * 0.5
                        && touch.origin.y < size.y * 0.72
                    {
                        controls.look_delta += delta;
                    }
                    touch.position = event.position;
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                active.remove(&event.id);
            }
        }
    }

    controls.move_axis = active
        .values()
        .filter(|touch| touch.origin.x < size.x * 0.5)
        .map(|touch| {
            let delta = (touch.position - touch.origin) / 90.0;
            Vec2::new(delta.x, -delta.y).clamp_length_max(1.0)
        })
        .next()
        .unwrap_or(Vec2::ZERO);
}

pub fn control_player(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    controls: Res<TouchControls>,
    build_menu: Res<BuildMenu>,
    job_board: Res<JobBoardMenu>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut players: Query<(&mut Transform, &mut PlayerMotion, &mut PlayerLook), With<Player>>,
    slots: Query<(&Transform, &BuildSlot), Without<Player>>,
) {
    if build_menu.open || job_board.open {
        return;
    }

    let cursor_locked = if let Ok(mut cursor) = cursor_query.single_mut() {
        if mouse_buttons.just_pressed(MouseButton::Left) {
            cursor.visible = false;
            cursor.grab_mode = CursorGrabMode::Locked;
        }
        if keyboard.just_pressed(KeyCode::Escape) {
            cursor.visible = true;
            cursor.grab_mode = CursorGrabMode::None;
        }
        cursor.grab_mode == CursorGrabMode::Locked
    } else {
        false
    };

    let delta_seconds = time.delta_secs();
    for (mut transform, mut motion, mut look) in &mut players {
        let mut look_delta = controls.look_delta;
        if cursor_locked {
            look_delta += mouse_motion.delta;
        }
        look.yaw -= look_delta.x * LOOK_SENSITIVITY;
        look.pitch = (look.pitch - look_delta.y * LOOK_SENSITIVITY)
            .clamp(-1.54, 1.54);
        transform.rotation = Quat::from_rotation_y(look.yaw)
            * Quat::from_rotation_x(look.pitch);

        let mut movement = controls.move_axis;
        movement.x += key_axis(
            keyboard.pressed(KeyCode::KeyD),
            keyboard.pressed(KeyCode::KeyA),
        );
        movement.y += key_axis(
            keyboard.pressed(KeyCode::KeyW),
            keyboard.pressed(KeyCode::KeyS),
        );
        if movement.length_squared() > 1.0 {
            movement = movement.normalize();
        }

        let forward = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
        let right = Vec3::new(look.yaw.cos(), 0.0, -look.yaw.sin());
        let displacement =
            (right * movement.x + forward * movement.y) * WALK_SPEED * delta_seconds;
        let mut next_position = transform.translation + displacement;

        // Blocked plots and completed buildings act as simple circular colliders.
        for (slot_transform, slot) in &slots {
            if matches!(
                &slot.state,
                BuildSlotState::Blocked { .. } | BuildSlotState::Built { .. }
            ) {
                let offset = next_position - slot_transform.translation;
                let planar_offset = Vec2::new(offset.x, offset.z);
                let minimum_distance = 1.0;
                if planar_offset.length_squared() < minimum_distance * minimum_distance {
                    let push = if planar_offset.length_squared() > f32::EPSILON {
                        planar_offset.normalize()
                    } else {
                        Vec2::X
                    };
                    next_position.x = slot_transform.translation.x + push.x * minimum_distance;
                    next_position.z = slot_transform.translation.z + push.y * minimum_distance;
                }
            }
        }
        next_position.x = next_position.x.clamp(-9.0, 9.0);
        next_position.z = next_position.z.clamp(-9.0, 8.0);

        let on_ground = transform.translation.y <= EYE_HEIGHT + 0.001;
        if on_ground {
            transform.translation.y = EYE_HEIGHT;
            motion.vertical_speed = 0.0;
            if keyboard.just_pressed(KeyCode::Space) || controls.jump {
                motion.vertical_speed = JUMP_SPEED;
            }
        } else {
            motion.vertical_speed -= GRAVITY * delta_seconds;
        }

        next_position.y =
            (transform.translation.y + motion.vertical_speed * delta_seconds).max(EYE_HEIGHT);
        transform.translation = next_position;
    }
}

fn key_axis(positive: bool, negative: bool) -> f32 {
    (if positive { 1.0 } else { 0.0 }) - (if negative { 1.0 } else { 0.0 })
}

pub fn interact_with_slot(
    keyboard: Res<ButtonInput<KeyCode>>,
    controls: Res<TouchControls>,
    players: Query<&Transform, With<Player>>,
    mut slots: Query<(Entity, &Transform, &mut BuildSlot)>,
    job_boards: Query<(Entity, &Transform), With<JobBoard>>,
    mut inventory: ResMut<Inventory>,
    mut menu: ResMut<BuildMenu>,
    mut job_board_menu: ResMut<JobBoardMenu>,
    mut prompt: ResMut<InteractionPrompt>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let Ok(player_transform) = players.single() else {
        return;
    };
    let origin = player_transform.translation;
    let direction = player_transform.forward().as_vec3();
    let mut target: Option<(Entity, f32)> = None;

    for (entity, transform, _) in &mut slots {
        let offset = transform.translation - origin;
        let along_ray = offset.dot(direction);
        if !(0.0..=INTERACTION_RANGE).contains(&along_ray) {
            continue;
        }
        let distance_from_ray = (offset - direction * along_ray).length_squared();
        if distance_from_ray <= 1.25 * 1.25
            && target.is_none_or(|(_, closest)| along_ray < closest)
        {
            target = Some((entity, along_ray));
        }
    }

    let mut board_target: Option<(Entity, f32)> = None;
    for (entity, transform) in &job_boards {
        let offset = transform.translation - origin;
        let along_ray = offset.dot(direction);
        if !(0.0..=INTERACTION_RANGE).contains(&along_ray) {
            continue;
        }
        let distance_from_ray = (offset - direction * along_ray).length_squared();
        if distance_from_ray <= 1.25 * 1.25
            && board_target.is_none_or(|(_, closest)| along_ray < closest)
        {
            board_target = Some((entity, along_ray));
        }
    }

    prompt.0 = target.is_some() || board_target.is_some();
    prompt.1 = board_target.is_some()
        && target.is_none_or(|(_, slot_distance)| {
            board_target.is_some_and(|(_, board_distance)| board_distance < slot_distance)
        });
    if menu.open
        || job_board_menu.open
        || !(keyboard.just_pressed(KeyCode::KeyE) || controls.interact)
    {
        return;
    }

    if let Some((_, board_distance)) = board_target
        && target.is_none_or(|(_, slot_distance)| board_distance < slot_distance)
    {
        job_board_menu.cursor_was_locked = cursor_query
            .single_mut()
            .is_ok_and(|mut cursor| {
                let was_locked = cursor.grab_mode == CursorGrabMode::Locked;
                cursor.grab_mode = CursorGrabMode::None;
                cursor.visible = true;
                was_locked
            });
        job_board_menu.open = true;
        job_board_menu.just_opened = true;
        return;
    }

    let Some((entity, _)) = target else {
        return;
    };
    let Ok((_, _, mut slot)) = slots.get_mut(entity) else {
        return;
    };

    match slot.state.clone() {
        BuildSlotState::Blocked {
            resource_type,
            hits_remaining,
        } => {
            if hits_remaining > 1 {
                slot.state = BuildSlotState::Blocked {
                    resource_type,
                    hits_remaining: hits_remaining - 1,
                };
            } else {
                inventory.add(resource_type, 5);
                slot.state = BuildSlotState::Empty;
            }
        }
        BuildSlotState::Empty => {
            menu.open = true;
            menu.just_opened = true;
            menu.target = Some(entity);
            menu.message.clear();
        }
        BuildSlotState::Built { .. } => {}
    }
}
