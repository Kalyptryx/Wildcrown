use bevy::{
    input::touch::{TouchInput, TouchPhase},
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Activate, Button},
    window::{CursorGrabMode, CursorOptions},
};

use crate::{
    economy::DayNightCycle,
    inventory::Inventory,
    military::{ArmorTier, CombatStats, SquadRoster, WeaponTier},
    player::{InteractionHint, InteractionPrompt},
    research::{BlueprintId, ResearchNotice, ResearchState},
    save_load::{MenuAction, MenuActionQueue, SaveStatus},
    slots::{BuildSlot, BuildSlotState, BuildingType},
    villagers::{Job, Villager, VillagerStatus},
    AppState,
};

#[derive(Resource, Default)]
pub struct BuildMenu {
    pub open: bool,
    pub just_opened: bool,
    pub target: Option<Entity>,
    pub message: String,
}

#[derive(Resource, Default)]
pub struct JobBoardMenu {
    pub open: bool,
    pub just_opened: bool,
    pub(crate) cursor_was_locked: bool,
}

#[derive(Resource, Default)]
pub struct ResearchMenu {
    pub open: bool,
    pub just_opened: bool,
    pub(crate) cursor_was_locked: bool,
}

#[derive(Resource, Default)]
pub struct BarracksMenu {
    pub open: bool,
    pub just_opened: bool,
    pub(crate) cursor_was_locked: bool,
    pub message: String,
}

#[derive(Resource, Default)]
pub(crate) struct PauseCursorState {
    was_locked: bool,
}

#[derive(Component)]
pub(crate) struct InventoryText;

#[derive(Component)]
pub(crate) struct InteractionText;

#[derive(Component)]
pub(crate) struct BuildMenuText;

#[derive(Component)]
pub(crate) struct BuildMenuPanel;

#[derive(Component)]
pub(crate) struct DayText;

#[derive(Component)]
pub(crate) struct JobBoardPanel;

#[derive(Component)]
pub(crate) struct VillagerRow(Entity);

#[derive(Component)]
pub(crate) struct VillagerRowLabel(Entity);

#[derive(Component)]
pub(crate) struct CycleJobButton(Entity);

#[derive(Component)]
pub(crate) struct ResearchPanel;

#[derive(Component)]
pub(crate) struct ResearchProgressText;

#[derive(Component)]
pub(crate) struct ResearchAssembleButton(BlueprintId);

#[derive(Component)]
pub(crate) struct BarracksPanel;

#[derive(Component)]
pub(crate) struct BarracksMenuMessage;

#[derive(Component)]
pub(crate) struct BarracksRow(Entity);

#[derive(Component)]
pub(crate) struct BarracksRowLabel(Entity);

#[derive(Clone, Copy)]
enum BarracksAction {
    Recruit,
    Train,
    Weapon,
    Armor,
    Squad,
}

#[derive(Component)]
pub(crate) struct BarracksActionButton(Entity, BarracksAction);

#[derive(Component)]
pub(crate) struct SquadStatusText;

#[derive(Component)]
pub(crate) struct MainMenuPanel;

#[derive(Component)]
pub(crate) struct PauseMenuPanel;

#[derive(Component)]
pub(crate) struct GameHud;

#[derive(Component)]
pub(crate) struct LoadGameButton;

#[derive(Component)]
pub(crate) struct SaveStatusText;

#[derive(Component, Clone, Copy)]
pub(crate) enum MenuButtonAction {
    NewGame,
    LoadGame,
    Quit,
    Pause,
    Resume,
    Save,
    MainMenu,
}

