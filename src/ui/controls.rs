//! A small picture guide to the controls, in the bottom-left corner: for
//! each thing you can do right now, the key or gamepad button and a little
//! picture of the action. No words, so it works before kids can read.
//!
//! The pictures are painted into images at startup (the game ships no image
//! files), and the guide follows whichever device was used last. It hides
//! while the touch buttons are showing, since those are the guide then; the
//! touch buttons wear the same pictures (see `ControlIcons::for_touch`).

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::game::{Game, Phase};
use crate::input::Action;
use crate::level::LevelKind;
use crate::piece::actions::{MenuItem, menu_items};
use crate::piece::{Leader, Piece};
use crate::render::block_style;
use crate::rocket::Rocket;
use crate::ui::menu::MenuOpen;
use crate::ui::touch::TouchUi;

pub(crate) const INK: Color = Color::srgb(0.12, 0.12, 0.2);
const ICON: f32 = 30.0;
const CAP: f32 = 28.0;

/// Something the guide can show a picture of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Do {
    Move,
    Jump,
    Reshape,
    Split,
    Merge,
    /// Open the actions menu.
    Menu,
    Switch,
    Sleep,
    Rays,
    Thrust,
    Drop,
    Choose,
    Confirm,
    Cancel,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Device {
    #[default]
    Keyboard,
    Gamepad,
}

/// What the guide currently shows; it is rebuilt when this changes.
#[derive(Clone, PartialEq, Debug, Default)]
struct Shown {
    device: Device,
    rows: Vec<Do>,
}

#[derive(Resource)]
pub struct ControlIcons {
    actions: Vec<(Do, Handle<Image>)>,
    arrow: Handle<Image>,
    space: Handle<Image>,
    tab: Handle<Image>,
    dpad: Handle<Image>,
    /// Face buttons by position: bottom, right, left, top.
    face: [Handle<Image>; 4],
    /// The right trigger.
    trigger: Handle<Image>,
}

impl ControlIcons {
    fn action(&self, d: Do) -> Handle<Image> {
        self.actions
            .iter()
            .find(|(a, _)| *a == d)
            .map(|(_, h)| h.clone())
            .unwrap_or_default()
    }
}

impl ControlIcons {
    /// The picture on a card in the actions menu.
    pub fn menu_icon(&self, item: MenuItem) -> Handle<Image> {
        self.action(match item {
            MenuItem::Reshape => Do::Reshape,
            MenuItem::Split => Do::Split,
            MenuItem::Join => Do::Merge,
            MenuItem::Sleep => Do::Sleep,
        })
    }
}

/// What the touch buttons do right now, which changes their pictures.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TouchMode {
    #[default]
    Play,
    Rocket,
    /// Choosing from the actions menu or how many to split off.
    Choosing,
    Complete,
}

impl ControlIcons {
    /// The picture for a touch button, and whether to mirror it.
    pub fn for_touch(&self, a: Action, mode: TouchMode) -> (Handle<Image>, bool) {
        use TouchMode::*;
        let d = match (a, mode) {
            (Action::Left, _) => return (self.arrow.clone(), false),
            (Action::Right, _) => return (self.arrow.clone(), true),
            (Action::Jump | Action::Split | Action::Menu, Complete) => Do::Confirm,
            (Action::Jump | Action::Split, Choosing) => Do::Confirm,
            (Action::Menu | Action::Switch | Action::Sleep, Choosing) => Do::Cancel,
            (Action::Jump, Rocket) => Do::Thrust,
            (Action::Menu | Action::Split, Rocket) => Do::Drop,
            (Action::Jump, _) => Do::Jump,
            (Action::Menu, _) => Do::Menu,
            (Action::Split, _) => Do::Split,
            (Action::Reshape, _) => Do::Reshape,
            (Action::Merge, _) => Do::Merge,
            (Action::Switch, _) => Do::Switch,
            (Action::Sleep, _) => Do::Sleep,
            (Action::Rays, _) => Do::Rays,
            (Action::Cancel, _) => Do::Cancel,
            (Action::Reload | Action::SkipLevel, _) => Do::Confirm,
        };
        (self.action(d), false)
    }
}

