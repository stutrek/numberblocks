//! The level picker: a tab for each world, and big buttons for the levels in
//! the world being shown, each with a picture of the level, framed in its
//! kind's colour and ticked once it's done. Open at the start, and
//! again with Escape or the X in the top-right corner.
//!
//! Worlds after the first two open once the world before is finished (its
//! last level is done).

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::{Game, Levels, world_name};
use crate::level::{LevelKind, endless};
use crate::progress::Progress;
use crate::sound::{Sfx, Sound};
use crate::ui::preview;
use crate::ui::scroll::{self, GridScroll, ScrollContent, Scroller};

#[derive(Resource)]
pub struct MenuOpen(pub bool);

impl Default for MenuOpen {
    fn default() -> Self {
        Self(true)
    }
}

/// The world the menu is showing.
#[derive(Resource, Default)]
pub struct MenuPage(pub u32);

#[derive(Component)]
pub struct MenuRoot;

/// A level's button, and the badges on it: a tick once it's done, and a
/// star once every block in it has been found.
#[derive(Component)]
pub struct MenuTile(usize);
#[derive(Component)]
pub struct DoneBadge(usize);
#[derive(Component)]
pub struct StarBadge(usize);
/// Holds the level buttons, which are rebuilt when the levels change.
#[derive(Component)]
pub struct LevelGrid;

/// A level button's width, and the space between buttons.
const TILE_W: f32 = 296.0;
const GAP: f32 = 16.0;

#[derive(Resource)]
pub struct BadgeArt {
    tick: Handle<Image>,
    star: Handle<Image>,
}
/// A world's tab along the top.
#[derive(Component)]
pub struct WorldTab(u32);
/// The line under the tabs: the world's name, or why it's locked.
#[derive(Component)]
pub struct PageTitle;

const GOLD: Color = Color::srgb(1.0, 0.8, 0.1);
const INK: Color = Color::srgb(0.12, 0.12, 0.2);
const TAB: Color = Color::srgba(1.0, 1.0, 1.0, 0.55);
const TAB_ON: Color = Color::srgb(1.0, 1.0, 1.0);
const TAB_LOCKED: Color = Color::srgba(0.6, 0.6, 0.65, 0.5);

fn kind_color(kind: LevelKind) -> Color {
    match kind {
        LevelKind::Land => Color::srgb(0.47, 0.74, 0.36),
        LevelKind::Rays => Color::srgb(0.97, 0.62, 0.3),
        LevelKind::Rocket => Color::srgb(0.36, 0.42, 0.78),
        LevelKind::Race => Color::srgb(0.85, 0.3, 0.35),
    }
}

/// Training, the first world and the Number Trail are always open; other
/// worlds open when the last level of the world before them is done.
pub fn world_locked(world: u32, levels: &Levels, progress: &Progress) -> bool {
    if world == crate::level::endless::WORLD {
        return false;
    }
    let worlds = levels.worlds();
    let Some(pos) = worlds.iter().position(|&w| w == world) else {
        return true;
    };
    if pos < 2 {
        return false;
    }
    let before = levels.in_world(worlds[pos - 1]);
    before
        .last()
        .is_some_and(|&i| !progress.is_done(&levels.0[i].name))
}

fn go_to_world(page: &mut MenuPage, world: u32, sfx: &mut Sfx) {
    if page.0 != world {
        page.0 = world;
        sfx.play(Sound::Reshape);
    }
}

