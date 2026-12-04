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
use crate::input::{Action, Actions};
use crate::level::LevelKind;
use crate::piece::actions::{JOIN_REACH, MenuItem, item_ready, menu_items};
use crate::piece::{Body, Leader, Piece, RAY_ENERGY};
use crate::rocket::Rocket;
use crate::ui::controls::{Canvas, ControlIcons, TouchMode, v};
use crate::ui::hud::{GoalPanel, HudColumn, HudText};
use crate::ui::menu::MenuOpen;
use crate::ui::theme::INK;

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

/// Gap between a compact button and the screen edge.
const GUTTER: f32 = 14.0;
/// Below this many logical px on the short side, the layout is compact.
const COMPACT_BELOW: f32 = 500.0;
/// Seconds the compact chip shows the level's name and hint for.
const INTRO_SECS: f32 = 6.0;

/// How the controls are laid out for this screen: the full toolbar, or the
/// compact phone layout. `NB_COMPACT=1` (or `0`) forces it either way.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct ScreenLayout {
    pub compact: bool,
    /// Size of Jump, Left and Right.
    pub big: f32,
    /// Size of the other buttons.
    pub small: f32,
    /// Whether to show the level's name, hint and moving tip. Always on in
    /// the full layout; in the compact one, only as a level starts.
    pub details: bool,
}

impl Default for ScreenLayout {
    fn default() -> Self {
        Self::for_size(Vec2::new(1280.0, 720.0), None)
    }
}

impl ScreenLayout {
    /// The layout for a window `size` logical px, `forced` compact or not.
    pub fn for_size(size: Vec2, forced: Option<bool>) -> Self {
        let short = size.min_element();
        let compact = forced.unwrap_or(short < COMPACT_BELOW);
        if !compact {
            return Self {
                compact,
                big: BIG,
                small: SMALL,
                details: true,
            };
        }
        let big = (short * 0.22).clamp(64.0, 96.0);
        Self {
            compact,
            big,
            small: (big * 0.75).clamp(50.0, 72.0),
            details: true,
        }
    }

    /// How much of the bottom of the window the controls take from the game.
    pub fn reserved_bottom(&self) -> f32 {
        if self.compact { 0.0 } else { TOOLBAR_H }
    }

    /// How wide a strip at each side the compact buttons stand in.
    pub fn side_margin(&self) -> f32 {
        if self.compact {
            2.0 * GUTTER + self.big
        } else {
            0.0
        }
    }

    fn size_of(&self, a: Action) -> f32 {
        match a {
            Action::Jump | Action::Left | Action::Right => self.big,
            _ => self.small,
        }
    }

    /// A button's colour when not pressed: see-through over the game when
    /// compact.
    fn button_bg(&self) -> Color {
        Color::WHITE.with_alpha(if self.compact { 0.55 } else { 1.0 })
    }
}

/// Picks the layout from the window size each frame, and times the compact
/// chip's introduction of each level.
pub fn measure_screen(
    window: Single<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
    game: Res<Game>,
    menu: Res<MenuOpen>,
    mut layout: ResMut<ScreenLayout>,
    mut level: Local<Option<usize>>,
    mut shown_for: Local<f32>,
    mut forced: Local<Option<Option<bool>>>,
) {
    let forced = *forced.get_or_insert_with(|| std::env::var("NB_COMPACT").ok().map(|v| v != "0"));
    // Every level start, or return from the menu, brings the intro back.
    if menu.0 || *level != Some(game.index) {
        *level = Some(game.index);
        *shown_for = 0.0;
    } else {
        *shown_for += time.delta_secs();
    }
    let mut next = ScreenLayout::for_size(window.size(), forced);
    next.details = !next.compact || *shown_for < INTRO_SECS;
    if *layout != next {
        *layout = next;
    }
}

/// The toolbar's containers, for restyling when the layout changes.
#[derive(Resource)]
pub struct ToolbarParts {
    bar: Entity,
    actions: Entity,
    info: Entity,
}

fn bar_node(l: &ScreenLayout) -> Node {
    let base = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(0),
        bottom: px(0),
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(14),
        ..default()
    };
    if l.compact {
        // The whole screen, so the buttons and chip can sit in its corners.
        Node { top: px(0), ..base }
    } else {
        Node {
            height: px(TOOLBAR_H),
            padding: UiRect::horizontal(px(PAD)),
            ..base
        }
    }
}

fn actions_node(l: &ScreenLayout) -> Node {
    if l.compact {
        // A column up the left edge, starting just above Jump.
        Node {
            position_type: PositionType::Absolute,
            left: px(GUTTER + (l.big - l.small) / 2.0),
            bottom: px(GUTTER + l.big + 12.0),
            flex_direction: FlexDirection::ColumnReverse,
            align_items: AlignItems::Center,
            row_gap: px(10),
            ..default()
        }
    } else {
        Node {
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        }
    }
}