pub fn setup_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Holz: 0   Stein: 0   Nahrung: 20   Gold: 50   Waffen: 0   Rüstung: 0"),
        TextFont {
            font_size: FontSize::Px(22.0),
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.92, 0.82)),
        Node {
            position_type: PositionType::Absolute,
            left: px(18),
            top: px(16),
            ..default()
        },
        InventoryText,
        GameHud,
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(20.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: percent(35),
            bottom: px(35),
            ..default()
        },
        InteractionText,
        GameHud,
    ));
    commands.spawn((
        Text::new("Tag 1 – Tag"),
        TextFont {
            font_size: FontSize::Px(20.0),
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.88, 0.62)),
        Node {
            position_type: PositionType::Absolute,
            right: px(18),
            top: px(16),
            ..default()
        },
        DayText,
        GameHud,
    ));
    commands.spawn((
        Text::new("[1] Folgen  [2] Angriff  [3] Halten | Trupp: keiner"),
        TextFont {
            font_size: FontSize::Px(17.0),
            ..default()
        },
        TextColor(Color::srgb(0.9, 0.88, 0.72)),
        Node {
            position_type: PositionType::Absolute,
            left: percent(28),
            bottom: px(66),
            ..default()
        },
        SquadStatusText,
        GameHud,
    ));

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(20),
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.025, 0.02, 0.98)),
        Visibility::Hidden,
        MainMenuPanel,
        children![
            (
                Text::new("WILDCROWN"),
                TextFont {
                    font_size: FontSize::Px(58.0),
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.78, 0.43)),
            ),
            menu_button("Neues Spiel", MenuButtonAction::NewGame),
            (
                menu_button("Spiel laden", MenuButtonAction::LoadGame),
                LoadGameButton,
                Visibility::Visible,
            ),
            (
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::srgb(0.87, 0.78, 0.59)),
                SaveStatusText,
            ),
            quit_menu_button(),
        ],
    ));

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(16),
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.025, 0.02, 0.96)),
        Visibility::Hidden,
        PauseMenuPanel,
        children![
            (
                Text::new("PAUSIERT"),
                TextFont {
                    font_size: FontSize::Px(44.0),
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.78, 0.43)),
            ),
            menu_button("Weiterspielen", MenuButtonAction::Resume),
            menu_button("Spiel speichern", MenuButtonAction::Save),
            (
                menu_button("Spiel laden", MenuButtonAction::LoadGame),
                LoadGameButton,
                Visibility::Visible,
            ),
            menu_button("Zurück zum Hauptmenü", MenuButtonAction::MainMenu),
            (
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::srgb(0.87, 0.78, 0.59)),
                SaveStatusText,
            ),
        ],
    ));

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.025, 0.02, 0.86)),
        Visibility::Hidden,
        BuildMenuPanel,
        children![(
            Text::new("BAUEN\n1 - Hütte: 10 Holz\n2 - Bauernhof: 5 Holz, 5 Stein\n3 - Holzfällerlager: 8 Holz, 4 Stein\n4 - Lager: 8 Holz, 5 Stein\nEsc - Schließen"),
            TextFont {
                font_size: FontSize::Px(28.0),
                ..default()
            },
            TextColor(Color::srgb(0.92, 0.94, 0.86)),
            BuildMenuText,
        )],
    ));

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::top(px(55)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.025, 0.02, 0.95)),
        Visibility::Hidden,
        BarracksPanel,
        children![
            (
                Text::new("KASERNE - SOLDATENVERWALTUNG"),
                TextFont {
                    font_size: FontSize::Px(30.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.94, 0.86)),
            ),
            (
                Text::new("Soldaten anwerben, trainieren, ausrüsten und in den Trupp aufnehmen."),
                TextFont {
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::srgb(0.76, 0.8, 0.72)),
            ),
            (
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.72, 0.48)),
                BarracksMenuMessage,
            ),
            (
                Text::new("Esc - Schließen"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(0.72, 0.75, 0.7)),
            )
        ],
    ));

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::top(px(70)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.025, 0.02, 0.92)),
        Visibility::Hidden,
        JobBoardPanel,
        children![(
            Text::new(
                "DORF-ANSCHLAGTAFEL\nKlicke auf „Job wechseln“ oder drücke Esc zum Schließen."
            ),
            TextFont {
                font_size: FontSize::Px(30.0),
                ..default()
            },
            TextColor(Color::srgb(0.92, 0.94, 0.86)),
        )],
    ));

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(14),
            padding: UiRect::top(px(62)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.025, 0.02, 0.94)),
        Visibility::Hidden,
        ResearchPanel,
        children![
            (
                Text::new("FORSCHUNGSTISCH"),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.94, 0.86)),
            ),
            (
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
                TextColor(Color::srgb(0.86, 0.9, 0.78)),
                ResearchProgressText,
            ),
            (
                Button,
                Hovered::default(),
                Node {
                    width: px(540),
                    height: px(48),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.28, 0.2)),
                ResearchAssembleButton(BlueprintId::Blacksmith),
                children![(
                    Text::new("Schmiede erforschen (20 Gold)"),
                    TextFont {
                        font_size: FontSize::Px(18.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                )],
            ),
            (
                Button,
                Hovered::default(),
                Node {
                    width: px(540),
                    height: px(48),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.28, 0.2)),
                ResearchAssembleButton(BlueprintId::Barracks),
                children![(
                    Text::new("Kaserne erforschen (20 Gold)"),
                    TextFont {
                        font_size: FontSize::Px(18.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                )],
            ),
            (
                Button,
                Hovered::default(),
                Node {
                    width: px(540),
                    height: px(48),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.28, 0.2)),
                ResearchAssembleButton(BlueprintId::StoneMine),
                children![(
                    Text::new("Steinbruch erforschen (20 Gold)"),
                    TextFont {
                        font_size: FontSize::Px(18.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                )],
            ),
            (
                Text::new("Esc - Schließen"),
                TextFont {
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::srgb(0.72, 0.75, 0.7)),
            )
        ],
    ));

    #[cfg(target_os = "android")]
    commands.spawn((
        Text::new("Links: bewegen   Rechts: umsehen   Unten rechts: Aktion / Sprung"),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.7)),
        Node {
            position_type: PositionType::Absolute,
            left: px(20),
            bottom: px(12),
            ..default()
        },
    ));

    #[cfg(target_os = "android")]
    commands.spawn((
        Button,
        Hovered::default(),
        Node {
            width: px(76),
            height: px(54),
            position_type: PositionType::Absolute,
            right: px(20),
            top: px(20),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.2, 0.32, 0.24)),
        MenuButtonAction(MenuButtonAction::Pause),
        GameHud,
        children![(
            Text::new("Ⅱ"),
            TextFont {
                font_size: FontSize::Px(22.0),
                ..default()
            },
            TextColor(Color::WHITE),
        )],
    ));
}

