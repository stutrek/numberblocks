//! The level picker: big buttons for every level, coloured by its kind.
//! Open at the start, and again with Escape or the MENU button.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::{Game, Levels};
use crate::level::LevelKind;
use crate::progress::Progress;
use crate::sound::{Sfx, Sound};

#[derive(Resource)]
pub struct MenuOpen(pub bool);

impl Default for MenuOpen {
    fn default() -> Self {
        Self(true)
    }
}

#[derive(Component)]
pub struct MenuRoot;

/// A level's button, and the "done" badge inside it.
#[derive(Component)]
pub struct MenuTile(usize);
#[derive(Component)]
pub struct DoneBadge(usize);

const GOLD: Color = Color::srgb(1.0, 0.8, 0.1);

const INK: Color = Color::srgb(0.12, 0.12, 0.2);

fn kind_style(kind: LevelKind) -> (Color, &'static str) {
    match kind {
        LevelKind::Land => (Color::srgb(0.47, 0.74, 0.36), "Land"),
        LevelKind::Rays => (Color::srgb(0.97, 0.62, 0.3), "Rays"),
        LevelKind::Rocket => (Color::srgb(0.36, 0.42, 0.78), "Rocket"),
    }
}

pub fn spawn_menu(mut commands: Commands, levels: Res<Levels>) {
    let root = commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(18),
                ..default()
            },
            BackgroundColor(Color::srgba(0.62, 0.85, 0.96, 0.96)),
            GlobalZIndex(20),
        ))
        .id();
    commands.entity(root).with_children(|c| {
        c.spawn((
            Text::new("Number Blocks"),
            TextFont::from_font_size(54.0),
            TextColor(INK),
        ));
        c.spawn((
            Text::new("Pick a level! (or press 1-9)"),
            TextFont::from_font_size(22.0),
            TextColor(INK),
        ));
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(14),
            row_gap: px(14),
            max_width: px(900),
            ..default()
        })
        .with_children(|grid| {
            for (i, level) in levels.0.iter().enumerate() {
                let (color, label) = kind_style(level.kind);
                grid.spawn((
                    MenuTile(i),
                    Node {
                        width: px(150),
                        height: px(110),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(18)),
                        border: UiRect::all(px(4)),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(Color::WHITE),
                    children![
                        (
                            Text::new(format!("{}", i + 1)),
                            TextFont::from_font_size(40.0),
                            TextColor(INK)
                        ),
                        (
                            Text::new(level.name.clone()),
                            TextFont::from_font_size(15.0),
                            TextColor(INK)
                        ),
                        (
                            Text::new(label),
                            TextFont::from_font_size(13.0),
                            TextColor(Color::WHITE)
                        ),
                        (
                            DoneBadge(i),
                            Text::new(""),
                            TextFont::from_font_size(14.0),
                            TextColor(INK)
                        ),
                    ],
                ))
                .observe(
                    move |_: On<PointerClick>,
                          mut game: ResMut<Game>,
                          mut menu: ResMut<MenuOpen>| {
                        game.pending_load = Some(i);
                        menu.0 = false;
                    },
                );
            }
        });
    });

    // A small MENU button in the top-right corner, always available.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(10),
                right: px(10),
                padding: UiRect::axes(px(14), px(8)),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.6)),
            GlobalZIndex(15),
            children![(
                Text::new("MENU"),
                TextFont::from_font_size(18.0),
                TextColor(INK)
            )],
        ))
        .observe(|_: On<PointerClick>, mut menu: ResMut<MenuOpen>| menu.0 = true);
}

/// Keyboard and gamepad control of the menu, and showing or hiding it.
pub fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut menu: ResMut<MenuOpen>,
    mut game: ResMut<Game>,
    levels: Res<Levels>,
    mut sfx: ResMut<Sfx>,
    mut root: Single<&mut Node, With<MenuRoot>>,
) {
    let was_open = menu.0;
    if menu.0 {
        const DIGITS: [KeyCode; 9] = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
            KeyCode::Digit9,
        ];
        for (i, k) in DIGITS.iter().enumerate() {
            if keys.just_pressed(*k) && i < levels.0.len() {
                game.pending_load = Some(i);
                menu.0 = false;
            }
        }
        // Jump or Enter carries on with the current level.
        let pad_go = gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::South));
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) || pad_go {
            menu.0 = false;
        }
    } else if (keys.just_pressed(KeyCode::Escape)
        && game.split_select.is_none()
        && game.action_menu.is_none())
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::Start))
    {
        menu.0 = true;
    }
    if menu.0 != was_open && !menu.0 {
        sfx.play(Sound::Reshape);
    }
    let display = if menu.0 { Display::Flex } else { Display::None };
    if root.display != display {
        root.display = display;
    }
}

/// Finished levels get a gold border and a "Done!" badge.
pub fn show_progress(
    progress: Res<Progress>,
    levels: Res<Levels>,
    mut tiles: Query<(&MenuTile, &mut BorderColor)>,
    mut badges: Query<(&DoneBadge, &mut Text)>,
) {
    if !progress.is_changed() {
        return;
    }
    let done = |i: usize| progress.is_done(&levels.0[i].name);
    for (tile, mut border) in &mut tiles {
        *border = BorderColor::all(if done(tile.0) { GOLD } else { Color::WHITE });
    }
    for (badge, mut text) in &mut badges {
        let name = &levels.0[badge.0].name;
        text.0 = match (done(badge.0), progress.found_all(name)) {
            (true, true) => "Done! All blocks!".into(),
            (true, false) => "Done!".into(),
            _ => String::new(),
        };
    }
}
