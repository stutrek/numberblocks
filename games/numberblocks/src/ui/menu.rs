//! The level picker: a tab for each world (a picture of its first level, and
//! a padlock while it's locked), and big buttons for the levels in the world
//! being shown, each with a picture of the level, framed in its kind's
//! colour and ticked once it's done. Open at the start, and again with
//! Escape or the house in the top-right corner.
//!
//! Children pick by the pictures; the names and the line under the tabs are
//! small, for grown-ups.
//!
//! Worlds after the first two open once the world before is finished (its
//! last level is done).

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::{Game, Levels, world_name};
use crate::input::{MenuAction, MenuInput};
use crate::level::{LevelKind, endless};
use crate::progress::Progress;
use crate::render::{darker, ink_on, number_color};
use crate::sound::{Sfx, Sound};
use crate::ui::controls::{Do, paint_action};
use crate::ui::preview;
use kit::scroll::{self, GridScroll, ScrollContent, Scroller};
use kit::theme::{GOLD, INK};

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
    /// The big green arrow on the Number Trail's button.
    play: Handle<Image>,
}

/// The size of the picture on a world's tab.
const TAB_PIC: Vec2 = Vec2::new(92.0, 40.0);
/// A world's tab along the top.
#[derive(Component)]
pub struct WorldTab(u32);
/// The line under the tabs: the world's name, or why it's locked.
#[derive(Component)]
pub struct PageTitle;
/// The padlock on a world's tab, shown while it's locked.
#[derive(Component)]
pub struct TabLock(u32);
/// The big padlock shown in place of a locked world's levels.
#[derive(Component)]
pub struct LockedPage;

/// Stands up off the page, like a toy: a solid edge underneath.
pub fn raised(color: Color) -> BoxShadow {
    BoxShadow::new(color, px(0), px(5), px(0), px(1))
}

