use bevy::{
    input::touch::{TouchInput, TouchPhase},
    prelude::*,
};

use crate::{
    inventory::Inventory,
    player::InteractionPrompt,
    slots::{BuildSlot, BuildSlotState, BuildingType},
};

#[derive(Resource, Default)]
pub struct BuildMenu {
    pub open: bool,
    pub just_opened: bool,
    pub target: Option<Entity>,
    pub message: String,
}

#[derive(Component)]
struct InventoryText;

#[derive(Component)]
struct InteractionText;

#[derive(Component)]
struct BuildMenuText;

#[derive(Component)]
struct BuildMenuPanel;

pub fn setup_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Holz: 0   Stein: 0"),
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
            Text::new(
                "BAUEN\n1 - Hütte: 10 Holz\n2 - Beet: 5 Holz, 5 Stein\nEsc - Schließen"
            ),
            TextFont {
                font_size: FontSize::Px(28.0),
                ..default()
            },
            TextColor(Color::srgb(0.92, 0.94, 0.86)),
            BuildMenuText,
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
        Some(BuildingType::Garden)
    } else {
        None
    };
    let mut touch_choice = None;
    for touch in touches.read() {
        if touch_choice.is_none() && touch.phase == TouchPhase::Started {
            if let Ok(window) = windows.single() {
                touch_choice = Some(if touch.position.x < window.width() * 0.5 {
                    BuildingType::Hut
                } else {
                    BuildingType::Garden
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

    let (wood_cost, stone_cost) = match building {
        BuildingType::Hut => (10, 0),
        BuildingType::Garden => (5, 5),
    };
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

pub fn update_hud(
    inventory: Res<Inventory>,
    menu: Res<BuildMenu>,
    prompt: Res<InteractionPrompt>,
    mut inventory_text: Query<&mut Text, With<InventoryText>>,
    mut interaction_text: Query<&mut Text, (With<InteractionText>, Without<InventoryText>)>,
    mut menu_panel: Query<&mut Visibility, With<BuildMenuPanel>>,
    mut menu_text: Query<&mut Text, With<BuildMenuText>>,
) {
    if let Ok(mut text) = inventory_text.single_mut() {
        **text = format!("Holz: {}   Stein: {}", inventory.wood, inventory.stone);
    }
    if let Ok(mut text) = interaction_text.single_mut() {
        **text = if menu.open {
            String::new()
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
        let mut content =
            "BAUEN\n1 - Hütte: 10 Holz\n2 - Beet: 5 Holz, 5 Stein\nEsc - Schließen".to_owned();
        if !menu.message.is_empty() {
            content.push_str("\n\n");
            content.push_str(&menu.message);
        }
        **text = content;
    }
}