fn menu_button(label: &'static str, action: MenuButtonAction) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        Node {
            width: px(290),
            height: px(52),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.2, 0.32, 0.24)),
        MenuButtonAction(action),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(22.0),
                ..default()
            },
            TextColor(Color::WHITE),
        )],
    )
}

#[cfg(not(target_os = "android"))]
fn quit_menu_button() -> impl Bundle {
    menu_button("Beenden", MenuButtonAction::Quit)
}

#[cfg(target_os = "android")]
fn quit_menu_button() -> impl Bundle {
    (menu_button("Beenden", MenuButtonAction::Quit), Visibility::Hidden)
}

pub(crate) fn menu_button_action(
    activate: On<Activate>,
    buttons: Query<&MenuButtonAction>,
    mut actions: ResMut<MenuActionQueue>,
    mut next_state: ResMut<NextState<AppState>>,
    save_status: Res<SaveStatus>,
    mut app_exit: MessageWriter<AppExit>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match button.0 {
        MenuButtonAction::NewGame => {
            actions.0 = Some(MenuAction::NewGame);
        }
        MenuButtonAction::LoadGame if save_status.has_save => {
            actions.0 = Some(MenuAction::LoadGame);
        }
        MenuButtonAction::LoadGame => {}
        MenuButtonAction::Quit => app_exit.write(AppExit::Success),
        MenuButtonAction::Pause => next_state.set(AppState::Paused),
        MenuButtonAction::Resume => next_state.set(AppState::InGame),
        MenuButtonAction::Save => actions.0 = Some(MenuAction::Save),
        MenuButtonAction::MainMenu => next_state.set(AppState::MainMenu),
    }
}

pub(crate) fn pause_shortcut(
    keyboard: Res<ButtonInput<KeyCode>>,
    build: Res<BuildMenu>,
    jobs: Res<JobBoardMenu>,
    research: Res<ResearchMenu>,
    barracks: Res<BarracksMenu>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape)
        && !build.open
        && !jobs.open
        && !research.open
        && !barracks.open
    {
        next_state.set(AppState::Paused);
    }
}

