//! The toolbar: a bar right across the bottom of the screen. Jump is on the
//! left for the left thumb, and Left and Right on the right for the right
//! thumb. Between them are the buttons for what you can do right now (Shape,
//! Split, Join, Sleep, Switch, Rays), the level's name, hint, block count and
//! goal, and the moving tip. A gamepad has no buttons for Shape, Split, Join
//! and Sleep, so when one was used last the bar shows the actions menu button
//! in their place.
//!
//! The X that closes the level and goes back to the menu is apart from the
//! bar, in the top-right corner, so it isn't pressed by accident.
//!
//! The buttons work from touch and the mouse, and light up when their key or
//! gamepad button is held. Touches are hit-tested by hand against the laid-out
//! buttons, not by Bevy UI, so several fingers can press different buttons at
//! once (run and jump together). Each button wears a picture, not a word,
//! since the players can't read yet; the pictures follow what the button does
//! right now. Unless the player is using touch, each button also wears a
//! little badge with its key or gamepad button.
//!
//! The camera keeps the level in the open area above the bar (see
//! `camera::follow_camera`), so the toolbar never covers the player.
//!
//! On a small screen (a phone) the bar would eat a third of the height, so
//! the same buttons are laid out compactly instead (see `ScreenLayout`): no
//! bar, the game fills the screen, and see-through buttons sit in the
//! corners: Jump bottom-left with the actions stacked up the left edge above
//! it, and Left and Right bottom-right. Shape, Split, Join and Sleep go
//! through the actions menu, as on a gamepad. The level's name, hint and goal
//! become a chip in the top-left corner, which shows the name and hint when
//! a level starts, then shrinks to the block count and goal.

use bevy::picking::Pickable;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::game::{Game, Phase};
use crate::input::{Action, Actions, Device, LastDevice, TouchUi};
use crate::level::LevelKind;
use crate::piece::actions::{JOIN_REACH, MenuItem, item_ready, menu_items};
use crate::piece::{Body, Leader, Piece, RAY_ENERGY};
use crate::render::darker;
use crate::rocket::Rocket;
use crate::ui::controls::{ControlIcons, TouchMode};
use crate::ui::hud::{GoalPanel, HudColumn, HudText};
use crate::ui::menu::{MenuOpen, raised};
use kit::paint::{Canvas, v};
use kit::theme::INK;

/// Height of the bar, in logical px; the camera leaves this much room at
/// the bottom.
pub const TOOLBAR_H: f32 = BIG + 2.0 * PAD;
/// Jump, Left and Right.
const BIG: f32 = 104.0;
/// The other action buttons.
const SMALL: f32 = 78.0;
const PAD: f32 = 14.0;
/// The X in the top-right corner.
const CLOSE: f32 = 56.0;
const PANEL: Color = Color::srgb(0.99, 0.97, 0.92);
/// The strip of turf along the top of the bar.
const TURF: Color = Color::srgb(0.365, 0.733, 0.298);
const TURF_H: f32 = 6.0;

/// The colour round a button, so they're easy to tell apart: green to jump,
/// blue to walk, and gold for everything else.
fn ring_color(a: Action) -> Color {
    match a {
        Action::Jump => TURF,
        Action::Left | Action::Right => Color::srgb(0.25, 0.66, 0.9),
        _ => Color::srgb(0.98, 0.75, 0.2),
    }
}
/// Badge keycaps.
const CAP: f32 = 26.0;

/// Gap between a compact button and the screen edge.
const GUTTER: f32 = 14.0;
/// Below this many logical px on the short side, the layout is compact.
const COMPACT_BELOW: f32 = 500.0;
/// Seconds the compact chip shows the level's name and hint for.
const INTRO_SECS: f32 = 6.0;

mod badges;
mod layout;
mod ring;

use badges::{gamepad_badge, keyboard_badge};
pub use layout::*;
use ring::{RING_STEPS, RayRing, paint_ring};

/// Something on screen that presses `0` when touched or clicked: every
/// toolbar button, and the big Next arrow when a level is done.
#[derive(Component)]
pub struct Tap(pub Action);