#[derive(Component, Default)]
pub struct ControlsRoot {
    shown: Option<Shown>,
    device: Device,
}

pub fn spawn_controls(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut add = |c: Canvas| images.add(c.into_image());
    let all = [
        Do::Move,
        Do::Jump,
        Do::Reshape,
        Do::Split,
        Do::Merge,
        Do::Menu,
        Do::Switch,
        Do::Sleep,
        Do::Rays,
        Do::Thrust,
        Do::Drop,
        Do::Choose,
        Do::Confirm,
        Do::Cancel,
    ];
    let actions = all.iter().map(|&d| (d, add(paint_action(d)))).collect();
    let icons = ControlIcons {
        actions,
        arrow: add(paint_arrow_key()),
        space: add(paint_space_key()),
        tab: add(paint_tab_key()),
        dpad: add(paint_dpad()),
        face: [0, 1, 2, 3].map(|i| add(paint_face(i))),
        trigger: add(paint_shoulder(2)),
    };
    commands.insert_resource(icons);
    commands.spawn((
        ControlsRoot::default(),
        Node {
            position_type: PositionType::Absolute,
            left: px(12),
            bottom: px(12),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            padding: UiRect::all(px(6)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.55)),
        Visibility::Hidden,
        GlobalZIndex(5),
    ));
}

pub fn update_controls(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    game: Res<Game>,
    menu: Res<MenuOpen>,
    touch: Res<TouchUi>,
    icons: Res<ControlIcons>,
    pieces: Query<(&Piece, Has<Leader>, Has<Rocket>)>,
    root: Single<(Entity, &mut ControlsRoot, &mut Visibility)>,
) {
    let (root_e, mut root, mut vis) = root.into_inner();

    // Follow the device that was used last.
    if keys.get_just_pressed().next().is_some() {
        root.device = Device::Keyboard;
    }
    if gamepads
        .iter()
        .any(|p| p.get_just_pressed().next().is_some() || p.left_stick().x.abs() > 0.4)
    {
        root.device = Device::Gamepad;
    }

    let visible = !menu.0 && !touch.enabled;
    let want = if visible {
        *vis = Visibility::Inherited;
        Shown {
            device: root.device,
            rows: rows_for(&game, &pieces),
        }
    } else {
        *vis = Visibility::Hidden;
        return;
    };
    if root.shown.as_ref() == Some(&want) {
        return;
    }
    commands.entity(root_e).despawn_children();
    commands.entity(root_e).with_children(|c| {
        for &d in &want.rows {
            c.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(6),
                ..default()
            })
            .with_children(|row| {
                row.spawn(Node {
                    width: px(62),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::FlexEnd,
                    column_gap: px(3),
                    ..default()
                })
                .with_children(|g| match want.device {
                    Device::Keyboard => keyboard_glyph(g, &icons, d),
                    Device::Gamepad => gamepad_glyph(g, &icons, d),
                });
                row.spawn((
                    ImageNode::new(icons.action(d)),
                    Node {
                        width: px(ICON),
                        height: px(ICON),
                        ..default()
                    },
                ));
            });
        }
    });
    root.shown = Some(want);
}

/// The things you can do right now.
fn rows_for(game: &Game, pieces: &Query<(&Piece, Has<Leader>, Has<Rocket>)>) -> Vec<Do> {
    if game.phase == Phase::Complete {
        return vec![Do::Confirm];
    }
    if game.split_select.is_some() || game.action_menu.is_some() {
        return vec![Do::Choose, Do::Confirm, Do::Cancel];
    }
    let leader = pieces.iter().find(|(_, l, _)| *l);
    if leader.is_some_and(|(_, _, rocket)| rocket) {
        return vec![Do::Move, Do::Thrust, Do::Drop];
    }
    let count = pieces.iter().count();
    let mut rows = vec![Do::Move, Do::Jump];
    if leader.is_some_and(|(p, ..)| !menu_items(p.value, count).is_empty()) {
        rows.push(Do::Menu);
    }
    if count > 1 {
        rows.push(Do::Switch);
    }
    if game.level.kind == LevelKind::Rays {
        rows.push(Do::Rays);
    }
    rows
}

