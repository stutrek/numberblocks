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

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::{Game, Phase};
use crate::input::{Action, Actions};
use crate::level::LevelKind;
use crate::piece::actions::{MenuItem, menu_items};
use crate::piece::{Body, Leader, Piece, RAY_ENERGY};
use crate::rocket::Rocket;
use crate::ui::controls::{Canvas, ControlIcons, INK, TouchMode, v};
use crate::ui::hud::{GoalPanel, HudColumn, HudText};
use crate::ui::menu::MenuOpen;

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
/// Badge keycaps.
const CAP: f32 = 26.0;

/// Whether the player is using touch: badges are hidden then. The first
/// touch turns it on, F1 toggles it, and `NB_TOUCH` starts with it on.
#[derive(Resource, Default)]
pub struct TouchUi {
    pub enabled: bool,
}

/// A button on the toolbar.
#[derive(Component)]
pub struct ToolButton {
    action: Action,
    icon: Entity,
    badge: Entity,
    /// What the badge shows now; it is rebuilt when this changes.
    badge_shown: Option<Badge>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Device {
    #[default]
    Keyboard,
    Gamepad,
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
        &'static ToolButton,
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
        (d.x <= half.x && d.y <= half.y).then_some(b.action)
    })
}

pub fn spawn_toolbar(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let ring_steps: Vec<_> = (0..=RING_STEPS)
        .map(|i| images.add(paint_ring(i as f32 / RING_STEPS as f32).into_image()))
        .collect();
    let bar = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(0),
                height: px(TOOLBAR_H),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(14),
                padding: UiRect::horizontal(px(PAD)),
                ..default()
            },
            BackgroundColor(PANEL),
            GlobalZIndex(10),
        ))
        .id();

    let jump = spawn_button(&mut commands, Action::Jump, BIG);
    let actions = commands
        .spawn(Node {
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        })
        .id();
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
                        left: px(-3),
                        top: px(-3),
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
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                height: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(14),
                overflow: Overflow::clip(),
                ..default()
            },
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
                (
                    HudText::Title,
                    Text::new(""),
                    TextFont::from_font_size(20.0),
                    TextColor(INK)
                ),
                (
                    HudText::Hint,
                    Text::new(""),
                    TextFont::from_font_size(15.0),
                    TextColor(INK)
                ),
                (
                    HudText::Pieces,
                    Text::new(""),
                    TextFont::from_font_size(16.0),
                    TextColor(INK)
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

    // The X: close the level, back to the menu.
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
            BorderColor::all(INK.with_alpha(0.35)),
            GlobalZIndex(10),
            children![(
                Text::new("X"),
                TextFont::from_font_size(28.0),
                TextColor(INK)
            )],
        ))
        .observe(|_: On<PointerClick>, mut menu: ResMut<MenuOpen>| menu.0 = true);

    let left = spawn_button(&mut commands, Action::Left, BIG);
    let right = spawn_button(&mut commands, Action::Right, BIG);
    commands
        .entity(bar)
        .add_children(&[jump, actions, info, left, right]);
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
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(size / 2.0)),
                border: UiRect::all(px(3)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(INK.with_alpha(0.3)),
        ))
        .add_children(&[icon, badge])
        .id()
}

