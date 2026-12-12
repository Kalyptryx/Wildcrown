pub mod inventory;
pub mod economy;
pub mod player;
pub mod slots;
pub mod ui;
pub mod villagers;

use bevy::prelude::*;

/// Starts the same game app on desktop and Android.
pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Wildcrown - Prototyp 2".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<inventory::Inventory>()
        .init_resource::<player::TouchControls>()
        .init_resource::<player::InteractionPrompt>()
        .init_resource::<ui::BuildMenu>()
        .init_resource::<ui::JobBoardMenu>()
        .init_resource::<economy::DayNightCycle>()
        .add_systems(
            Startup,
            (
                slots::setup_world,
                player::setup_player,
                ui::setup_ui,
                villagers::setup_villager_assets,
            ),
        )
        .add_observer(ui::cycle_villager_job)
        .add_systems(
            Update,
            (
                player::collect_touch_input,
                player::control_player,
                villagers::spawn_villagers,
                villagers::move_villagers,
                villagers::update_villager_colors,
                player::interact_with_slot,
                slots::sync_slot_visuals,
                economy::advance_economy,
                economy::update_day_night_lighting,
                ui::handle_build_menu,
                ui::handle_job_board,
                ui::sync_job_board,
                ui::update_villager_rows,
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
