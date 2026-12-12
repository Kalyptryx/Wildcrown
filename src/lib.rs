pub mod inventory;
pub mod economy;
pub mod enemy_kingdom;
pub mod military;
pub mod player;
pub mod research;
pub mod save_load;
pub mod slots;
pub mod ui;
pub mod villagers;

use bevy::prelude::*;

#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    MainMenu,
    InGame,
    Paused,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum GameUpdateSet {
    Input,
    Combat,
    Simulation,
    MenuInput,
    Ui,
}

/// Starts the same game app on desktop and Android.
pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Wildcrown - Prototyp 5".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .init_state::<AppState>()
        .init_resource::<inventory::Inventory>()
        .init_resource::<player::TouchControls>()
        .init_resource::<player::InteractionPrompt>()
        .init_resource::<ui::BuildMenu>()
        .init_resource::<ui::JobBoardMenu>()
        .init_resource::<ui::ResearchMenu>()
        .init_resource::<ui::BarracksMenu>()
        .init_resource::<economy::DayNightCycle>()
        .init_resource::<research::ResearchState>()
        .init_resource::<research::ResearchNotice>()
        .init_resource::<military::SquadRoster>()
        .init_resource::<villagers::VillagerSpawnTimer>()
        .init_resource::<villagers::SpawnSequence>()
        .init_resource::<save_load::MenuActionQueue>()
        .init_resource::<save_load::SaveStatus>()
        .init_resource::<ui::PauseCursorState>()
        .add_systems(
            Startup,
            (
                slots::setup_world,
                research::setup_fragments,
                enemy_kingdom::setup_enemy_outpost,
                player::setup_player,
                ui::setup_ui,
                villagers::setup_villager_assets,
                save_load::refresh_save_status,
            ),
        )
        .add_observer(ui::cycle_villager_job)
        .add_observer(ui::activate_research)
        .add_observer(ui::barracks_action)
        .add_observer(ui::menu_button_action)
        .add_systems(
            OnEnter(AppState::Paused),
            ui::remember_and_release_cursor,
        )
        .add_systems(OnExit(AppState::Paused), ui::restore_game_cursor)
        .add_systems(
            OnEnter(AppState::MainMenu),
            ui::release_cursor_for_menu,
        )
        .configure_sets(
            Update,
            (
                GameUpdateSet::Input,
                GameUpdateSet::Combat,
                GameUpdateSet::Simulation,
                GameUpdateSet::MenuInput,
                GameUpdateSet::Ui,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        )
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
            )
                .chain()
                .in_set(GameUpdateSet::Input),
        )
        .add_systems(
            Update,
            (
                military::handle_squad_commands,
                military::update_squad,
                military::player_melee_attack,
                enemy_kingdom::enemy_guard_ai,
                enemy_kingdom::capture_cleared_outposts,
                economy::advance_economy,
            )
                .chain()
                .in_set(GameUpdateSet::Combat),
        )
        .add_systems(
            Update,
            (
                economy::update_day_night_lighting,
                military::update_squad_message,
                research::animate_fragments,
                research::update_notice_timer,
            )
                .chain()
                .in_set(GameUpdateSet::Simulation),
        )
        .add_systems(
            Update,
            (
                ui::handle_build_menu,
                ui::handle_job_board,
                ui::handle_research_menu,
                ui::handle_barracks_menu,
            )
                .chain()
                .in_set(GameUpdateSet::MenuInput),
        )
        .add_systems(
            Update,
            (
                ui::sync_job_board,
                ui::sync_research_panel,
                ui::sync_barracks_menu,
                ui::update_villager_rows,
                ui::update_barracks_rows,
                ui::update_hud,
                ui::update_day_hud,
            )
                .chain()
                .in_set(GameUpdateSet::Ui),
        )
        .add_systems(
            Update,
            ui::pause_shortcut
                .before(GameUpdateSet::MenuInput)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            (
                save_load::process_save_action,
                save_load::process_new_or_load_action,
            )
                .chain(),
        )
        .add_systems(Update, ui::sync_state_panels)
        .run();
}

/// Android's NativeActivity entry point, used by `cargo-apk`.
#[cfg(target_os = "android")]
#[bevy_main]
pub fn main() {
    run();
}