pub fn update_toolbar(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    touch: Res<TouchUi>,
    actions: Res<Actions>,
    game: Res<Game>,
    icons: Option<Res<ControlIcons>>,
    pieces: Query<(Entity, &Piece, &Body, Has<Leader>, Has<Rocket>)>,
    mut buttons: Query<(&mut ToolButton, &mut Node, &mut BackgroundColor)>,
    mut pictures: Query<&mut ImageNode, Without<RayRing>>,
    ring: Single<(&RayRing, &mut ImageNode)>,
    mut device: Local<Device>,
) {
    let Some(icons) = icons else { return };

    // Badges follow the device that was used last.
    if keys.get_just_pressed().next().is_some() {
        *device = Device::Keyboard;
    }
    if gamepads
        .iter()
        .any(|p| p.get_just_pressed().next().is_some() || p.left_stick().x.abs() > 0.4)
    {
        *device = Device::Gamepad;
    }
    let badge = if touch.enabled {
        Badge::Hidden
    } else {
        Badge::Of(*device)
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
    // A gamepad reaches Shape, Split, Join and Sleep through the menu.
    let use_menu = badge == Badge::Of(Device::Gamepad);
    // Whether each of those would work right now; the ones that won't are
    // faded, and pressing them says why.
    let riding = leader.is_some_and(|(_, p, ..)| p.riding.is_some());
    let touching = leader.is_some_and(|(me, _, body, ..)| {
        pieces
            .iter()
            .any(|(e, _, b, ..)| e != me && b.rect.near(&body.rect, 4.0))
    });
    let ready = |a: Action| match a {
        Action::Reshape | Action::Split => !riding,
        Action::Merge => !riding && touching,
        _ => true,
    };
    let offered = |a: Action| items.iter().any(|m: &MenuItem| m.action() == a);

    // How much ray power is left, as a ring that empties anticlockwise.
    let power = leader.map_or(1.0, |(_, p, ..)| (p.ray_energy / RAY_ENERGY).clamp(0.0, 1.0));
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
            (
                Action::Reshape | Action::Split | Action::Merge | Action::Sleep,
                TouchMode::Play,
            ) => !use_menu && offered(b.action),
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
            INK.with_alpha(0.22)
        } else {
            Color::WHITE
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

fn keycap(g: &mut ChildSpawnerCommands, width: f32) -> Entity {
    g.spawn((
        Node {
            min_width: px(width),
            height: px(CAP),
            padding: UiRect::horizontal(px(3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        BorderColor::all(INK),
    ))
    .id()
}

fn key_letter(g: &mut ChildSpawnerCommands, s: &'static str) {
    let cap = keycap(g, CAP);
    g.commands().entity(cap).with_child((
        Text::new(s),
        TextFont::from_font_size(15.0),
        TextColor(INK),
    ));
}

fn key_image(g: &mut ChildSpawnerCommands, img: Handle<Image>, w: f32, flip: bool) {
    let cap = keycap(g, w);
    let mut node = ImageNode::new(img);
    node.flip_x = flip;
    g.commands().entity(cap).with_child((
        node,
        Node {
            width: px(w - 8.0),
            height: px(CAP - 8.0),
            ..default()
        },
    ));
}

/// The key for a button. Menu also cancels a choice, and Jump confirms one.
fn keyboard_badge(g: &mut ChildSpawnerCommands, icons: &ControlIcons, a: Action) {
    match a {
        Action::Left => key_image(g, icons.arrow.clone(), CAP, false),
        Action::Right => key_image(g, icons.arrow.clone(), CAP, true),
        Action::Jump => key_image(g, icons.space.clone(), 50.0, false),
        Action::Menu => key_letter(g, "E"),
        Action::Reshape => key_letter(g, "R"),
        Action::Split => key_letter(g, "S"),
        Action::Merge => key_letter(g, "M"),
        Action::Sleep => key_letter(g, "Z"),
        Action::Switch => key_image(g, icons.tab.clone(), 38.0, false),
        Action::Rays => key_letter(g, "F"),
        _ => {}
    }
}

fn gamepad_badge(g: &mut ChildSpawnerCommands, icons: &ControlIcons, a: Action) {
    let img = match a {
        Action::Left | Action::Right => icons.dpad.clone(),
        Action::Jump => icons.face[0].clone(),
        Action::Menu => icons.face[2].clone(),
        Action::Switch => icons.face[3].clone(),
        Action::Rays => icons.trigger.clone(),
        _ => return,
    };
    g.spawn((
        ImageNode::new(img),
        Node {
            width: px(CAP + 6.0),
            height: px(CAP + 6.0),
            border_radius: BorderRadius::all(px((CAP + 6.0) / 2.0)),
            ..default()
        },
        BackgroundColor(Color::WHITE),
    ));
}

/// How many steps the ray power ring is drawn in.
const RING_STEPS: usize = 20;
const RAY_ORANGE: Color = Color::srgb(1.0, 0.55, 0.1);

/// The ring round the Rays button, with its pictures from empty to full.
#[derive(Component)]
pub struct RayRing(Vec<Handle<Image>>);

/// The ray power ring at `full` (0..1): a faint track, and an orange arc
/// from the top going clockwise, with round ends.
fn paint_ring(full: f32) -> Canvas {
    let s = 128.0;
    let c = v(s / 2.0, s / 2.0);
    let (r, w) = (s / 2.0 - 6.0, 5.5);
    let mut cv = Canvas::new(s as usize, s as usize);
    cv.fill(INK.with_alpha(0.12), |p| (p.distance(c) - r).abs() - w);
    if full <= 0.0 {
        return cv;
    }
    let end = full * std::f32::consts::TAU;
    // Angle clockwise from the top, 0..TAU (canvas y points down).
    let at = |a: f32| c + Vec2::new(a.sin(), -a.cos()) * r;
    cv.fill(RAY_ORANGE, |p| {
        let d = p - c;
        let a = d.x.atan2(-d.y).rem_euclid(std::f32::consts::TAU);
        if a <= end {
            (d.length() - r).abs() - w
        } else {
            p.distance(at(0.0)).min(p.distance(at(end))) - w
        }
    });
    cv
}