/// A button on the toolbar.
#[derive(Component)]
pub struct ToolButton {
    action: Action,
    icon: Entity,
    badge: Entity,
    /// What the badge shows now; it is rebuilt when this changes.
    badge_shown: Option<Badge>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Badge {
    Hidden,
    Of(Device),
}

/// The laid-out buttons, for hit-testing touches and clicks.
pub type ButtonLayout<'w, 's> = Query<
    'w,
    's,
    (
        &'static Tap,
        &'static Node,
        &'static ComputedNode,
        &'static UiGlobalTransform,
    ),
>;

/// Which button, if any, is at `p` (logical px from the top-left).
pub fn hit(buttons: &ButtonLayout, p: Vec2) -> Option<Action> {
    // A little slack around each button so near-misses still count.
    const SLACK: f32 = 8.0;
    buttons.iter().find_map(|(b, node, computed, tf)| {
        if node.display == Display::None || computed.size() == Vec2::ZERO {
            return None;
        }
        // Layout is in physical px.
        let scale = computed.inverse_scale_factor();
        let centre = tf.translation * scale;
        let half = computed.size() * scale / 2.0 + SLACK;
        let d = (p - centre).abs();
        (d.x <= half.x && d.y <= half.y).then_some(b.0)
    })
}

pub fn spawn_toolbar(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let ring_steps: Vec<_> = (0..=RING_STEPS)
        .map(|i| images.add(paint_ring(i as f32 / RING_STEPS as f32).into_image()))
        .collect();
    // Laid out for a big screen here; `apply_layout` redoes it for the real one.
    let l = ScreenLayout::default();
    let bar = commands
        .spawn((
            bar_node(&l),
            BackgroundColor(PANEL),
            BorderColor::all(TURF),
            GlobalZIndex(10),
            // When compact the bar covers the screen; let clicks through.
            Pickable::IGNORE,
        ))
        .id();

    let jump = spawn_button(&mut commands, Action::Jump, BIG);
    let actions = commands.spawn((actions_node(&l), Pickable::IGNORE)).id();
    for a in [
        Action::Reshape,
        Action::Split,
        Action::Merge,
        Action::Sleep,
        Action::Menu,
        Action::Switch,
        Action::Rays,
    ] {
        let b = spawn_button(&mut commands, a, SMALL);
        commands.entity(actions).add_child(b);
        if a == Action::Rays {
            // The ray power meter: a ring round the button, over its border.
            let ring = commands
                .spawn((
                    RayRing(ring_steps.clone()),
                    ImageNode::new(ring_steps[RING_STEPS].clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-4),
                        top: px(-4),
                        width: px(SMALL),
                        height: px(SMALL),
                        ..default()
                    },
                ))
                .id();
            // Under the badge.
            commands.entity(b).insert_children(1, &[ring]);
        }
    }

    // The middle: name, hint and block count, then the goal, then (added by
    // `spawn_tip`) the moving tip. It gives way when the bar runs out of room.
    let info = commands
        .spawn((
            HudColumn,
            info_node(&l),
            BackgroundColor(Color::NONE),
            Pickable::IGNORE,
        ))
        .id();
    let text = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                max_height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(4),
                overflow: Overflow::clip(),
                ..default()
            },
            children![
                // The name and hint are words, for grown-ups: small and
                // soft. The team underneath is pictures.
                (
                    HudText::Title,
                    Text::new(""),
                    TextFont::from_font_size(17.0),
                    TextColor(INK.with_alpha(0.85))
                ),
                (
                    HudText::Hint,
                    Text::new(""),
                    TextFont::from_font_size(14.0),
                    TextColor(INK.with_alpha(0.7))
                ),
                (
                    HudText::Pieces,
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::FlexEnd,
                        column_gap: px(10),
                        ..default()
                    },
                ),
            ],
        ))
        .id();
    let goal = commands
        .spawn((
            GoalPanel,
            Node {
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),
                padding: UiRect::all(px(6)),
                border: UiRect::all(px(4)),
                border_radius: BorderRadius::all(px(14)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::WHITE),
        ))
        .id();
    commands.entity(info).add_children(&[text, goal]);

    // A little house: close the level, back to the menu.
    let home =
        images.add(crate::ui::controls::paint_action(crate::ui::controls::Do::Home).into_image());
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                right: px(12),
                width: px(CLOSE),
                height: px(CLOSE),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(CLOSE / 2.0)),
                border: UiRect::all(px(3)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(ring_color(Action::Menu)),
            raised(darker(ring_color(Action::Menu), 0.72)),
            GlobalZIndex(10),
            children![(
                ImageNode::new(home),
                Node {
                    width: px(CLOSE * 0.66),
                    height: px(CLOSE * 0.66),
                    ..default()
                },
            )],
        ))
        .observe(|_: On<PointerClick>, mut menu: ResMut<MenuOpen>| menu.0 = true);

    let left = spawn_button(&mut commands, Action::Left, BIG);
    let right = spawn_button(&mut commands, Action::Right, BIG);
    commands
        .entity(bar)
        .add_children(&[jump, actions, info, left, right]);
    commands.insert_resource(ToolbarParts { bar, actions, info });
}

fn spawn_button(commands: &mut Commands, action: Action, size: f32) -> Entity {
    let icon = commands
        .spawn((
            ImageNode::default(),
            Node {
                width: px(size * 0.62),
                height: px(size * 0.62),
                ..default()
            },
        ))
        .id();
    let badge = commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: px(-6),
            bottom: px(-6),
            flex_direction: FlexDirection::Row,
            column_gap: px(2),
            ..default()
        })
        .id();
    commands
        .spawn((
            ToolButton {
                action,
                icon,
                badge,
                badge_shown: None,
            },
            Tap(action),
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(size / 2.0)),
                border: UiRect::all(px(4)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(ring_color(action)),
            raised(darker(ring_color(action), 0.72)),
        ))
        .add_children(&[icon, badge])
        .id()
}