fn keycap(g: &mut ChildSpawnerCommands, width: f32) -> Entity {
    g.spawn((
        Node {
            min_width: px(width),
            height: px(CAP),
            padding: UiRect::horizontal(px(4)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.9)),
        BorderColor::all(INK),
    ))
    .id()
}

fn key_letter(g: &mut ChildSpawnerCommands, s: &'static str) {
    let cap = keycap(g, CAP);
    g.commands().entity(cap).with_child((
        Text::new(s),
        TextFont::from_font_size(17.0),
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

fn keyboard_glyph(g: &mut ChildSpawnerCommands, icons: &ControlIcons, d: Do) {
    match d {
        Do::Move | Do::Choose => {
            key_image(g, icons.arrow.clone(), CAP, false);
            key_image(g, icons.arrow.clone(), CAP, true);
        }
        Do::Jump | Do::Thrust | Do::Confirm => key_image(g, icons.space.clone(), 58.0, false),
        Do::Menu | Do::Drop => key_letter(g, "E"),
        Do::Reshape => key_letter(g, "R"),
        Do::Split => key_letter(g, "S"),
        Do::Merge => key_letter(g, "M"),
        Do::Switch => key_image(g, icons.tab.clone(), 40.0, false),
        Do::Sleep => key_letter(g, "Z"),
        Do::Rays => key_letter(g, "F"),
        Do::Cancel => key_letter(g, "Esc"),
    }
}

fn gamepad_glyph(g: &mut ChildSpawnerCommands, icons: &ControlIcons, d: Do) {
    let img = match d {
        Do::Move | Do::Choose => icons.dpad.clone(),
        Do::Jump | Do::Thrust | Do::Confirm => icons.face[0].clone(),
        // Shape, split, join and sleep are in the menu on a gamepad.
        Do::Menu | Do::Drop | Do::Reshape | Do::Split | Do::Merge | Do::Sleep => {
            icons.face[2].clone()
        }
        Do::Cancel => icons.face[1].clone(),
        Do::Switch => icons.face[3].clone(),
        Do::Rays => icons.trigger.clone(),
    };
    g.spawn((
        ImageNode::new(img),
        Node {
            width: px(CAP + 2.0),
            height: px(CAP + 2.0),
            ..default()
        },
    ));
}

// ---------------------------------------------------------------------------
// A tiny painter: shapes are signed distance functions (negative inside), in
// pixels with y pointing down, filled with a one-pixel soft edge.

pub(crate) struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

impl Canvas {
    pub(crate) fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: vec![[0.0; 4]; w * h],
        }
    }

    pub(crate) fn fill(&mut self, color: Color, sdf: impl Fn(Vec2) -> f32) {
        self.fill_within(
            color,
            Vec2::ZERO,
            Vec2::new(self.w as f32, self.h as f32),
            sdf,
        );
    }

    /// `fill`, only looking at pixels between `min` and `max` (for small
    /// shapes on a big canvas).
    pub(crate) fn fill_within(
        &mut self,
        color: Color,
        min: Vec2,
        max: Vec2,
        sdf: impl Fn(Vec2) -> f32,
    ) {
        let c = color.to_srgba();
        let x0 = (min.x.floor().max(0.0) as usize).min(self.w);
        let y0 = (min.y.floor().max(0.0) as usize).min(self.h);
        let x1 = (max.x.ceil().max(0.0) as usize).min(self.w);
        let y1 = (max.y.ceil().max(0.0) as usize).min(self.h);
        for y in y0..y1 {
            for x in x0..x1 {
                let d = sdf(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                let a = (0.5 - d).clamp(0.0, 1.0) * c.alpha;
                if a <= 0.0 {
                    continue;
                }
                let dst = &mut self.px[y * self.w + x];
                let out_a = a + dst[3] * (1.0 - a);
                for (i, s) in [c.red, c.green, c.blue].into_iter().enumerate() {
                    dst[i] = (s * a + dst[i] * dst[3] * (1.0 - a)) / out_a;
                }
                dst[3] = out_a;
            }
        }
    }

    /// A piece of `cols × rows` blocks worth `value`, top-left at `at`.
    pub(crate) fn piece(&mut self, at: Vec2, cols: u32, rows: u32, cell: f32, value: u32) {
        for r in 0..rows {
            for col in 0..cols {
                // Blocks are numbered from the bottom-left, row by row.
                let i = (rows - 1 - r) * cols + col;
                let (fill, border) = block_style(value, i);
                let c = at + Vec2::new(col as f32 + 0.5, r as f32 + 0.5) * cell;
                let half = Vec2::splat(cell / 2.0);
                self.fill(border, |p| rbox(p, c, half, 3.0));
                self.fill(fill, |p| rbox(p, c, half - 2.5, 1.5));
            }
        }
    }

    fn arrow(&mut self, color: Color, from: Vec2, to: Vec2, width: f32, head: f32) {
        let dir = (to - from).normalize();
        let side = Vec2::new(-dir.y, dir.x) * head * 0.6;
        let base = to - dir * head;
        self.fill(color, |p| segment(p, from, base + dir, width / 2.0));
        self.fill(color, |p| triangle(p, to, base + side, base - side));
    }

    /// An arc from angle `a0` to `a1` (clockwise on screen) with a head at `a1`.
    fn arc_arrow(&mut self, color: Color, c: Vec2, r: f32, a0: f32, a1: f32, w: f32, head: f32) {
        let end = c + Vec2::from_angle(a1) * r;
        let tangent = Vec2::from_angle(a1).perp();
        let side = Vec2::from_angle(a1) * head * 0.6;
        self.fill(color, |p| arc(p, c, r, a0, a1, w));
        let tip = end + tangent * head * 0.8;
        let base = end - tangent * head * 0.2;
        self.fill(color, |p| triangle(p, tip, base + side, base - side));
    }

    pub(crate) fn into_image(self) -> Image {
        let to8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let data = self
            .px
            .iter()
            .flat_map(|p| [to8(p[0]), to8(p[1]), to8(p[2]), to8(p[3])])
            .collect();
        Image::new(
            Extent3d {
                width: self.w as u32,
                height: self.h as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
}

pub(crate) fn rbox(p: Vec2, c: Vec2, half: Vec2, r: f32) -> f32 {
    let q = (p - c).abs() - half + r;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
}

pub(crate) fn circle(p: Vec2, c: Vec2, r: f32) -> f32 {
    p.distance(c) - r
}

pub(crate) fn segment(p: Vec2, a: Vec2, b: Vec2, r: f32) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t) - r
}

pub(crate) fn triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> f32 {
    // Distance to the nearest edge, negative inside (either winding).
    let edges = [(a, b), (b, c), (c, a)];
    let dist = edges
        .iter()
        .map(|&(u, v)| segment(p, u, v, 0.0))
        .fold(f32::MAX, f32::min);
    let cross = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u);
    let s = [cross(a, b), cross(b, c), cross(c, a)];
    let inside = s.iter().all(|&v| v >= 0.0) || s.iter().all(|&v| v <= 0.0);
    if inside { -dist } else { dist }
}

/// An arc of a circle, from angle `a0` to `a1` (radians, y down).
pub(crate) fn arc(p: Vec2, c: Vec2, r: f32, a0: f32, a1: f32, w: f32) -> f32 {
    let d = p - c;
    let ang = d.y.atan2(d.x);
    if ang >= a0 && ang <= a1 {
        (d.length() - r).abs() - w
    } else {
        let end = |a: f32| c + Vec2::from_angle(a) * r;
        p.distance(end(a0)).min(p.distance(end(a1))) - w
    }
}

pub(crate) fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

const FLAME: Color = Color::srgb(1.0, 0.55, 0.1);
const FLAME_CORE: Color = Color::srgb(1.0, 0.88, 0.35);
const OK: Color = Color::srgb(0.24, 0.71, 0.29);
const NO: Color = Color::srgb(0.91, 0.15, 0.17);
pub(crate) const FAINT: Color = Color::srgba(0.12, 0.12, 0.2, 0.3);

/// The picture of an action, 64 px square.
fn paint_action(d: Do) -> Canvas {
    let mut cv = Canvas::new(64, 64);
    match d {
        Do::Move => {
            cv.piece(v(21.0, 21.0), 1, 1, 22.0, 1);
            cv.fill(INK, |p| {
                triangle(p, v(3.0, 32.0), v(15.0, 22.0), v(15.0, 42.0))
            });
            cv.fill(INK, |p| {
                triangle(p, v(61.0, 32.0), v(49.0, 22.0), v(49.0, 42.0))
            });
        }
        Do::Jump => {
            cv.piece(v(22.0, 38.0), 1, 1, 20.0, 1);
            cv.arrow(INK, v(32.0, 33.0), v(32.0, 3.0), 6.0, 13.0);
        }
        Do::Reshape => {
            cv.piece(v(3.0, 20.0), 1, 3, 13.0, 3);
            cv.piece(v(22.0, 46.0), 3, 1, 13.0, 3);
            cv.arc_arrow(INK, v(17.0, 50.0), 31.0, -1.5, -0.55, 3.0, 11.0);
        }
        Do::Split => {
            cv.piece(v(6.0, 28.0), 1, 2, 14.0, 2);
            cv.piece(v(44.0, 28.0), 1, 2, 14.0, 2);
            cv.arrow(INK, v(28.0, 14.0), v(4.0, 14.0), 5.0, 11.0);
            cv.arrow(INK, v(36.0, 14.0), v(60.0, 14.0), 5.0, 11.0);
        }
        Do::Merge => {
            cv.piece(v(16.0, 28.0), 1, 2, 14.0, 2);
            cv.piece(v(34.0, 28.0), 1, 2, 14.0, 2);
            cv.arrow(INK, v(3.0, 14.0), v(28.0, 14.0), 5.0, 11.0);
            cv.arrow(INK, v(61.0, 14.0), v(36.0, 14.0), 5.0, 11.0);
        }
        Do::Switch => {
            cv.piece(v(4.0, 40.0), 1, 1, 18.0, 1);
            cv.piece(v(42.0, 40.0), 1, 1, 18.0, 2);
            cv.arc_arrow(INK, v(32.0, 42.0), 20.0, -2.75, -0.75, 3.0, 11.0);
        }
        Do::Menu => {
            // A block thinking "what shall I do?": a bubble with three dots.
            cv.piece(v(4.0, 38.0), 1, 1, 22.0, 1);
            cv.fill(INK, |p| rbox(p, v(40.0, 18.0), v(21.0, 13.0), 8.0));
            cv.fill(INK, |p| {
                triangle(p, v(24.0, 26.0), v(34.0, 29.0), v(22.0, 38.0))
            });
            for x in [29.0, 40.0, 51.0] {
                cv.fill(Color::WHITE, |p| circle(p, v(x, 18.0), 3.5));
            }
        }
        Do::Sleep => {
            // A block with its eyes shut, and Zs floating up.
            cv.piece(v(4.0, 34.0), 1, 1, 26.0, 1);
            for x in [11.0, 23.0] {
                cv.fill(INK, |p| segment(p, v(x - 3.0, 44.0), v(x + 3.0, 44.0), 1.5));
            }
            let zed = |cv: &mut Canvas, at: Vec2, s: f32, w: f32| {
                let (a, b) = (at, at + v(s, 0.0));
                let (c, d) = (at + v(0.0, s), at + v(s, s));
                cv.fill(INK, |p| {
                    segment(p, a, b, w)
                        .min(segment(p, b, c, w))
                        .min(segment(p, c, d, w))
                });
            };
            zed(&mut cv, v(36.0, 22.0), 12.0, 2.5);
            zed(&mut cv, v(48.0, 5.0), 9.0, 2.0);
        }
        Do::Rays => {
            cv.piece(v(20.0, 6.0), 1, 1, 24.0, 1);
            for x in [24.0, 32.0, 40.0] {
                cv.fill(FLAME, |p| {
                    triangle(p, v(x - 4.5, 32.0), v(x + 4.5, 32.0), v(x, 60.0))
                });
                cv.fill(FLAME_CORE, |p| {
                    triangle(p, v(x - 2.0, 32.0), v(x + 2.0, 32.0), v(x, 46.0))
                });
            }
        }
        Do::Thrust => {
            cv.arrow(INK, v(32.0, 38.0), v(32.0, 3.0), 6.0, 14.0);
            cv.fill(FLAME, |p| {
                triangle(p, v(23.0, 42.0), v(41.0, 42.0), v(32.0, 62.0))
            });
            cv.fill(FLAME_CORE, |p| {
                triangle(p, v(27.0, 42.0), v(37.0, 42.0), v(32.0, 53.0))
            });
        }
        Do::Drop => {
            cv.piece(v(22.0, 3.0), 1, 1, 20.0, 1);
            cv.arrow(INK, v(32.0, 29.0), v(32.0, 61.0), 6.0, 13.0);
        }
        Do::Choose => {
            cv.piece(v(17.0, 23.0), 1, 1, 14.0, 1);
            cv.piece(v(33.0, 23.0), 1, 1, 14.0, 2);
            cv.fill(INK, |p| {
                triangle(p, v(2.0, 30.0), v(13.0, 21.0), v(13.0, 39.0))
            });
            cv.fill(INK, |p| {
                triangle(p, v(62.0, 30.0), v(51.0, 21.0), v(51.0, 39.0))
            });
        }
        Do::Confirm => {
            cv.fill(OK, |p| {
                segment(p, v(10.0, 34.0), v(25.0, 49.0), 4.5).min(segment(
                    p,
                    v(25.0, 49.0),
                    v(54.0, 16.0),
                    4.5,
                ))
            });
        }
        Do::Cancel => {
            cv.fill(NO, |p| {
                segment(p, v(14.0, 14.0), v(50.0, 50.0), 4.5).min(segment(
                    p,
                    v(50.0, 14.0),
                    v(14.0, 50.0),
                    4.5,
                ))
            });
        }
    }
    cv
}

/// A left arrow for an arrow key (flipped for right).
fn paint_arrow_key() -> Canvas {
    let mut cv = Canvas::new(64, 64);
    cv.arrow(INK, v(56.0, 32.0), v(8.0, 32.0), 8.0, 22.0);
    cv
}

/// The bracket printed on a space bar.
fn paint_space_key() -> Canvas {
    let mut cv = Canvas::new(100, 40);
    cv.fill(INK, |p| {
        segment(p, v(12.0, 14.0), v(12.0, 28.0), 3.0)
            .min(segment(p, v(12.0, 28.0), v(88.0, 28.0), 3.0))
            .min(segment(p, v(88.0, 28.0), v(88.0, 14.0), 3.0))
    });
    cv
}

/// An arrow into a bar, as printed on the Tab key.
fn paint_tab_key() -> Canvas {
    let mut cv = Canvas::new(64, 40);
    cv.arrow(INK, v(6.0, 20.0), v(48.0, 20.0), 5.0, 16.0);
    cv.fill(INK, |p| segment(p, v(55.0, 6.0), v(55.0, 34.0), 3.0));
    cv
}

/// A d-pad with left and right picked out.
fn paint_dpad() -> Canvas {
    let mut cv = Canvas::new(64, 64);
    let grey = Color::srgb(0.72, 0.73, 0.76);
    cv.fill(grey, |p| rbox(p, v(32.0, 32.0), v(10.0, 28.0), 4.0));
    cv.fill(INK, |p| rbox(p, v(32.0, 32.0), v(28.0, 10.0), 4.0));
    cv.fill(Color::WHITE, |p| {
        triangle(p, v(8.0, 32.0), v(17.0, 25.0), v(17.0, 39.0))
    });
    cv.fill(Color::WHITE, |p| {
        triangle(p, v(56.0, 32.0), v(47.0, 25.0), v(47.0, 39.0))
    });
    cv
}

/// The four face buttons as a diamond, with one lit: 0 bottom, 1 right,
/// 2 left, 3 top (green, red, blue, yellow like most pads).
fn paint_face(which: usize) -> Canvas {
    let mut cv = Canvas::new(64, 64);
    let spots = [v(32.0, 51.0), v(51.0, 32.0), v(13.0, 32.0), v(32.0, 13.0)];
    let colors = [
        Color::srgb(0.24, 0.71, 0.29),
        Color::srgb(0.91, 0.15, 0.17),
        Color::srgb(0.18, 0.47, 0.9),
        Color::srgb(1.0, 0.78, 0.1),
    ];
    for (i, &c) in spots.iter().enumerate() {
        if i == which {
            cv.fill(INK, |p| circle(p, c, 12.0));
            cv.fill(colors[i], |p| circle(p, c, 9.5));
        } else {
            cv.fill(FAINT, |p| circle(p, c, 10.0).abs() - 1.5);
        }
    }
    cv
}

/// The top of a pad with one shoulder button lit: 0 left bumper, 1 right
/// bumper, 2 right trigger.
fn paint_shoulder(which: usize) -> Canvas {
    let mut cv = Canvas::new(64, 64);
    let shapes = [
        (v(17.0, 46.0), v(13.0, 6.0), 5.0),  // left bumper
        (v(47.0, 46.0), v(13.0, 6.0), 5.0),  // right bumper
        (v(47.0, 22.0), v(10.0, 13.0), 7.0), // right trigger
        (v(17.0, 22.0), v(10.0, 13.0), 7.0), // left trigger
    ];
    for (i, &(c, half, r)) in shapes.iter().enumerate() {
        if i == which {
            cv.fill(INK, |p| rbox(p, c, half, r));
        } else {
            cv.fill(FAINT, |p| rbox(p, c, half, r).abs() - 1.5);
        }
    }
    cv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_are_negative_inside() {
        let c = v(10.0, 10.0);
        assert!(rbox(c, c, v(4.0, 4.0), 1.0) < 0.0);
        assert!(rbox(v(20.0, 10.0), c, v(4.0, 4.0), 1.0) > 0.0);
        assert!(triangle(v(5.0, 4.0), v(0.0, 0.0), v(10.0, 0.0), v(5.0, 10.0)) < 0.0);
        assert!(triangle(v(5.0, 4.0), v(0.0, 0.0), v(5.0, 10.0), v(10.0, 0.0)) < 0.0);
        assert!(triangle(v(5.0, 20.0), v(0.0, 0.0), v(10.0, 0.0), v(5.0, 10.0)) > 0.0);
    }

    #[test]
    fn every_action_has_a_picture() {
        for d in [
            Do::Move,
            Do::Split,
            Do::Menu,
            Do::Sleep,
            Do::Rays,
            Do::Confirm,
        ] {
            let cv = paint_action(d);
            assert!(cv.px.iter().any(|p| p[3] > 0.9), "{d:?} is blank");
        }
    }
}