pub(crate) fn remember_and_release_cursor(
    mut cursor_query: Query<&mut CursorOptions, With<Window>>,
    mut pause_cursor: ResMut<PauseCursorState>,
) {
    if let Ok(mut cursor) = cursor_query.single_mut() {
        pause_cursor.was_locked = cursor.grab_mode == CursorGrabMode::Locked;
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

pub(crate) fn restore_game_cursor(
    mut cursor_query: Query<&mut CursorOptions, With<Window>>,
    pause_cursor: Res<PauseCursorState>,
) {
    if !pause_cursor.was_locked {
        return;
    }
    if let Ok(mut cursor) = cursor_query.single_mut() {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

pub(crate) fn release_cursor_for_menu(
    mut cursor_query: Query<&mut CursorOptions, With<Window>>,
) {
    if let Ok(mut cursor) = cursor_query.single_mut() {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

pub(crate) fn sync_state_panels(
    state: Res<State<AppState>>,
    save_status: Res<SaveStatus>,
    mut main: Query<
        &mut Visibility,
        (
            With<MainMenuPanel>,
            Without<PauseMenuPanel>,
            Without<GameHud>,
            Without<LoadGameButton>,
        ),
    >,
    mut pause: Query<
        &mut Visibility,
        (
            With<PauseMenuPanel>,
            Without<MainMenuPanel>,
            Without<GameHud>,
            Without<LoadGameButton>,
        ),
    >,
    mut hud: Query<
        &mut Visibility,
        (
            With<GameHud>,
            Without<MainMenuPanel>,
            Without<PauseMenuPanel>,
            Without<LoadGameButton>,
        ),
    >,
    mut load_buttons: Query<
        &mut Visibility,
        (
            With<LoadGameButton>,
            Without<MainMenuPanel>,
            Without<PauseMenuPanel>,
            Without<GameHud>,
        ),
    >,
    mut save_texts: Query<&mut Text, With<SaveStatusText>>,
) {
    if let Ok(mut visibility) = main.single_mut() {
        *visibility = if *state.get() == AppState::MainMenu {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut visibility) = pause.single_mut() {
        *visibility = if *state.get() == AppState::Paused {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut visibility in &mut hud {
        *visibility = if *state.get() == AppState::InGame {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut visibility in &mut load_buttons {
        *visibility = if save_status.has_save {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut text in &mut save_texts {
        **text = save_status.message.clone();
    }
}

pub fn handle_build_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut touches: MessageReader<TouchInput>,
    windows: Query<&Window>,
    research: Res<ResearchState>,
    mut menu: ResMut<BuildMenu>,
    mut inventory: ResMut<Inventory>,
    mut slots: Query<&mut BuildSlot>,
) {
    if menu.just_opened {
        menu.just_opened = false;
        let _ = touches.read().count();
        return;
    }

    if !menu.open {
        let _ = touches.read().count();
        return;
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        menu.open = false;
        menu.target = None;
        return;
    }

    let options = available_buildings(&research);
    let selected_index = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
    ]
        .into_iter()
        .position(|key| keyboard.just_pressed(key));
    let mut choice = selected_index.and_then(|index| options.get(index).copied());
    let mut touch_choice = None;
    for touch in touches.read() {
        if touch_choice.is_none() && touch.phase == TouchPhase::Started {
            if let Ok(window) = windows.single() {
                let option_width = window.width() / options.len() as f32;
                let index = (touch.position.x / option_width) as usize;
                touch_choice = options.get(index.min(options.len() - 1)).copied();
            }
        }
    }
    if choice.is_none() {
        choice = touch_choice;
    }

    let Some(building) = choice else {
        return;
    };
    let Some(target) = menu.target else {
        menu.open = false;
        return;
    };
    let Ok(mut slot) = slots.get_mut(target) else {
        menu.open = false;
        menu.target = None;
        return;
    };
    if !matches!(&slot.state, BuildSlotState::Empty) {
        menu.open = false;
        menu.target = None;
        return;
    }

    if building
        .blueprint()
        .is_some_and(|blueprint| !research.is_unlocked(blueprint))
    {
        menu.message = format!("{}: Bauplan noch nicht erforscht.", building.label());
        return;
    }

    let (wood_cost, stone_cost) = building.costs();
    if inventory.wood < wood_cost || inventory.stone < stone_cost {
        menu.message = format!(
            "Nicht genug Ressourcen. Verfügbar: {} Holz, {} Stein.",
            inventory.wood, inventory.stone
        );
        return;
    }

    inventory.wood -= wood_cost;
    inventory.stone -= stone_cost;
    slot.state = BuildSlotState::Built {
        building_type: building,
    };
    menu.open = false;
    menu.target = None;
    menu.message.clear();
}

pub fn handle_job_board(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<JobBoardMenu>,
    mut cursor_query: Query<&mut CursorOptions, With<Window>>,
) {
    if menu.just_opened {
        menu.just_opened = false;
        return;
    }

    if menu.open && keyboard.just_pressed(KeyCode::Escape) {
        menu.open = false;
        if let Ok(mut cursor) = cursor_query.single_mut() {
            cursor.grab_mode = if menu.cursor_was_locked {
                CursorGrabMode::Locked
            } else {
                CursorGrabMode::None
            };
            cursor.visible = !menu.cursor_was_locked;
        }
    }
}

pub fn handle_research_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<ResearchMenu>,
    mut cursor_query: Query<&mut CursorOptions, With<Window>>,
) {
    if menu.just_opened {
        menu.just_opened = false;
        return;
    }

    if menu.open && keyboard.just_pressed(KeyCode::Escape) {
        menu.open = false;
        if let Ok(mut cursor) = cursor_query.single_mut() {
            cursor.grab_mode = if menu.cursor_was_locked {
                CursorGrabMode::Locked
            } else {
                CursorGrabMode::None
            };
            cursor.visible = !menu.cursor_was_locked;
        }
    }
}

pub fn handle_barracks_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<BarracksMenu>,
    mut cursor_query: Query<&mut CursorOptions, With<Window>>,
) {
    if menu.just_opened {
        menu.just_opened = false;
        return;
    }

    if menu.open && keyboard.just_pressed(KeyCode::Escape) {
        menu.open = false;
        if let Ok(mut cursor) = cursor_query.single_mut() {
            cursor.grab_mode = if menu.cursor_was_locked {
                CursorGrabMode::Locked
            } else {
                CursorGrabMode::None
            };
            cursor.visible = !menu.cursor_was_locked;
        }
    }
}

pub(crate) fn sync_barracks_menu(
    mut commands: Commands,
    menu: Res<BarracksMenu>,
    villagers: Query<(Entity, &Villager)>,
    mut panels: Query<&mut Visibility, (With<BarracksPanel>, Without<BarracksRow>)>,
    mut rows: Query<(Entity, &BarracksRow, &mut Visibility), Without<BarracksPanel>>,
    mut message_text: Query<
        &mut Text,
        (
            With<BarracksMenuMessage>,
            Without<BarracksPanel>,
            Without<BarracksRow>,
        ),
    >,
) {
    if let Ok(mut visibility) = panels.single_mut() {
        *visibility = if menu.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut text) = message_text.single_mut() {
        **text = menu.message.clone();
    }

    let living: Vec<(Entity, String)> = villagers
        .iter()
        .map(|(entity, villager)| (entity, villager.name.clone()))
        .collect();
    let existing: Vec<(Entity, Entity)> = rows
        .iter_mut()
        .map(|(row_entity, row, _)| (row_entity, row.0))
        .collect();

    if existing.len() != living.len()
        || existing
            .iter()
            .any(|(_, villager)| !living.iter().any(|(entity, _)| entity == villager))
    {
        for (row, _) in existing {
            commands.entity(row).despawn();
        }
        for (index, (villager, _)) in living.iter().enumerate() {
            let top = 145.0 + index as f32 * 58.0;
            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(4),
                    top: px(top),
                    width: percent(92),
                    height: px(52),
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    padding: UiRect::horizontal(px(8)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.13, 0.18, 0.15, 0.92)),
                Visibility::Hidden,
                BarracksRow(*villager),
                children![
                    (
                        Text::new(""),
                        Node {
                            width: px(290),
                            ..default()
                        },
                        TextFont {
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.94, 0.86)),
                        BarracksRowLabel(*villager),
                    ),
                    barracks_action_button(*villager, BarracksAction::Recruit, "Rekrut/Entl."),
                    barracks_action_button(*villager, BarracksAction::Train, "Training"),
                    barracks_action_button(*villager, BarracksAction::Weapon, "Waffe"),
                    barracks_action_button(*villager, BarracksAction::Armor, "Rüstung"),
                    barracks_action_button(*villager, BarracksAction::Squad, "Trupp +/-"),
                ],
            ));
        }
    }

    for (_, _, mut visibility) in &mut rows {
        *visibility = if menu.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub(crate) fn update_barracks_rows(
    villagers: Query<(&Villager, &CombatStats)>,
    mut texts: Query<(&BarracksRowLabel, &mut Text)>,
) {
    for (row, mut text) in &mut texts {
        let Ok((villager, stats)) = villagers.get(row.0) else {
            continue;
        };
        **text = format!(
            "{} | {} | HP {:.0}/{:.0} | Stufe {} | {} | {} | Lohn {}",
            villager.name,
            villager.job.label(),
            stats.hp,
            stats.max_hp(),
            stats.training_level,
            stats.weapon_tier.label(),
            stats.armor_tier.label(),
            villager.daily_wage
        );
    }
}

pub(crate) fn barracks_action(
    activate: On<Activate>,
    buttons: Query<&BarracksActionButton>,
    mut villagers: Query<&mut Villager>,
    mut transforms: Query<
        &mut Transform,
        (With<Villager>, Without<BuildSlot>),
    >,
    barracks: Query<(&Transform, &BuildSlot), Without<Villager>>,
    mut combat_stats: Query<&mut CombatStats>,
    mut inventory: ResMut<Inventory>,
    mut roster: ResMut<SquadRoster>,
    mut menu: ResMut<BarracksMenu>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    let (entity, action) = (button.0, button.1);
    let Ok(mut villager) = villagers.get_mut(entity) else {
        return;
    };
    let barracks_position = barracks.iter().find_map(|(transform, slot)| {
        matches!(
            &slot.state,
            BuildSlotState::Built {
                building_type: BuildingType::Barracks
            }
        )
        .then_some(transform.translation)
    });

    match action {
        BarracksAction::Recruit => {
            if villager.job == Job::Unemployed {
                let Some(position) = barracks_position else {
                    menu.message = "Keine gebaute Kaserne gefunden.".to_owned();
                    return;
                };
                let Ok(mut transform) = transforms.get_mut(entity) else {
                    menu.message = "Soldat besitzt keine Transform-Komponente.".to_owned();
                    return;
                };
                let Ok(mut stats) = combat_stats.get_mut(entity) else {
                    menu.message = "Soldat besitzt keine Kampfwerte.".to_owned();
                    return;
                };
                villager.job = Job::Soldier;
                villager.daily_wage = stats.daily_wage();
                stats.squad_state = crate::military::SquadState::IdleAtBarracks;
                transform.translation =
                    position + Vec3::new(roster.members.len() as f32 * 0.45, 0.18, 1.0);
                menu.message = format!("{} wurde als Soldat angeworben.", villager.name);
            } else if villager.job == Job::Soldier {
                let Ok(mut transform) = transforms.get_mut(entity) else {
                    menu.message = "Soldat besitzt keine Transform-Komponente.".to_owned();
                    return;
                };
                transform.translation = villager.home_position + Vec3::Y * 0.18;
                villager.job = Job::Unemployed;
                villager.daily_wage = 5;
                roster.dismiss(entity);
                if let Ok(mut stats) = combat_stats.get_mut(entity) {
                    stats.squad_state = crate::military::SquadState::IdleAtBarracks;
                }
                menu.message = format!("{} ist kein Soldat mehr.", villager.name);
            } else {
                menu.message = "Nur arbeitslose Einwohner können angeworben werden.".to_owned();
            }
        }
        BarracksAction::Train => {
            if villager.job != Job::Soldier {
                menu.message = "Zuerst einen Einwohner als Soldat anwerben.".to_owned();
                return;
            }
            let Ok(mut stats) = combat_stats.get_mut(entity) else {
                return;
            };
            let (next_level, cost) = match stats.training_level {
                1 => (2, 30),
                2 => (3, 60),
                _ => {
                    menu.message = "Ausbildung ist bereits auf Stufe 3.".to_owned();
                    return;
                }
            };
            if inventory.gold < cost {
                menu.message = format!("Für Stufe {next_level} werden {cost} Gold benötigt.");
                return;
            }
            inventory.gold -= cost;
            stats.training_level = next_level;
            stats.hp = (stats.hp + 25.0).min(stats.max_hp());
            villager.daily_wage = stats.daily_wage();
            menu.message = format!("{} erreicht Ausbildungsstufe {next_level}.", villager.name);
        }
        BarracksAction::Weapon => {
            if villager.job != Job::Soldier {
                menu.message = "Nur Soldaten können Waffen ausrüsten.".to_owned();
                return;
            }
            let Ok(mut stats) = combat_stats.get_mut(entity) else {
                return;
            };
            let Some((tier, cost)) = stats.weapon_tier.next() else {
                menu.message = "Diese Waffe ist bereits auf der höchsten Stufe.".to_owned();
                return;
            };
            if inventory.weapons < cost {
                menu.message = format!("Benötigt werden {cost} Schmiedewaffen.");
                return;
            }
            inventory.weapons -= cost;
            stats.weapon_tier = tier;
            villager.daily_wage = stats.daily_wage();
            menu.message = format!("Waffe ausgerüstet: {}.", tier.label());
        }
        BarracksAction::Armor => {
            if villager.job != Job::Soldier {
                menu.message = "Nur Soldaten können Rüstung ausrüsten.".to_owned();
                return;
            }
            let Ok(mut stats) = combat_stats.get_mut(entity) else {
                return;
            };
            let Some((tier, cost)) = stats.armor_tier.next() else {
                menu.message = "Diese Rüstung ist bereits auf der höchsten Stufe.".to_owned();
                return;
            };
            if inventory.armor < cost {
                menu.message = format!("Benötigt werden {cost} Schmiederüstungen.");
                return;
            }
            inventory.armor -= cost;
            stats.armor_tier = tier;
            villager.daily_wage = stats.daily_wage();
            menu.message = format!("Rüstung ausgerüstet: {}.", tier.label());
        }
        BarracksAction::Squad => {
            if villager.job != Job::Soldier {
                menu.message = "Nur Soldaten können dem Trupp beitreten.".to_owned();
                return;
            }
            if roster.members.contains(&entity) {
                let Ok(mut transform) = transforms.get_mut(entity) else {
                    menu.message = "Soldat besitzt keine Transform-Komponente.".to_owned();
                    return;
                };
                let Some(position) = barracks_position else {
                    menu.message = "Keine gebaute Kaserne gefunden.".to_owned();
                    return;
                };
                roster.dismiss(entity);
                if let Ok(mut stats) = combat_stats.get_mut(entity) {
                    stats.squad_state = crate::military::SquadState::IdleAtBarracks;
                }
                transform.translation = position + Vec3::new(0.5, 0.18, 1.0);
                menu.message = format!("{} wurde aus dem Trupp entlassen.", villager.name);
            } else if roster.enlist(entity) {
                if let Ok(mut stats) = combat_stats.get_mut(entity) {
                    stats.squad_state = roster.command;
                }
                menu.message = format!("{} wurde in den Trupp aufgenommen.", villager.name);
            } else {
                menu.message = "Der Trupp ist bereits voll (maximal 5 Soldaten).".to_owned();
            }
        }
    }
}

fn barracks_action_button(
    villager: Entity,
    action: BarracksAction,
    label: &'static str,
) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        Node {
            width: px(112),
            height: px(42),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.24, 0.36, 0.25)),
        BarracksActionButton(villager, action),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(Color::WHITE),
        )],
    )
}

pub(crate) fn activate_research(
    activate: On<Activate>,
    buttons: Query<&ResearchAssembleButton>,
    mut research: ResMut<ResearchState>,
    mut inventory: ResMut<Inventory>,
    mut notice: ResMut<ResearchNotice>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    let Some(progress) = research.progress(button.0) else {
        return;
    };
    if progress.unlocked
        || progress.collected_shards < progress.required_shards
        || inventory.gold < 20
    {
        return;
    }
    if research.unlock(button.0) {
        inventory.gold -= 20;
        notice.show(format!("Bauplan erforscht: {}", button.0.label()));
    }
}

pub(crate) fn sync_research_panel(
    menu: Res<ResearchMenu>,
    research: Res<ResearchState>,
    inventory: Res<Inventory>,
    mut panels: Query<&mut Visibility, With<ResearchPanel>>,
    mut progress_text: Query<&mut Text, With<ResearchProgressText>>,
    mut buttons: Query<(&ResearchAssembleButton, &mut BackgroundColor)>,
) {
    if let Ok(mut visibility) = panels.single_mut() {
        *visibility = if menu.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if let Ok(mut text) = progress_text.single_mut() {
        let mut lines = Vec::new();
        for id in BlueprintId::ALL {
            if let Some(progress) = research.progress(id) {
                let state = if progress.unlocked {
                    " - erforscht"
                } else {
                    ""
                };
                lines.push(format!(
                    "{}: {} / {} Fragmente{}",
                    id.label(),
                    progress.collected_shards,
                    progress.required_shards,
                    state
                ));
            }
        }
        **text = lines.join("\n");
    }

    for (button, mut background) in &mut buttons {
        let enabled = research.progress(button.0).is_some_and(|progress| {
            !progress.unlocked
                && progress.collected_shards >= progress.required_shards
                && inventory.gold >= 20
        });
        *background = BackgroundColor(if enabled {
            Color::srgb(0.24, 0.48, 0.28)
        } else {
            Color::srgb(0.2, 0.22, 0.2)
        });
    }
}

pub(crate) fn sync_job_board(
    mut commands: Commands,
    menu: Res<JobBoardMenu>,
    villagers: Query<(Entity, &Villager)>,
    mut panels: Query<
        &mut Visibility,
        (With<JobBoardPanel>, Without<VillagerRow>),
    >,
    mut rows: Query<
        (Entity, &VillagerRow, &mut Visibility),
        Without<JobBoardPanel>,
    >,
) {
    if let Ok(mut visibility) = panels.single_mut() {
        *visibility = if menu.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    let living: Vec<(Entity, String)> = villagers
        .iter()
        .map(|(entity, villager)| (entity, villager.name.clone()))
        .collect();
    let existing: Vec<(Entity, Entity)> = rows
        .iter_mut()
        .map(|(row_entity, row, _)| (row_entity, row.0))
        .collect();

    if existing.len() != living.len()
        || existing
            .iter()
            .any(|(_, villager)| !living.iter().any(|(entity, _)| entity == villager))
    {
        for (row, _) in existing {
            commands.entity(row).despawn();
        }
        for (index, (villager, _)) in living.iter().enumerate() {
            let top = 150.0 + index as f32 * 58.0;
            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(24),
                    top: px(top),
                    width: percent(52),
                    height: px(46),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                Visibility::Hidden,
                VillagerRow(*villager),
                children![
                    (
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(19.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.94, 0.86)),
                        VillagerRowLabel(*villager),
                    ),
                    (
                        Button,
                        Hovered::default(),
                        Node {
                            width: px(150),
                            height: px(40),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.24, 0.36, 0.25)),
                        CycleJobButton(*villager),
                        children![(
                            Text::new("Job wechseln"),
                            TextFont {
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        )],
                    )
                ],
            ));
        }
    }

    for (_, _, mut visibility) in &mut rows {
        *visibility = if menu.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub(crate) fn update_villager_rows(
    villagers: Query<&Villager>,
    mut texts: Query<(&VillagerRowLabel, &mut Text)>,
) {
    for (row, mut text) in &mut texts {
        let Ok(villager) = villagers.get(row.0) else {
            continue;
        };
        **text = format!(
            "{}  |  {}  |  {}  |  Hunger {:.0}%",
            villager.name,
            villager.job.label(),
            villager.status.label(),
            villager.hunger
        );
    }
}

pub(crate) fn cycle_villager_job(
    activate: On<Activate>,
    buttons: Query<&CycleJobButton>,
    mut villagers: Query<&mut Villager>,
    research: Res<ResearchState>,
    slots: Query<&BuildSlot>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    if let Ok(mut villager) = villagers.get_mut(button.0) {
        if villager.job == Job::Soldier {
            return;
        }
        let next_job = villager.job.next();
        villager.job = if next_job == Job::Blacksmith
            && (!research.is_unlocked(BlueprintId::Blacksmith)
                || !slots.iter().any(|slot| {
                    matches!(
                        &slot.state,
                        BuildSlotState::Built {
                            building_type: BuildingType::Blacksmith
                        }
                    )
                }))
        {
            Job::Unemployed
        } else {
            next_job
        };
        if villager.status != VillagerStatus::Strike {
            villager.status = if villager.hunger > 0.0 {
                VillagerStatus::Hungry
            } else {
                VillagerStatus::Satisfied
            };
        }
    }
}

pub(crate) fn update_hud(
    inventory: Res<Inventory>,
    menu: Res<BuildMenu>,
    job_board: Res<JobBoardMenu>,
    research_menu: Res<ResearchMenu>,
    barracks_menu: Res<BarracksMenu>,
    roster: Res<SquadRoster>,
    research: Res<ResearchState>,
    notice: Res<ResearchNotice>,
    prompt: Res<InteractionPrompt>,
    players: Query<&crate::military::PlayerCombat, With<crate::player::Player>>,
    mut inventory_text: Query<&mut Text, (With<InventoryText>, Without<SquadStatusText>)>,
    mut interaction_text: Query<
        &mut Text,
        (
            With<InteractionText>,
            Without<InventoryText>,
            Without<SquadStatusText>,
        ),
    >,
    mut menu_panel: Query<&mut Visibility, With<BuildMenuPanel>>,
    mut menu_text: Query<
        &mut Text,
        (
            With<BuildMenuText>,
            Without<InventoryText>,
            Without<InteractionText>,
            Without<SquadStatusText>,
        ),
    >,
    mut squad_text: Query<
        &mut Text,
        (
            With<SquadStatusText>,
            Without<InventoryText>,
            Without<InteractionText>,
            Without<BuildMenuText>,
        ),
    >,
) {
    if let Ok(mut text) = inventory_text.single_mut() {
        **text = format!(
            "Holz: {}   Stein: {}   Nahrung: {}   Gold: {}   Waffen: {}   Rüstung: {}",
            inventory.wood,
            inventory.stone,
            inventory.food,
            inventory.gold,
            inventory.weapons,
            inventory.armor
        );
    }
    if let Ok(mut text) = interaction_text.single_mut() {
        **text = if menu.open || job_board.open || research_menu.open || barracks_menu.open {
            String::new()
        } else if notice.seconds_remaining > 0.0 {
            notice.message.clone()
        } else {
            interaction_hint_text(prompt.0)
        };
    }
    if let Ok(mut visibility) = menu_panel.single_mut() {
        *visibility = if menu.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut text) = menu_text.single_mut() {
        let mut content = String::from("BAUEN");
        for (index, building) in available_buildings(&research).into_iter().enumerate() {
            let (wood, stone) = building.costs();
            let cost = if stone == 0 {
                format!("{wood} Holz")
            } else {
                format!("{wood} Holz, {stone} Stein")
            };
            content.push_str(&format!(
                "\n{} - {}: {}",
                index + 1,
                building.label(),
                cost
            ));
        }
        content.push_str("\nEsc - Schließen");
        if !menu.message.is_empty() {
            content.push_str("\n\n");
            content.push_str(&menu.message);
        }
        **text = content;
    }
    if let Ok(mut text) = squad_text.single_mut() {
        let hp = players
            .single()
            .map_or_else(|_| "N/A".to_owned(), |combat| format!("{:.0}", combat.hp));
        let status = if roster.message_timer > 0.0 {
            roster.status_message.clone()
        } else if roster.members.is_empty() {
            "Kein Trupp".to_owned()
        } else {
            format!("{}: {}/5", roster.command.label(), roster.members.len())
        };
        **text = format!("[1] Folgen [2] Angriff [3] Halten | {status} | Spieler HP {hp}");
    }
}

pub(crate) fn update_day_hud(
    cycle: Res<DayNightCycle>,
    mut day_text: Query<&mut Text, With<DayText>>,
) {
    if let Ok(mut text) = day_text.single_mut() {
        let phase = if cycle.is_day { "Tag" } else { "Nacht" };
        **text = format!("Tag {} – {} ({:.0}s)", cycle.day, phase, cycle.elapsed_seconds);
    }
}

fn available_buildings(research: &ResearchState) -> Vec<BuildingType> {
    let mut buildings = vec![
        BuildingType::Hut,
        BuildingType::Farm,
        BuildingType::LumberMill,
        BuildingType::Storage,
    ];
    for building in [
        BuildingType::Blacksmith,
        BuildingType::Barracks,
        BuildingType::StoneMine,
    ] {
        if building
            .blueprint()
            .is_some_and(|blueprint| research.is_unlocked(blueprint))
        {
            buildings.push(building);
        }
    }
    buildings
}

fn interaction_hint_text(hint: InteractionHint) -> String {
    match hint {
        InteractionHint::None => String::new(),
        InteractionHint::JobBoard => {
            #[cfg(target_os = "android")]
            {
                "Tippen: Job-Tafel".to_owned()
            }
            #[cfg(not(target_os = "android"))]
            {
                "[E] Job-Tafel".to_owned()
            }
        }
        InteractionHint::Barracks => {
            #[cfg(target_os = "android")]
            {
                "Tippen: Kaserne".to_owned()
            }
            #[cfg(not(target_os = "android"))]
            {
                "[E] Kasernen-Menü".to_owned()
            }
        }
        InteractionHint::ResearchTable => {
            #[cfg(target_os = "android")]
            {
                "Tippen: Forschungstisch".to_owned()
            }
            #[cfg(not(target_os = "android"))]
            {
                "[E] Forschungstisch".to_owned()
            }
        }
        InteractionHint::Fragment => {
            #[cfg(target_os = "android")]
            {
                "Tippen: Fragment einsammeln".to_owned()
            }
            #[cfg(not(target_os = "android"))]
            {
                "[E] Fragment einsammeln".to_owned()
            }
        }
        InteractionHint::Generic => {
            #[cfg(target_os = "android")]
            {
                "Tippen: Interagieren".to_owned()
            }
            #[cfg(not(target_os = "android"))]
            {
                "[E] Interagieren".to_owned()
            }
        }
    }
}