pub fn spawn_menu(mut commands: Commands, levels: Res<Levels>, mut images: ResMut<Assets<Image>>) {
    commands.init_resource::<GridScroll>();
    commands.insert_resource(BadgeArt {
        tick: images.add(preview::paint_tick()),
        star: images.add(preview::paint_star()),
    });
    let root = commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(12),
                padding: UiRect::top(px(16)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.62, 0.85, 0.96, 0.96)),
            GlobalZIndex(20),
        ))
        .id();
    commands.entity(root).with_children(|c| {
        c.spawn((
            Text::new("Number Blocks"),
            TextFont::from_font_size(46.0),
            TextColor(INK),
        ));
        // World tabs.
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(10),
            row_gap: px(10),
            max_width: px(900),
            ..default()
        })
        .with_children(|tabs| {
            for world in levels.worlds() {
                tabs.spawn((
                    WorldTab(world),
                    Node {
                        padding: UiRect::axes(px(18), px(10)),
                        border_radius: BorderRadius::all(px(14)),
                        border: UiRect::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(TAB),
                    BorderColor::all(Color::WHITE),
                    children![(
                        Text::new(world_name(world)),
                        TextFont::from_font_size(20.0),
                        TextColor(INK)
                    )],
                ))
                .observe(
                    move |_: On<PointerClick>, mut page: ResMut<MenuPage>, mut sfx: ResMut<Sfx>| {
                        go_to_world(&mut page, world, &mut sfx);
                    },
                );
            }
        });
        c.spawn((
            PageTitle,
            Text::new(""),
            TextFont::from_font_size(22.0),
            TextColor(INK),
        ));
        // The level buttons: three to a row, scrolling when there are
        // more than fit.
        c.spawn((
            Scroller,
            Node {
                width: px(3.0 * TILE_W + 2.0 * GAP + 24.0),
                max_width: percent(100),
                flex_grow: 1.0,
                min_height: px(0),
                // A column, so the content keeps its full height.
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                ..default()
            },
            // Catches wheel and drags in the gaps between buttons too.
            Pickable::default(),
            children![(
                LevelGrid,
                ScrollContent,
                Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    align_content: AlignContent::FlexStart,
                    column_gap: px(GAP),
                    row_gap: px(GAP),
                    width: percent(100),
                    flex_shrink: 0.0,
                    // Room for the badges that poke out of the buttons.
                    padding: UiRect::new(px(12), px(12), px(14), px(24)),
                    ..default()
                },
            )],
        ))
        .observe(scroll::on_scroll)
        .observe(scroll::on_press)
        .observe(scroll::on_drag_start)
        .observe(scroll::on_drag)
        .observe(scroll::on_drag_end);
    });
}

/// How far Up and Down scroll the level grid.
const ROW_STEP: f32 = 180.0;

/// Keyboard and gamepad control of the menu, and showing or hiding it.
/// Left and right change world, up and down scroll; 1-9 pick a level.
pub fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut menu: ResMut<MenuOpen>,
    mut page: ResMut<MenuPage>,
    mut game: ResMut<Game>,
    levels: Res<Levels>,
    progress: Res<Progress>,
    mut sfx: ResMut<Sfx>,
    mut root: Single<&mut Node, With<MenuRoot>>,
    mut scroll: ResMut<GridScroll>,
    mut was_shown: Local<bool>,
) {
    let was_open = menu.0;
    // Opening the menu shows the world you're playing in.
    if menu.0 && !*was_shown {
        let index = game.pending_load.unwrap_or(game.index);
        page.0 = levels.0[index.min(levels.0.len() - 1)].world;
    }
    if menu.0 {
        let worlds = levels.worlds();
        let pos = worlds.iter().position(|&w| w == page.0).unwrap_or(0);
        let pad = |b: GamepadButton| gamepads.iter().any(|g| g.just_pressed(b));
        let left = keys.just_pressed(KeyCode::ArrowLeft) || pad(GamepadButton::DPadLeft);
        let right = keys.just_pressed(KeyCode::ArrowRight) || pad(GamepadButton::DPadRight);
        if left && pos > 0 {
            go_to_world(&mut page, worlds[pos - 1], &mut sfx);
        }
        if right && pos + 1 < worlds.len() {
            go_to_world(&mut page, worlds[pos + 1], &mut sfx);
        }
        // Up and down scroll the levels by about a row.
        let up = keys.just_pressed(KeyCode::ArrowUp) || pad(GamepadButton::DPadUp);
        let down = keys.just_pressed(KeyCode::ArrowDown) || pad(GamepadButton::DPadDown);
        if up {
            scroll.glide(-ROW_STEP);
        }
        if down {
            scroll.glide(ROW_STEP);
        }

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
        let here = levels.in_menu(page.0);
        let locked = world_locked(page.0, &levels, &progress);
        for (i, k) in DIGITS.iter().enumerate() {
            if keys.just_pressed(*k) && i < here.len() && !locked {
                game.pending_load = Some(here[i]);
                menu.0 = false;
            }
        }
        // Jump or Enter carries on with the current level, or on the
        // Number Trail's page, with the next Trail level.
        if keys.just_pressed(KeyCode::Enter)
            || keys.just_pressed(KeyCode::Space)
            || pad(GamepadButton::South)
        {
            if page.0 == endless::WORLD
                && let Some(next) = levels.trail_next()
                && game.pending_load.unwrap_or(game.index) != next
            {
                game.pending_load = Some(next);
            }
            menu.0 = false;
        }
    } else if (keys.just_pressed(KeyCode::Escape) && !game.choosing())
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::Start))
    {
        menu.0 = true;
    }
    *was_shown = menu.0;
    if menu.0 != was_open && !menu.0 {
        sfx.play(Sound::Reshape);
    }
    let display = if menu.0 { Display::Flex } else { Display::None };
    if root.display != display {
        root.display = display;
    }
}