fn info_node(l: &ScreenLayout) -> Node {
    let base = Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(14),
        overflow: Overflow::clip(),
        ..default()
    };
    if l.compact {
        // A chip in the top-left corner, clear of the X in the top-right.
        Node {
            position_type: PositionType::Absolute,
            left: px(GUTTER),
            top: px(GUTTER),
            max_width: percent(50),
            padding: UiRect::all(px(8)),
            border_radius: BorderRadius::all(px(14)),
            ..base
        }
    } else {
        Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            min_width: px(0),
            height: percent(100),
            ..base
        }
    }
}

/// Lays the toolbar out for the screen when the layout changes, and shows or
/// hides the compact chip's name and hint.
pub fn apply_layout(
    layout: Res<ScreenLayout>,
    parts: Res<ToolbarParts>,
    buttons: Query<(Entity, &ToolButton)>,
    ring: Single<Entity, With<RayRing>>,
    texts: Query<(Entity, &HudText)>,
    mut nodes: Query<&mut Node>,
    mut colors: Query<&mut BackgroundColor>,
) {
    if !layout.is_changed() {
        return;
    }
    let l = *layout;
    if let Ok(mut n) = nodes.get_mut(parts.bar) {
        *n = bar_node(&l);
    }
    if let Ok(mut n) = nodes.get_mut(parts.actions) {
        *n = actions_node(&l);
    }
    if let Ok(mut n) = nodes.get_mut(parts.info) {
        *n = info_node(&l);
    }
    if let Ok(mut c) = colors.get_mut(parts.bar) {
        c.0 = if l.compact { Color::NONE } else { PANEL };
    }
    if let Ok(mut c) = colors.get_mut(parts.info) {
        c.0 = if l.compact {
            PANEL.with_alpha(0.85)
        } else {
            Color::NONE
        };
    }
    for (e, b) in &buttons {
        let size = l.size_of(b.action);
        if let Ok(mut n) = nodes.get_mut(e) {
            n.width = px(size);
            n.height = px(size);
            n.border_radius = BorderRadius::all(px(size / 2.0));
            // Compact: Jump and the arrows go to the bottom corners. The
            // action buttons are placed by their column.
            let corner = |left: Option<f32>, right: Option<f32>| {
                (
                    PositionType::Absolute,
                    left.map_or(Val::Auto, px),
                    right.map_or(Val::Auto, px),
                    px(GUTTER),
                )
            };
            let (position_type, left, right, bottom) = match (l.compact, b.action) {
                (true, Action::Jump) => corner(Some(GUTTER), None),
                (true, Action::Right) => corner(None, Some(GUTTER)),
                (true, Action::Left) => corner(None, Some(GUTTER + l.big + 14.0)),
                _ => (PositionType::Relative, Val::Auto, Val::Auto, Val::Auto),
            };
            n.position_type = position_type;
            n.left = left;
            n.right = right;
            n.bottom = bottom;
        }
        if let Ok(mut n) = nodes.get_mut(b.icon) {
            n.width = px(size * 0.62);
            n.height = px(size * 0.62);
        }
    }
    if let Ok(mut n) = nodes.get_mut(*ring) {
        n.width = px(l.small);
        n.height = px(l.small);
    }
    for (e, t) in &texts {
        let show = match t {
            HudText::Title | HudText::Hint => l.details,
            HudText::Pieces => true,
            HudText::Banner => continue,
        };
        if let Ok(mut n) = nodes.get_mut(e) {
            n.display = if show { Display::Flex } else { Display::None };
        }
    }
}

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
    // Laid out for a big screen here; `apply_layout` redoes it for the real one.
    let l = ScreenLayout::default();
    let bar = commands
        .spawn((
            bar_node(&l),
            BackgroundColor(PANEL),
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
    layout: Res<ScreenLayout>,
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
            INK.with_alpha(0.22)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phones_get_the_compact_layout() {
        // iPhone in Safari, landscape and portrait.
        for size in [Vec2::new(844.0, 390.0), Vec2::new(390.0, 844.0)] {
            let l = ScreenLayout::for_size(size, None);
            assert!(l.compact, "{size}");
            assert_eq!(l.reserved_bottom(), 0.0);
            assert!(l.big >= 64.0 && l.small >= 50.0, "buttons too small: {l:?}");
        }
        // iPad and a laptop keep the toolbar.
        for size in [Vec2::new(1024.0, 768.0), Vec2::new(1280.0, 720.0)] {
            let l = ScreenLayout::for_size(size, None);
            assert!(!l.compact, "{size}");
            assert_eq!(l.reserved_bottom(), TOOLBAR_H);
        }
        assert!(ScreenLayout::for_size(Vec2::new(1280.0, 720.0), Some(true)).compact);
        assert!(!ScreenLayout::for_size(Vec2::new(844.0, 390.0), Some(false)).compact);
    }
}
