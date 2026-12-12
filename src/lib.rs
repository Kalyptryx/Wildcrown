pub mod inventory;
pub mod player;
pub mod slots;
pub mod ui;

use bevy::prelude::*;

/// Starts the same game app on desktop and Android.
pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Wildcrown - Prototyp 1".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<inventory::Inventory>()
        .init_resource::<player::TouchControls>()
        .init_resource::<player::InteractionPrompt>()
        .init_resource::<ui::BuildMenu>()
        .add_systems(
            Startup,
            (slots::setup_world, player::setup_player, ui::setup_ui),
        )
        .add_systems(
            Update,
            (
                player::collect_touch_input,
                player::control_player,
                player::interact_with_slot,
                slots::sync_slot_visuals,
                ui::handle_build_menu,
                ui::update_hud,
            )
                .chain(),
        )
        .run();
}

/// Android's NativeActivity entry point, used by `cargo-apk`.
#[cfg(target_os = "android")]
#[bevy_main]
pub fn main() {
    run();
}