/// Show the chosen world's levels, and its tab as picked.
pub fn show_menu_page(
    page: Res<MenuPage>,
    levels: Res<Levels>,
    progress: Res<Progress>,
    mut tiles: Query<(&MenuTile, &mut Node), Without<WorldTab>>,
    mut tabs: Query<(&WorldTab, &mut BackgroundColor, &mut BorderColor)>,
    mut title: Single<&mut Text, With<PageTitle>>,
    mut scroll: ResMut<GridScroll>,
) {
    if !page.is_changed() && !progress.is_changed() && !levels.is_changed() {
        return;
    }
    if page.is_changed() {
        scroll.reset();
    }
    let locked = world_locked(page.0, &levels, &progress);
    for (tile, mut node) in &mut tiles {
        let show = levels.0[tile.0].world == page.0 && !locked;
        node.display = if show { Display::Flex } else { Display::None };
    }
    for (tab, mut bg, mut border) in &mut tabs {
        let tab_locked = world_locked(tab.0, &levels, &progress);
        bg.0 = match (tab.0 == page.0, tab_locked) {
            (true, _) => TAB_ON,
            (false, true) => TAB_LOCKED,
            (false, false) => TAB,
        };
        let done = levels
            .in_world(tab.0)
            .iter()
            .all(|&i| progress.is_done(&levels.0[i].name));
        *border = BorderColor::all(if done { GOLD } else { Color::WHITE });
    }
    let worlds = levels.worlds();
    let pos = worlds.iter().position(|&w| w == page.0).unwrap_or(0);
    title.0 = if page.0 == endless::WORLD {
        "Number Trail: it goes on for ever! Press JUMP to play.".to_string()
    } else if locked && pos > 0 {
        format!(
            "Finish {} to open {}!",
            world_name(worlds[pos - 1]),
            world_name(page.0)
        )
    } else {
        format!(
            "{}: pick a level! (1-9, < > for worlds, ^ v to scroll)",
            world_name(page.0)
        )
    };
}

