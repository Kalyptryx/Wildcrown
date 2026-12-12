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
    player::InteractionPrompt,
    slots::{BuildSlot, BuildSlotState, BuildingType},
    villagers::{Job, Villager, VillagerStatus},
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

#[derive(Component)]
struct InventoryText;

#[derive(Component)]
struct InteractionText;

#[derive(Component)]
struct BuildMenuText;

#[derive(Component)]
struct BuildMenuPanel;

#[derive(Component)]
struct DayText;

#[derive(Component)]
struct JobBoardPanel;

#[derive(Component)]
struct VillagerRow(Entity);

#[derive(Component)]
struct VillagerRowLabel(Entity);

#[derive(Component)]
struct CycleJobButton(Entity);

pub fn setup_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Holz: 0   Stein: 0   Nahrung: 20   Gold: 50"),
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
}

pub fn handle_build_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut touches: MessageReader<TouchInput>,
    windows: Query<&Window, With<PrimaryWindow>>,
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

    let mut choice = if keyboard.just_pressed(KeyCode::Digit1) {
        Some(BuildingType::Hut)
    } else if keyboard.just_pressed(KeyCode::Digit2) {
        Some(BuildingType::Farm)
    } else if keyboard.just_pressed(KeyCode::Digit3) {
        Some(BuildingType::LumberMill)
    } else if keyboard.just_pressed(KeyCode::Digit4) {
        Some(BuildingType::Storage)
    } else {
        None
    };
    let mut touch_choice = None;
    for touch in touches.read() {
        if touch_choice.is_none() && touch.phase == TouchPhase::Started {
            if let Ok(window) = windows.single() {
                let quarter = window.width() / 4.0;
                touch_choice = Some(match (touch.position.x / quarter) as u32 {
                    0 => BuildingType::Hut,
                    1 => BuildingType::Farm,
                    2 => BuildingType::LumberMill,
                    _ => BuildingType::Storage,
                });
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
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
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

pub fn sync_job_board(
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

pub fn update_villager_rows(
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

pub fn cycle_villager_job(
    activate: On<Activate>,
    buttons: Query<&CycleJobButton>,
    mut villagers: Query<&mut Villager>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    if let Ok(mut villager) = villagers.get_mut(button.0) {
        villager.job = villager.job.next();
        if villager.status != VillagerStatus::Strike {
            villager.status = if villager.hunger > 0.0 {
                VillagerStatus::Hungry
            } else {
                VillagerStatus::Satisfied
            };
        }
    }
}

pub fn update_hud(
    inventory: Res<Inventory>,
    menu: Res<BuildMenu>,
    job_board: Res<JobBoardMenu>,
    cycle: Res<DayNightCycle>,
    prompt: Res<InteractionPrompt>,
    mut inventory_text: Query<&mut Text, With<InventoryText>>,
    mut interaction_text: Query<
        &mut Text,
        (With<InteractionText>, Without<InventoryText>),
    >,
    mut menu_panel: Query<&mut Visibility, With<BuildMenuPanel>>,
    mut menu_text: Query<
        &mut Text,
        (With<BuildMenuText>, Without<InventoryText>, Without<InteractionText>),
    >,
    mut day_text: Query<
        &mut Text,
        (
            With<DayText>,
            Without<InventoryText>,
            Without<InteractionText>,
            Without<BuildMenuText>,
        ),
    >,
) {
    if let Ok(mut text) = inventory_text.single_mut() {
        **text = format!(
            "Holz: {}   Stein: {}   Nahrung: {}   Gold: {}",
            inventory.wood, inventory.stone, inventory.food, inventory.gold
        );
    }
    if let Ok(mut text) = interaction_text.single_mut() {
        **text = if menu.open || job_board.open {
            String::new()
        } else if prompt.0 && prompt.1 {
            #[cfg(target_os = "android")]
            {
                "Tippen: Job-Tafel".to_owned()
            }
            #[cfg(not(target_os = "android"))]
            {
                "[E] Job-Tafel".to_owned()
            }
        } else if prompt.0 {
            #[cfg(target_os = "android")]
            {
                "Tippen: Interagieren".to_owned()
            }
            #[cfg(not(target_os = "android"))]
            {
                "[E] Interagieren".to_owned()
            }
        } else {
            String::new()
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
        let mut content = "BAUEN\n1 - Hütte: 10 Holz\n2 - Bauernhof: 5 Holz, 5 Stein\n3 - Holzfällerlager: 8 Holz, 4 Stein\n4 - Lager: 8 Holz, 5 Stein\nEsc - Schließen".to_owned();
        if !menu.message.is_empty() {
            content.push_str("\n\n");
            content.push_str(&menu.message);
        }
        **text = content;
    }
    if let Ok(mut text) = day_text.single_mut() {
        let phase = if cycle.is_day { "Tag" } else { "Nacht" };
        **text = format!("Tag {} – {} ({:.0}s)", cycle.day, phase, cycle.elapsed_seconds);
    }
}
