//! The toolbar down the right edge of the screen, shaped like a hockey stick:
//! a strip with the MENU button, the level's name, hint and goal, the block
//! count and the buttons for what you can do right now, and at the bottom a
//! foot that sticks out to the left with the big Left, Right and Jump
//! buttons.
//!
//! The buttons work from touch and the mouse, and light up when their key or
//! gamepad button is held. Touches are hit-tested by hand against the laid-out
//! buttons, not by Bevy UI, so several fingers can press different buttons at
//! once (run and jump together). Each button wears a picture, not a word,
//! since the players can't read yet; the pictures follow what the button does
//! right now. Unless the player is using touch, each button also wears a
//! little badge with its key or gamepad button.
//!
//! The camera keeps the level in the open area to the left of the strip
//! (see `camera::follow_camera`), so the toolbar never covers the player.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::{Game, Phase};
use crate::input::{Action, Actions};
use crate::level::LevelKind;
use crate::piece::actions::menu_items;
use crate::piece::{Leader, Piece, RAY_ENERGY};
use crate::rocket::Rocket;
use crate::ui::controls::{Canvas, ControlIcons, INK, TouchMode, v};
use crate::ui::hud::{GoalPanel, HudColumn, HudText};
use crate::ui::menu::MenuOpen;

/// Width of the strip, in logical px. The camera and the centred pop-ups
/// leave this much room on the right.
pub const TOOLBAR_W: f32 = 196.0;
/// The big buttons in the foot.
const BIG: f32 = 104.0;
/// The buttons in the strip, two to a row.
const SMALL: f32 = 78.0;
const PAD: f32 = 12.0;
/// Radius of the curve where the strip meets the foot.
const HEEL: f32 = 34.0;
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
    let heel = images.add(paint_heel().into_image());
    let ring_steps: Vec<_> = (0..=RING_STEPS)
        .map(|i| images.add(paint_ring(i as f32 / RING_STEPS as f32).into_image()))
        .collect();
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                top: px(0),
                bottom: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                ..default()
            },
            GlobalZIndex(10),
        ))
        .id();

    // The strip.
    let strip = commands
        .spawn((
            Node {
                width: px(TOOLBAR_W),
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                padding: UiRect::all(px(PAD)),
                border_radius: BorderRadius::top_left(px(HEEL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .id();
    commands.entity(root).add_child(strip);

    let menu_button = commands
        .spawn((
            Node {
                align_self: AlignSelf::FlexStart,
                flex_shrink: 0.0,
                padding: UiRect::axes(px(14), px(8)),
                border_radius: BorderRadius::all(px(10)),
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(INK.with_alpha(0.35)),
            children![(
                Text::new("MENU"),
                TextFont::from_font_size(18.0),
                TextColor(INK)
            )],
        ))
        .observe(|_: On<PointerClick>, mut menu: ResMut<MenuOpen>| menu.0 = true)
        .id();

    // Name, hint, and (added by `spawn_tip`) the moving tip. It gives way
    // first when the strip runs out of room.
    let column = commands
        .spawn((
            HudColumn,
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                min_height: px(0),
                row_gap: px(6),
                overflow: Overflow::clip(),
                ..default()
            },
            children![
                (
                    HudText::Title,
                    Text::new(""),
                    TextFont::from_font_size(21.0),
                    TextColor(INK)
                ),
                (
                    HudText::Hint,
                    Text::new(""),
                    TextFont::from_font_size(16.0),
                    TextColor(INK)
                ),
            ],
        ))
        .id();
    let spacer = commands
        .spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .id();
    let goal = commands
        .spawn((
            GoalPanel,
            Node {
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                padding: UiRect::all(px(8)),
                border: UiRect::all(px(4)),
                border_radius: BorderRadius::all(px(14)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::WHITE),
        ))
        .id();
    let pieces = commands
        .spawn((
            HudText::Pieces,
            Text::new(""),
            TextFont::from_font_size(17.0),
            TextColor(INK),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .id();
    let actions = commands
        .spawn(Node {
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(12),
            row_gap: px(10),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .id();
    commands
        .entity(strip)
        .add_children(&[menu_button, column, spacer, goal, pieces, actions]);
    for a in [Action::Menu, Action::Switch, Action::Rays] {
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

    // The foot, with the curve joining it to the strip.
    let foot = commands
        .spawn((
            Node {
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),
                padding: UiRect::all(px(PAD + 2.0)),
                border_radius: BorderRadius::top_left(px(BIG / 2.0 + PAD)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .id();
    commands.entity(root).add_child(foot);
    commands.entity(foot).with_child((
        ImageNode::new(heel).with_color(PANEL),
        Node {
            position_type: PositionType::Absolute,
            right: px(TOOLBAR_W),
            top: px(-HEEL),
            width: px(HEEL),
            height: px(HEEL),
            ..default()
        },
    ));
    let left = spawn_button(&mut commands, Action::Left, BIG);
    let right = spawn_button(&mut commands, Action::Right, BIG);
    let jump = spawn_button(&mut commands, Action::Jump, BIG);
    commands.entity(jump).entry::<Node>().and_modify(|mut n| {
        n.margin = UiRect::left(px(14));
    });
    commands.entity(foot).add_children(&[left, right, jump]);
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
    pieces: Query<(&Piece, Has<Leader>, Has<Rocket>)>,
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

    let leader = pieces.iter().find(|(_, l, _)| *l);
    let count = pieces.iter().count();
    let mode = if game.phase == Phase::Complete {
        TouchMode::Complete
    } else if game.split_select.is_some() || game.action_menu.is_some() {
        TouchMode::Choosing
    } else if leader.is_some_and(|(_, _, rocket)| rocket) {
        TouchMode::Rocket
    } else {
        TouchMode::Play
    };
    let has_menu = leader.is_some_and(|(p, ..)| !menu_items(p.value, count).is_empty());

    // How much ray power is left, as a ring that empties anticlockwise.
    let power = leader.map_or(1.0, |(p, ..)| (p.ray_energy / RAY_ENERGY).clamp(0.0, 1.0));
    let (steps, mut ring_img) = ring.into_inner();
    let step = &steps.0[(power * RING_STEPS as f32).round() as usize];
    if ring_img.image != *step {
        ring_img.image = step.clone();
    }

    for (mut b, mut node, mut bg) in &mut buttons {
        // Only the buttons that do something now are shown in the strip.
        let show = match (b.action, mode) {
            (Action::Left | Action::Right | Action::Jump, _) => true,
            (Action::Menu, TouchMode::Play) => has_menu,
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

/// The inside curve where the strip meets the foot: a square with a quarter
/// circle bitten out of its top-left corner. Painted white, tinted to match.
fn paint_heel() -> Canvas {
    let s = 64.0;
    let mut cv = Canvas::new(s as usize, s as usize);
    cv.fill(Color::WHITE, |p| s - p.distance(v(0.0, 0.0)));
    cv
}