pub fn update_toolbar(
    mut commands: Commands,
    device: Res<LastDevice>,
    touch: Res<TouchUi>,
    layout: Res<ScreenLayout>,
    actions: Res<Actions>,
    game: Res<Game>,
    icons: Option<Res<ControlIcons>>,
    pieces: Query<(Entity, &Piece, &Body, Has<Leader>, Has<Rocket>)>,
    mut buttons: Query<(&mut ToolButton, &mut Node, &mut BackgroundColor)>,
    mut pictures: Query<&mut ImageNode, Without<RayRing>>,
    ring: Single<(&RayRing, &mut ImageNode)>,
) {
    let Some(icons) = icons else { return };

    // Badges follow the device that was used last.
    let badge = if touch.enabled {
        Badge::Hidden
    } else {
        Badge::Of(device.0)
    };

    let leader = pieces.iter().find(|(_, _, _, l, _)| *l);
    let count = pieces.iter().count();
    let mode = if game.phase == Phase::Complete {
        TouchMode::Complete
    } else if game.choosing() {
        TouchMode::Choosing
    } else if leader.is_some_and(|(.., rocket)| rocket) {
        TouchMode::Rocket
    } else {
        TouchMode::Play
    };
    // A racer can only switch lanes, with Jump.
    let racing = game.level.kind == LevelKind::Race;
    let items = match leader {
        Some((_, p, ..)) if !racing => menu_items(p.value, count),
        _ => vec![],
    };
    // A gamepad reaches Shape, Split, Join and Sleep through the menu, and so
    // does a small screen, which has no room for them all.
    let use_menu = layout.compact || badge == Badge::Of(Device::Gamepad);
    // Whether each of those would work right now; the ones that won't are
    // faded, and pressing them says why.
    let riding = leader.is_some_and(|(_, p, ..)| p.riding.is_some());
    let touching = leader.is_some_and(|(me, _, body, ..)| {
        pieces
            .iter()
            .any(|(e, _, b, ..)| e != me && b.rect.near(&body.rect, JOIN_REACH))
    });
    let ready = |a: Action| {
        MenuItem::ALL
            .into_iter()
            .find(|m| m.action() == a)
            .is_none_or(|m| item_ready(m, riding, touching))
    };
    let offered = |a: Action| items.iter().any(|m: &MenuItem| m.action() == a);

    // How much ray power is left, as a ring that empties anticlockwise.
    let power = leader.map_or(1.0, |(_, p, ..)| {
        (p.ray_energy / RAY_ENERGY).clamp(0.0, 1.0)
    });
    let (steps, mut ring_img) = ring.into_inner();
    let step = &steps.0[(power * RING_STEPS as f32).round() as usize];
    if ring_img.image != *step {
        ring_img.image = step.clone();
    }

    for (mut b, mut node, mut bg) in &mut buttons {
        // Only the buttons that do something now are shown in the strip.
        let show = match (b.action, mode) {
            (Action::Jump, _) => true,
            (Action::Left | Action::Right, _) => !racing,
            (Action::Reshape | Action::Split | Action::Merge | Action::Sleep, TouchMode::Play) => {
                !use_menu && offered(b.action)
            }
            (Action::Menu, TouchMode::Play) => use_menu && !items.is_empty(),
            (Action::Menu, TouchMode::Rocket | TouchMode::Choosing) => true,
            (Action::Switch, TouchMode::Play) => count > 1,
            (Action::Rays, TouchMode::Play) => game.level.kind == LevelKind::Rays,
            _ => false,
        };
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let held = if actions.held(b.action) {
            layout.held_bg()
        } else {
            layout.button_bg()
        };
        if bg.0 != held {
            bg.0 = held;
        }
        if let Ok(mut img) = pictures.get_mut(b.icon) {
            let (handle, flip) = icons.for_touch(b.action, mode);
            if img.image != handle || img.flip_x != flip {
                img.image = handle;
                img.flip_x = flip;
            }
            let tint = Color::WHITE.with_alpha(if ready(b.action) { 1.0 } else { 0.35 });
            if img.color != tint {
                img.color = tint;
            }
        }
        if b.badge_shown != Some(badge) {
            b.badge_shown = Some(badge);
            commands.entity(b.badge).despawn_children();
            if let Badge::Of(d) = badge {
                let action = b.action;
                commands.entity(b.badge).with_children(|g| match d {
                    Device::Keyboard => keyboard_badge(g, &icons, action),
                    Device::Gamepad => gamepad_badge(g, &icons, action),
                });
            }
        }
    }
}