const TAB: Color = Color::srgba(1.0, 1.0, 1.0, 0.6);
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
        play: images.add(paint_action(Do::Next).into_image()),
    });
    let lock = images.add(paint_action(Do::Lock).into_image());
    let leave = images.add(kit::site::button_picture());
    // Each world's tab shows a little picture of its first level.
    let tab_pictures: Vec<(u32, Option<Handle<Image>>)> = levels
        .worlds()
        .into_iter()
        .map(|w| {
            let first = levels.in_world(w).first().map(|&i| &levels.0[i]);
            (w, first.map(|l| images.add(preview::paint(l))))
        })
        .collect();
    let meadow = images.add(preview::paint_meadow());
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
            GlobalZIndex(20),
        ))
        .id();
    commands.entity(root).with_children(|c| {
        // The meadow, right to the edges of the screen.
        c.spawn((
            ImageNode::new(meadow).with_mode(NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ));
        // Back to the site's front page, in the other corner from the house
        // that opens this menu, so tapping that twice doesn't leave.
        if kit::site::has_front_page() {
            c.spawn((
                ImageNode::new(leave),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(12),
                    top: px(12),
                    width: px(72),
                    height: px(72),
                    ..default()
                },
            ))
            .observe(|_: On<PointerClick>| kit::site::leave());
        }
        // The title, with 1 to 5 standing in a row beside it, waiting to
        // play.
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::FlexEnd,
            column_gap: px(18),
            ..default()
        })
        .with_children(|row| {
            // Each letter in a number's colour, on a white plate.
            row.spawn((
                Node {
                    padding: UiRect::axes(px(22), px(2)),
                    border: UiRect::all(px(4)),
                    border_radius: BorderRadius::all(px(26)),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
                BorderColor::all(INK),
                raised(INK.with_alpha(0.25)),
            ))
            .with_children(|plate| {
                plate
                    .spawn((Text::new(""), TextFont::from_font_size(46.0)))
                    .with_children(|t| {
                        for (i, ch) in "Number Blocks".chars().enumerate() {
                            let n = [1, 2, 4, 5, 6, 8][i % 6];
                            t.spawn((
                                TextSpan::new(ch),
                                TextFont::from_font_size(46.0),
                                TextColor(darker(number_color(n), 0.94)),
                            ));
                        }
                    });
            });
            row.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                column_gap: px(6),
                ..default()
            })
            .with_children(|team| {
                for n in 1..=5 {
                    let s = crate::piece::shape::Shape::new(1, n);
                    crate::ui::chooser::mini_piece(team, n, s, 11.0, false);
                }
            });
        });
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
            for (world, picture) in tab_pictures {
                tabs.spawn((
                    WorldTab(world),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(3),
                        padding: UiRect::axes(px(8), px(6)),
                        border_radius: BorderRadius::all(px(14)),
                        border: UiRect::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(TAB),
                    BorderColor::all(Color::WHITE),
                    raised(INK.with_alpha(0.18)),
                ))
                .with_children(|tab| {
                    tab.spawn(Node {
                        width: px(TAB_PIC.x),
                        height: px(TAB_PIC.y),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(8)),
                        overflow: Overflow::clip(),
                        ..default()
                    })
                    .with_children(|pic| {
                        if let Some(p) = picture {
                            pic.spawn((
                                ImageNode::new(p),
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: px(TAB_PIC.x),
                                    height: px(TAB_PIC.y),
                                    ..default()
                                },
                            ));
                        }
                        pic.spawn((
                            TabLock(world),
                            ImageNode::new(lock.clone()),
                            Node {
                                width: px(TAB_PIC.y),
                                height: px(TAB_PIC.y),
                                display: Display::None,
                                ..default()
                            },
                        ));
                    });
                    tab.spawn((
                        Text::new(world_name(world)),
                        TextFont::from_font_size(13.0),
                        TextColor(INK.with_alpha(0.85)),
                    ));
                })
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
            TextFont::from_font_size(15.0),
            TextColor(INK.with_alpha(0.75)),
        ));
        c.spawn((
            LockedPage,
            ImageNode::new(lock.clone()),
            Node {
                width: px(160),
                height: px(160),
                margin: UiRect::top(px(40)),
                display: Display::None,
                ..default()
            },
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
    input: Res<MenuInput>,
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
        if input.pressed(MenuAction::Leave) && kit::site::has_front_page() {
            kit::site::leave();
        }
        if input.pressed(MenuAction::PrevWorld) && pos > 0 {
            go_to_world(&mut page, worlds[pos - 1], &mut sfx);
        }
        if input.pressed(MenuAction::NextWorld) && pos + 1 < worlds.len() {
            go_to_world(&mut page, worlds[pos + 1], &mut sfx);
        }
        // Up and down scroll the levels by about a row.
        if input.pressed(MenuAction::ScrollUp) {
            scroll.glide(-ROW_STEP);
        }
        if input.pressed(MenuAction::ScrollDown) {
            scroll.glide(ROW_STEP);
        }

        let here = levels.in_menu(page.0);
        let locked = world_locked(page.0, &levels, &progress);
        for (i, &level) in here.iter().enumerate() {
            if input.pressed(MenuAction::Pick(i)) && !locked {
                game.pending_load = Some(level);
                menu.0 = false;
            }
        }
        // Jump or Enter carries on with the current level, or on the
        // Number Trail's page, with the next Trail level.
        if input.pressed(MenuAction::Play) {
            if page.0 == endless::WORLD
                && let Some(next) = levels.trail_next()
                && game.pending_load.unwrap_or(game.index) != next
            {
                game.pending_load = Some(next);
            }
            menu.0 = false;
        }
    } else if input.pressed(MenuAction::Open)
        || (input.pressed(MenuAction::Back) && !game.choosing())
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
    mut locks: Query<(&TabLock, &mut Node), (Without<MenuTile>, Without<LockedPage>)>,
    mut locked_page: Single<&mut Node, (With<LockedPage>, Without<MenuTile>)>,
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
    let shown = |on: bool| if on { Display::Flex } else { Display::None };
    for (lock, mut node) in &mut locks {
        node.display = shown(world_locked(lock.0, &levels, &progress));
    }
    locked_page.display = shown(locked);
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
            // The name is for grown-ups; children go by the picture.
            let label = level.name.clone();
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
                raised(INK.with_alpha(0.22)),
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
                if trail {
                    // Off you go: the same green arrow as after a level.
                    t.spawn((
                        ImageNode::new(art.play.clone()),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(TILE_W / 2.0 - 48.0),
                            top: px(preview::H as f32 / 4.0 - 40.0),
                            width: px(84),
                            height: px(84),
                            ..default()
                        },
                    ));
                }
                t.spawn((
                    Text::new(label),
                    TextFont::from_font_size(16.0),
                    TextColor(ink_on(color)),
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