/// Finished levels get a gold border and a tick; a star too if every
/// block was found.
pub fn show_progress(
    progress: Res<Progress>,
    levels: Res<Levels>,
    mut tiles: Query<(&MenuTile, &mut BorderColor)>,
    mut ticks: Query<(&DoneBadge, &mut Node), Without<StarBadge>>,
    mut stars: Query<(&StarBadge, &mut Node), Without<DoneBadge>>,
) {
    if !progress.is_changed() && !levels.is_changed() {
        return;
    }
    let done = |i: usize| progress.is_done(&levels.0[i].name);
    let shown = |on: bool| if on { Display::Flex } else { Display::None };
    for (tile, mut border) in &mut tiles {
        *border = BorderColor::all(if done(tile.0) { GOLD } else { Color::WHITE });
    }
    for (badge, mut node) in &mut ticks {
        node.display = shown(done(badge.0));
    }
    for (badge, mut node) in &mut stars {
        node.display = shown(progress.found_all(&levels.0[badge.0].name));
    }
}

/// (Re)build a button for every level, each with a picture of the level.
/// Runs at the start and again when F5 reloads the levels.
pub fn build_level_tiles(
    mut commands: Commands,
    levels: Res<Levels>,
    art: Res<BadgeArt>,
    mut images: ResMut<Assets<Image>>,
    grid: Single<Entity, With<LevelGrid>>,
) {
    if !levels.is_changed() {
        return;
    }
    commands.entity(*grid).despawn_children();
    let shown: Vec<usize> = levels
        .worlds()
        .into_iter()
        .flat_map(|w| levels.in_menu(w))
        .collect();
    commands.entity(*grid).with_children(|grid| {
        for i in shown {
            let level = &levels.0[i];
            // The Number Trail has one big button: carry on along it.
            let trail = level.world == endless::WORLD;
            let label = match (trail, level.name.strip_prefix("Trail ")) {
                (true, Some("1")) => format!("Start the Trail!\n{}", level.name),
                (true, _) => format!("Continue!\n{}", level.name),
                _ => level.name.clone(),
            };
            let color = kind_color(level.kind);
            let picture = images.add(preview::paint(level));
            grid.spawn((
                MenuTile(i),
                Node {
                    width: px(TILE_W),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(px(5)),
                    row_gap: px(4),
                    border_radius: BorderRadius::all(px(16)),
                    border: UiRect::all(px(4)),
                    ..default()
                },
                BackgroundColor(color),
                BorderColor::all(Color::WHITE),
            ))
            .with_children(|t| {
                t.spawn((
                    ImageNode::new(picture),
                    Node {
                        width: px(preview::W as f32 / 2.0),
                        height: px(preview::H as f32 / 2.0),
                        border_radius: BorderRadius::all(px(10)),
                        ..default()
                    },
                ));
                t.spawn((
                    Text::new(label),
                    TextFont::from_font_size(if trail { 30.0 } else { 19.0 }),
                    TextColor(INK),
                    TextLayout::justify(Justify::Center),
                ));
                // The level's number, on the picture's top-left corner.
                t.spawn((
                    Node {
                        // The Trail's name has its number in already.
                        display: if trail { Display::None } else { Display::Flex },
                        position_type: PositionType::Absolute,
                        left: px(-8),
                        top: px(-8),
                        width: px(30),
                        height: px(30),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(15)),
                        border: UiRect::all(px(2)),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                    BorderColor::all(color),
                    children![(
                        Text::new(levels.place(i).to_string()),
                        TextFont::from_font_size(17.0),
                        TextColor(INK)
                    )],
                ));
                t.spawn((
                    DoneBadge(i),
                    ImageNode::new(art.tick.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(-14),
                        top: px(-14),
                        width: px(52),
                        height: px(52),
                        display: Display::None,
                        ..default()
                    },
                ));
                t.spawn((
                    StarBadge(i),
                    ImageNode::new(art.star.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(-12),
                        top: px(40),
                        width: px(40),
                        height: px(40),
                        display: Display::None,
                        ..default()
                    },
                ));
            })
            .observe(
                move |_: On<PointerClick>,
                      scroll: Res<GridScroll>,
                      mut game: ResMut<Game>,
                      mut menu: ResMut<MenuOpen>| {
                    if scroll.dragged {
                        return;
                    }
                    game.pending_load = Some(i);
                    menu.0 = false;
                },
            );
        }
    });
}
