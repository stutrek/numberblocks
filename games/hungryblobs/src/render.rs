//! Pictures, all painted at startup, and the systems that move them to match
//! the `Game`. Only the sand's picture changes as you play.

use bevy::asset::RenderAssetUsages;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use kit::paint::{Canvas, arc, circle, rbox, segment, v};
use kit::theme::{GOLD, INK};

use crate::game::{CRITTER_R, Game, Phase};
use crate::level::{self, BOULDER_R, LEVELS, Level};
use crate::physics::{HUNGRY_R, Trampoline};
use crate::sand::{Area, Grid, RAMP, WORLD, capsule};
use crate::session::{
    AGAIN, BACK, HOME, LEAVE, NEXT, ON, PAGES, RESTART, Session, TILE, page_of, tile_at,
};

pub const SKY: Color = Color::srgb(0.66, 0.88, 0.97);
pub const SAND: Color = Color::srgb(0.96, 0.8, 0.47);
const SAND_EDGE: Color = Color::srgb(0.84, 0.62, 0.3);
/// The back of a tunnel.
const HOLLOW: Color = Color::srgb(0.6, 0.42, 0.27);
const ROCK: Color = Color::srgb(0.45, 0.47, 0.56);
const ROCK_EDGE: Color = Color::srgb(0.3, 0.31, 0.4);
pub const ROCK_LIGHT: Color = Color::srgb(0.7, 0.72, 0.8);
const BLOB: Color = Color::srgb(0.93, 0.36, 0.5);
const BLOB_DARK: Color = Color::srgb(0.8, 0.25, 0.41);
pub const CRITTER: Color = Color::srgb(0.35, 0.78, 0.33);
/// A helium balloon, and its edge.
pub const BALLOON: Color = Color::srgb(0.98, 0.45, 0.75);
const BALLOON_DARK: Color = Color::srgb(0.8, 0.22, 0.52);
const CAP: Color = Color::srgb(0.95, 0.3, 0.22);
const CAP_DARK: Color = Color::srgb(0.75, 0.18, 0.14);
const STEM: Color = Color::srgb(0.98, 0.93, 0.82);
const BUTTON: Color = Color::srgb(0.2, 0.55, 0.9);

const BOULDER: Color = Color::srgb(0.63, 0.57, 0.58);
const GO: Color = Color::srgb(0.25, 0.7, 0.3);

/// How wide the frames on the menu are.
const FRAME: f32 = 8.0;
/// In front of everything else.
const MENU_Z: f32 = 40.0;

/// The ground's pictures have this many world units to a pixel.
const PIXEL: f32 = 2.0;

/// The blob and the bubbles wobble by flipping through pictures of a soft,
/// uneven outline, painted at startup. The last leads back to the first.
const WOBBLES: usize = 32;
const WOBBLES_PER_SECOND: f32 = 14.0;

/// Pictures to flip through, starting part way in.
#[derive(Component, Clone)]
pub struct Wobble(Vec<Handle<Image>>, usize);

/// Distance to an uneven circle. Slow waves run around the edge, some each
/// way, so it looks alive rather than spinning.
fn soft_circle(p: Vec2, c: Vec2, r: f32, turn: f32) -> f32 {
    let d = p - c;
    let a = d.to_angle();
    let wave = 0.035 * (2.0 * a + turn).sin()
        + 0.025 * (3.0 * a - turn + 1.0).sin()
        + 0.012 * (5.0 * a + 2.0 * turn).sin();
    d.length() - r * (1.0 + wave)
}

/// Things that spring back after something happens: 1 just after, down to 0.
#[derive(Resource, Default)]
pub struct Mood {
    pub chomp: f32,
    pub rock: f32,
    pub boing: f32,
    /// How far the blob has turned.
    roll: f32,
}

#[derive(Component)]
pub struct SandPicture(Handle<Image>);
#[derive(Component)]
pub struct Rock;
#[derive(Component)]
pub struct Blob;
/// The blob's skin, which turns as it rolls. Its face stays upright.
#[derive(Component)]
pub struct Skin;
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Face {
    Happy,
    /// Mouth wide open: a critter is near.
    Open,
    /// Puzzled: stuck.
    Hmm,
    /// Big enough to smash the cracked rock.
    Mighty,
}
#[derive(Component)]
pub struct Critter(usize);

/// The balloon around a critter, or the blob.
#[derive(Component)]
pub struct Balloon(Option<usize>);
#[derive(Component)]
pub enum Button {
    Home,
    Restart,
    Again,
    Next,
}
/// Anything that belongs to one level, cleared away when it changes.
#[derive(Component)]
pub struct LevelPicture;
#[derive(Component)]
pub struct Cracked(usize);
#[derive(Component)]
pub struct Spring;
#[derive(Component)]
pub struct Boulder(usize);
/// The part of a boulder that turns. Its face stays upright.
#[derive(Component)]
pub struct BoulderSkin(usize);
#[derive(Component)]
pub enum BoulderFace {
    Asleep(usize),
    Awake(usize),
}
/// The bubble that grows and shrinks with a boulder's snores.
#[derive(Component)]
pub struct Snore(usize);
#[derive(Component)]
pub struct Menu;
/// An arrow that turns the menu's page: on, or back.
#[derive(Component)]
pub struct Turn(bool);
/// A dot for each page of the menu.
#[derive(Component)]
pub struct Dot(usize);
#[derive(Component)]
pub struct Tile(usize);
#[derive(Component)]
pub struct Frame(usize);
#[derive(Component)]
pub struct Tick(usize);

/// Pictures that every level uses, painted once.
#[derive(Resource)]
pub struct Art {
    critter: (Wobble, Sprite),
    balloon: Sprite,
    spring: Sprite,
    boulder: Sprite,
    asleep: Sprite,
    awake: Sprite,
    snore: Sprite,
}
#[derive(Component)]
pub struct Hand;

/// Paint part of a grid: `base` inside, darkening to `edge` at its edge.
fn paint_grid(data: &mut [u8], grid: &Grid, base: Color, edge: Color, area: Area) {
    let size = (WORLD / PIXEL).as_uvec2();
    let (base, edge) = (base.to_srgba(), edge.to_srgba());
    let lo = (area.0 / PIXEL).floor().max(Vec2::ZERO).as_uvec2();
    let hi = (area.1 / PIXEL).ceil().max(Vec2::ZERO).as_uvec2();
    for y in lo.y..hi.y.min(size.y) {
        for x in lo.x..hi.x.min(size.x) {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * PIXEL;
            let solid = grid.sample(p);
            // Speckles, the same every time.
            let h = (x / 2).wrapping_mul(0x9E37_79B1) ^ (y / 2).wrapping_mul(0x85EB_CA77);
            let grain = match (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D) >> 27 {
                0 => 0.93,
                1 => 1.05,
                _ => 1.0,
            };
            let inner = ((solid - 0.6) / 0.35).clamp(0.0, 1.0);
            let c = edge.mix(&base, inner);
            let alpha = ((solid - 0.5) * 3.0 + 0.5).clamp(0.0, 1.0);
            let i = (((size.y - 1 - y) * size.x + x) * 4) as usize;
            for (k, v) in [c.red * grain, c.green * grain, c.blue * grain, alpha]
                .into_iter()
                .enumerate()
            {
                data[i + k] = (v.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
}

fn grid_picture(grid: &Grid, base: Color, edge: Color) -> Image {
    let size = (WORLD / PIXEL).as_uvec2();
    let mut data = vec![0; (size.x * size.y * 4) as usize];
    paint_grid(&mut data, grid, base, edge, (Vec2::ZERO, WORLD));
    Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        // Kept in main memory too, to repaint the sand as it's rubbed.
        RenderAssetUsages::default(),
    )
}

fn skin_picture(turn: f32) -> Image {
    let mut c = Canvas::new(128, 128);
    let o = v(64.0, 64.0);
    c.fill(BLOB_DARK, |p| soft_circle(p, o, 58.0, turn));
    c.fill(BLOB, |p| soft_circle(p, o, 52.0, turn));
    // Spots near the edge, to see it roll.
    for i in 0..5 {
        let at = o + Vec2::from_angle(i as f32 * 1.2566) * 42.0;
        c.fill(BLOB_DARK, |p| circle(p, at, 6.0));
    }
    c.into_image()
}

fn face_picture(face: Face) -> Image {
    let mut c = Canvas::new(128, 128);
    for x in [44.0, 84.0] {
        c.fill(Color::WHITE, |p| circle(p, v(x, 50.0), 15.0));
        c.fill(INK, |p| circle(p, v(x + 2.0, 52.0), 8.0));
        c.fill(Color::WHITE, |p| circle(p, v(x + 5.0, 48.0), 3.0));
    }
    match face {
        Face::Happy => c.fill(INK, |p| {
            arc(p, v(64.0, 70.0), 18.0, 0.3, std::f32::consts::PI - 0.3, 3.5)
        }),
        Face::Open => {
            c.fill(INK, |p| circle(p, v(64.0, 87.0), 20.0));
            c.fill(Color::srgb(1.0, 0.55, 0.6), |p| {
                circle(p, v(64.0, 98.0), 17.0).max(circle(p, v(64.0, 87.0), 16.0))
            });
        }
        Face::Hmm => c.fill(INK, |p| segment(p, v(54.0, 88.0), v(76.0, 84.0), 3.5)),
        Face::Mighty => {
            // Raised eyebrows and a big grin: eager, not cross.
            for x in [44.0, 84.0] {
                c.fill(INK, |p| arc(p, v(x, 46.0), 21.0, -2.2, -0.94, 3.0));
            }
            let grin = |p: Vec2| circle(p, v(64.0, 76.0), 22.0).max(76.0 - p.y);
            c.fill(INK, |p| grin(p) - 3.0);
            c.fill(Color::WHITE, grin);
        }
    }
    c.into_image()
}

/// A little green critter in a bubble.
fn critter_picture(turn: f32) -> Image {
    let mut c = Canvas::new(128, 128);
    let o = v(64.0, 64.0);
    c.fill(Color::srgba(0.85, 0.96, 1.0, 0.4), |p| {
        soft_circle(p, o, 57.0, turn)
    });
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.85), |p| {
        soft_circle(p, o, 55.0, turn).abs() - 2.5
    });
    let dark = Color::srgb(0.2, 0.55, 0.22);
    for x in [-1.0, 1.0] {
        c.fill(dark, |p| {
            segment(p, v(64.0 + x * 10.0, 45.0), v(64.0 + x * 18.0, 24.0), 2.5)
        });
        c.fill(dark, |p| circle(p, v(64.0 + x * 18.0, 23.0), 6.0));
    }
    c.fill(dark, |p| rbox(p, v(64.0, 70.0), v(35.0, 31.0), 28.0));
    c.fill(CRITTER, |p| rbox(p, v(64.0, 70.0), v(31.0, 27.0), 25.0));
    for x in [52.0, 76.0] {
        c.fill(Color::WHITE, |p| circle(p, v(x, 64.0), 9.0));
        c.fill(INK, |p| circle(p, v(x, 65.0), 5.0));
    }
    c.fill(INK, |p| arc(p, v(64.0, 76.0), 8.0, 0.4, 2.74, 2.0));
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.9), |p| {
        segment(p, v(27.0, 40.0), v(37.0, 28.0), 4.0)
    });
    c.into_image()
}

/// A helium balloon around a critter's bubble, its middle in the middle of a
/// square twice as wide, with a string below.
fn balloon_picture() -> Image {
    let mut c = Canvas::new(256, 256);
    let o = v(128.0, 128.0);
    let string = |p: Vec2| {
        let x = 128.0 + ((p.y - 190.0) * 0.12).sin() * 6.0;
        (p.x - x).abs().max((p.y - 216.0).abs() - 34.0) - 2.0
    };
    c.fill(Color::WHITE, string);
    // The knot.
    c.fill(BALLOON_DARK, |p| {
        segment(p, v(120.0, 192.0), v(136.0, 192.0), 5.0)
    });
    c.fill(BALLOON, |p| circle(p, o, 61.0));
    c.fill(BALLOON_DARK, |p| circle(p, o, 60.0).abs() - 3.0);
    c.into_image()
}

/// A mushroom facing up, its cap in the middle of a 120-unit square.
fn spring_picture() -> Image {
    let mut c = Canvas::new(240, 240);
    let o = v(120.0, 120.0);
    let (half, r) = (Trampoline::HALF * 2.0, Trampoline::R * 2.0);
    c.fill(CAP_DARK, |p| {
        segment(p, o + v(0.0, 20.0), v(120.0, 236.0), 15.0)
    });
    c.fill(STEM, |p| {
        segment(p, o + v(0.0, 20.0), v(120.0, 236.0), 12.0)
    });
    let cap = |p: Vec2| segment(p, o - v(half, 0.0), o + v(half, 0.0), r);
    c.fill(CAP_DARK, cap);
    c.fill(CAP, |p| cap(p) + 4.0);
    for (x, y, r) in [
        (-52.0, 2.0, 9.0),
        (-18.0, -6.0, 11.0),
        (22.0, 4.0, 10.0),
        (56.0, -5.0, 8.0),
    ] {
        c.fill(Color::WHITE, |p| circle(p, o + v(x, y), r));
    }
    c.into_image()
}

fn boulder_picture() -> Image {
    let mut c = Canvas::new(128, 128);
    let o = v(64.0, 64.0);
    c.fill(ROCK_EDGE, |p| circle(p, o, 63.0));
    c.fill(BOULDER, |p| circle(p, o, 57.0));
    let dent = Color::srgb(0.52, 0.47, 0.5);
    for (a, d, r) in [
        (0.4, 44.0, 7.0),
        (1.7, 42.0, 9.0),
        (2.9, 46.0, 6.0),
        (4.0, 40.0, 10.0),
        (5.3, 45.0, 7.0),
    ] {
        c.fill(dent, |p| circle(p, o + Vec2::from_angle(a) * d, r));
    }
    c.into_image()
}

fn boulder_face(awake: bool) -> Image {
    let mut c = Canvas::new(128, 128);
    for x in [44.0, 84.0] {
        if awake {
            c.fill(Color::WHITE, |p| circle(p, v(x, 56.0), 13.0));
            c.fill(INK, |p| circle(p, v(x, 58.0), 6.0));
        } else {
            c.fill(INK, |p| arc(p, v(x, 52.0), 11.0, 0.3, 2.84, 3.0));
        }
    }
    if awake {
        c.fill(INK, |p| circle(p, v(64.0, 86.0), 8.0));
    } else {
        c.fill(INK, |p| segment(p, v(56.0, 84.0), v(72.0, 84.0), 3.0));
    }
    c.into_image()
}

fn snore_picture() -> Image {
    let mut c = Canvas::new(64, 64);
    let o = v(32.0, 32.0);
    c.fill(Color::srgba(0.8, 0.94, 1.0, 0.6), |p| circle(p, o, 30.0));
    c.fill(Color::WHITE, |p| circle(p, o, 28.0).abs() - 2.0);
    c.into_image()
}

/// Cracked rock lying flat, `long` units between its round ends.
fn cracked_picture(long: f32, r: f32) -> Image {
    let (w, h) = ((long + 2.0 * r) * 2.0, 4.0 * r);
    let mut c = Canvas::new(w as usize, h as usize);
    let (a, b) = (v(2.0 * r, h / 2.0), v(w - 2.0 * r, h / 2.0));
    c.fill(ROCK_EDGE, |p| capsule(p, a, b, 2.0 * r));
    c.fill(ROCK_LIGHT, |p| capsule(p, a, b, 2.0 * r - 4.0));
    // A zigzag along the middle, with a crack off to the edge at each turn.
    let steps = (long / 14.0).ceil().max(2.0) as usize;
    let at = |i: usize| {
        let side = if i.is_multiple_of(2) { 0.32 } else { -0.32 };
        a.lerp(b, i as f32 / steps as f32) + v(0.0, side * r * 2.0)
    };
    for i in 0..steps {
        c.fill(INK, |p| segment(p, at(i), at(i + 1), 2.2));
    }
    for i in 0..=steps {
        let from = at(i);
        let out = v(6.0, (from.y - h / 2.0).signum() * r * 1.2);
        c.fill(INK, |p| segment(p, from, from + out, 1.6));
    }
    c.into_image()
}

/// A little picture of a level, for the menu.
fn level_picture(level: &Level) -> Image {
    const SCALE: f32 = 4.0;
    let mut c = Canvas::new((WORLD.x / SCALE) as usize, (WORLD.y / SCALE) as usize);
    let world = |p: Vec2| Vec2::new(p.x * SCALE, WORLD.y - p.y * SCALE);
    let ground = level.ground();
    let back = level::backdrop();
    let grid = |g: &Grid, p: Vec2| (0.5 - g.sample(world(p))) * RAMP / SCALE;
    c.fill(SKY, |_| -1.0);
    c.fill(HOLLOW, |p| grid(&back, p));
    c.fill(SAND, |p| grid(&ground.sand, p));
    for t in level.trampolines {
        let (a, b, r) = t.cap();
        let foot = t.at - t.facing() * 60.0;
        c.fill(STEM, |p| capsule(world(p), t.at, foot, 9.0) / SCALE);
        c.fill(CAP, |p| capsule(world(p), a, b, r + 5.0) / SCALE);
    }
    c.fill(ROCK, |p| grid(&ground.rock, p));
    for &(a, b, r) in level.cracked {
        c.fill(ROCK_LIGHT, |p| capsule(world(p), a, b, r) / SCALE);
        for k in 1..5 {
            let m = a.lerp(b, k as f32 / 5.0);
            let d = Vec2::new(6.0, r);
            c.fill(INK, |p| capsule(world(p), m - d, m + d, 2.5) / SCALE);
        }
    }
    let mut ball = |at: Vec2, r: f32, color: Color, eyes: bool| {
        c.fill(color, |p| (world(p).distance(at) - r) / SCALE);
        for x in [-0.35, 0.35] {
            let eye = at + Vec2::new(x, 0.15) * r;
            let size = if eyes { 0.3 } else { 0.14 };
            c.fill(if eyes { Color::WHITE } else { INK }, |p| {
                (world(p).distance(eye) - r * size) / SCALE
            });
            if eyes {
                c.fill(INK, |p| (world(p).distance(eye) - r * 0.16) / SCALE);
            }
        }
    };
    for &b in level.boulders {
        ball(b, BOULDER_R, BOULDER, false);
    }
    for (i, &at) in level.critters.iter().enumerate() {
        if level.balloons.contains(&i) {
            ball(at, CRITTER_R + 20.0, BALLOON, false);
        }
        ball(at, CRITTER_R + 6.0, CRITTER, true);
    }
    ball(level.start, HUNGRY_R + 12.0, BLOB, true);
    c.into_image()
}

/// A frame around a level's picture, white so it can be tinted.
fn frame_picture() -> Image {
    let size = TILE + FRAME * 2.0;
    let mut c = Canvas::new(size.x as usize, size.y as usize);
    let o = size / 2.0;
    c.fill(Color::WHITE, |p| {
        rbox(p, o, size / 2.0, 20.0).max(-rbox(p, o, TILE / 2.0, 14.0))
    });
    c.into_image()
}

fn dot_picture() -> Image {
    let mut c = Canvas::new(48, 48);
    c.fill(Color::WHITE, |p| circle(p, v(24.0, 24.0), 23.0));
    c.into_image()
}

fn tick_picture() -> Image {
    let mut c = Canvas::new(128, 128);
    let o = v(64.0, 64.0);
    c.fill(Color::WHITE, |p| circle(p, o, 63.0));
    c.fill(GO, |p| circle(p, o, 55.0));
    c.fill(Color::WHITE, |p| {
        segment(p, v(38.0, 66.0), v(56.0, 84.0), 7.0).min(segment(
            p,
            v(56.0, 84.0),
            v(90.0, 46.0),
            7.0,
        ))
    });
    c.into_image()
}

/// A round button with an empty face.
fn button_canvas(color: Color) -> Canvas {
    let mut c = Canvas::new(192, 192);
    let o = v(96.0, 96.0);
    c.fill(Color::WHITE, |p| circle(p, o, 94.0));
    c.fill(color, |p| circle(p, o, 84.0));
    c
}

/// Four little pictures: back to the menu.
fn home_picture() -> Image {
    let mut c = button_canvas(BUTTON);
    for (x, y) in [(70.0, 72.0), (122.0, 72.0), (70.0, 120.0), (122.0, 120.0)] {
        c.fill(Color::WHITE, |p| rbox(p, v(x, y), v(21.0, 18.0), 6.0));
    }
    c.into_image()
}

/// On to the next level.
fn next_picture(color: Color) -> Image {
    let mut c = button_canvas(color);
    c.arrow(Color::WHITE, v(46.0, 96.0), v(152.0, 96.0), 24.0, 56.0);
    c.into_image()
}

/// A round button with a "go round again" arrow.
fn again_picture(color: Color) -> Image {
    let mut c = button_canvas(color);
    c.arc_arrow(Color::WHITE, v(96.0, 96.0), 42.0, -2.6, 1.9, 9.0, 44.0);
    c.into_image()
}

/// A pointing hand; its fingertip is at the top of the picture.
fn hand_picture() -> Image {
    let mut c = Canvas::new(128, 160);
    let parts = |p: Vec2, grow: f32| {
        [
            segment(p, v(50.0, 20.0), v(50.0, 90.0), 12.0),
            segment(p, v(72.0, 74.0), v(72.0, 95.0), 12.0),
            segment(p, v(93.0, 82.0), v(93.0, 100.0), 11.0),
            segment(p, v(22.0, 88.0), v(42.0, 118.0), 11.0),
            rbox(p, v(70.0, 116.0), v(34.0, 32.0), 18.0),
        ]
        .into_iter()
        .fold(f32::MAX, f32::min)
            - grow
    };
    c.fill(INK, |p| parts(p, 5.0));
    c.fill(Color::WHITE, |p| parts(p, 0.0));
    for (x, y) in [(61.0, 78.0), (83.0, 86.0)] {
        c.fill(INK, |p| segment(p, v(x, y), v(x, y + 20.0), 1.5));
    }
    c.into_image()
}

pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    game: Res<Game>,
    session: Res<Session>,
) {
    commands.spawn((
        Camera2d,
        // The whole world always shows, whatever the window's shape.
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: WORLD.x,
                min_height: WORLD.y,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_translation((WORLD / 2.0).extend(0.0)),
    ));

    let mut wobble = |paint: fn(f32) -> Image, size: f32| {
        let frames: Vec<_> = (0..WOBBLES)
            .map(|i| images.add(paint(i as f32 / WOBBLES as f32 * std::f32::consts::TAU)))
            .collect();
        let sprite = Sprite {
            image: frames[0].clone(),
            custom_size: Some(Vec2::splat(size)),
            ..default()
        };
        (Wobble(frames, 0), sprite)
    };
    // The painted circles are a bit smaller than their pictures.
    let critter = wobble(critter_picture, CRITTER_R * 2.4);
    // One unit in radius: the blob is scaled up to its size as it grows.
    let (skin_wobble, skin) = wobble(skin_picture, 128.0 / 58.0);
    let mut picture = |image: Image, size: Vec2| Sprite {
        image: images.add(image),
        custom_size: Some(size),
        ..default()
    };
    let middle = |z: f32| Transform::from_translation((WORLD / 2.0).extend(z));

    commands.spawn((
        picture(grid_picture(&level::backdrop(), HOLLOW, HOLLOW), WORLD),
        middle(0.0),
    ));
    let sand = picture(grid_picture(&game.ground.sand, SAND, SAND_EDGE), WORLD);
    commands.spawn((SandPicture(sand.image.clone()), sand, middle(1.0)));
    // Rock goes on past the world on a window of another shape. It overlaps
    // the world's edge a little, so no gap shows when the rock shakes.
    const FAR: f32 = 3000.0;
    const LAP: f32 = 7.0;
    let (w, h) = (WORLD.x, WORLD.y);
    for (min, max) in [
        (Vec2::new(-FAR, -FAR), Vec2::new(LAP, FAR)),
        (Vec2::new(w - LAP, -FAR), Vec2::new(w + FAR, FAR)),
        (Vec2::new(0.0, -FAR), Vec2::new(w, LAP)),
        // The walls, carried on up above the world.
        (Vec2::new(0.0, h), Vec2::new(level::WALL, FAR)),
        (Vec2::new(w - level::WALL, h), Vec2::new(w, FAR)),
    ] {
        commands.spawn((
            Sprite::from_color(ROCK, max - min),
            Transform::from_translation(((min + max) / 2.0).extend(2.5)),
        ));
    }

    let size = Vec2::splat(2.0);
    let faces = [Face::Happy, Face::Open, Face::Hmm, Face::Mighty]
        .map(|f| (f, picture(face_picture(f), size)));
    commands
        .spawn((
            Blob,
            Transform::from_translation(game.blob.pos.extend(4.0)).with_scale(Vec3::new(
                game.blob.r,
                game.blob.r,
                1.0,
            )),
            Visibility::default(),
        ))
        .with_children(|blob| {
            blob.spawn((Skin, skin_wobble, skin));
            for (face, sprite) in faces {
                blob.spawn((face, sprite, Transform::from_xyz(0.0, 0.0, 0.1)));
            }
        });

    for (button, (at, r), image, z) in [
        (Button::Home, HOME, home_picture(), 6.0),
        (Button::Restart, RESTART, again_picture(BUTTON), 6.0),
        (Button::Again, AGAIN, again_picture(GOLD), 25.0),
        (Button::Next, NEXT, next_picture(GO), 25.0),
    ] {
        commands.spawn((
            button,
            picture(image, Vec2::splat(r * 2.0)),
            Transform::from_translation(at.extend(z)),
        ));
    }
    commands.spawn((
        Hand,
        picture(hand_picture(), Vec2::new(72.0, 90.0)),
        Transform::from_xyz(0.0, 0.0, 7.0),
        Visibility::Hidden,
    ));

    let round = Vec2::splat(BOULDER_R * 2.0);
    let art = Art {
        critter,
        balloon: picture(balloon_picture(), Vec2::splat(CRITTER_R * 5.0)),
        spring: picture(spring_picture(), Vec2::splat(120.0)),
        boulder: picture(boulder_picture(), round),
        asleep: picture(boulder_face(false), round),
        awake: picture(boulder_face(true), round),
        snore: picture(snore_picture(), Vec2::splat(18.0)),
    };
    commands.insert_resource(art);

    let frame = picture(frame_picture(), TILE + FRAME * 2.0);
    let tick = picture(tick_picture(), Vec2::splat(50.0));
    let turn = picture(next_picture(BUTTON), Vec2::splat(ON.1 * 2.0));
    let dot = picture(dot_picture(), Vec2::splat(16.0));
    let leave = picture(kit::site::button_picture(), Vec2::splat(LEAVE.1 * 2.0));
    commands
        .spawn((
            Menu,
            Sprite::from_color(SKY, Vec2::splat(2.0 * FAR)),
            middle(MENU_Z),
        ))
        .with_children(|menu| {
            if session.can_leave {
                menu.spawn((
                    leave,
                    Transform::from_translation((LEAVE.0 - WORLD / 2.0).extend(0.1)),
                ));
            }
            for (on, (at, _)) in [(false, BACK), (true, ON)] {
                let sprite = Sprite {
                    flip_x: !on,
                    ..turn.clone()
                };
                let at = Transform::from_translation((at - WORLD / 2.0).extend(0.1));
                menu.spawn((Turn(on), sprite, at));
            }
            for i in 0..PAGES {
                let x = (i as f32 - (PAGES - 1) as f32 / 2.0) * 30.0;
                let at = Transform::from_xyz(x, 22.0 - WORLD.y / 2.0, 0.1);
                menu.spawn((Dot(i), dot.clone(), at));
            }
            for i in 0..LEVELS.len() {
                menu.spawn((
                    Tile(i),
                    Sprite::from_color(SAND, TILE),
                    Transform::from_translation((tile_at(i) - WORLD / 2.0).extend(0.1)),
                ))
                .with_children(|t| {
                    t.spawn((Frame(i), frame.clone(), Transform::from_xyz(0.0, 0.0, 0.1)));
                    t.spawn((
                        Tick(i),
                        tick.clone(),
                        Transform::from_translation((TILE / 2.0 - 8.0).extend(0.2)),
                    ));
                });
            }
        });
}

/// When the level changes, clear away the last one's pictures and put up the
/// new one's. (Starting a level again changes nothing here.)
pub fn show_level(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    session: Res<Session>,
    game: Res<Game>,
    art: Res<Art>,
    old: Query<Entity, With<LevelPicture>>,
    mut shown: Local<Option<usize>>,
) {
    if *shown == Some(session.index) {
        return;
    }
    *shown = Some(session.index);
    for e in &old {
        commands.entity(e).despawn();
    }
    let mut picture = |image: Image, size: Vec2| Sprite {
        image: images.add(image),
        custom_size: Some(size),
        ..default()
    };
    let at = |p: Vec2, z: f32| Transform::from_translation(p.extend(z));
    commands.spawn((
        LevelPicture,
        Rock,
        picture(grid_picture(&game.ground.rock, ROCK, ROCK_EDGE), WORLD),
        at(WORLD / 2.0, 2.0),
    ));
    for (i, &c) in game.level.critters.iter().enumerate() {
        let (Wobble(frames, _), sprite) = &art.critter;
        commands.spawn((
            LevelPicture,
            Critter(i),
            Wobble(frames.clone(), i * 11),
            sprite.clone(),
            at(c, 3.0),
        ));
        if game.level.balloons.contains(&i) {
            commands.spawn((
                LevelPicture,
                Balloon(Some(i)),
                art.balloon.clone(),
                at(c, 2.9),
            ));
        }
    }
    commands.spawn((
        LevelPicture,
        Balloon(None),
        art.balloon.clone(),
        at(game.blob.pos, 2.95),
    ));
    for (i, &(a, b, r)) in game.level.cracked.iter().enumerate() {
        let long = a.distance(b);
        commands.spawn((
            LevelPicture,
            Cracked(i),
            picture(cracked_picture(long, r), Vec2::new(long + 2.0 * r, 2.0 * r)),
            at((a + b) / 2.0, 2.1).with_rotation(Quat::from_rotation_z((b - a).to_angle())),
        ));
    }
    for t in game.level.trampolines {
        commands.spawn((
            LevelPicture,
            Spring,
            art.spring.clone(),
            // Behind the rock, which hides the foot of its stem.
            at(t.at, 1.5).with_rotation(Quat::from_rotation_arc_2d(Vec2::Y, t.facing())),
        ));
    }
    for (i, &p) in game.level.boulders.iter().enumerate() {
        commands
            .spawn((LevelPicture, Boulder(i), at(p, 2.8), Visibility::default()))
            .with_children(|b| {
                b.spawn((BoulderSkin(i), art.boulder.clone()));
                let front = Transform::from_xyz(0.0, 0.0, 0.05);
                b.spawn((BoulderFace::Asleep(i), art.asleep.clone(), front));
                b.spawn((BoulderFace::Awake(i), art.awake.clone(), front));
                b.spawn((
                    Snore(i),
                    art.snore.clone(),
                    Transform::from_xyz(13.0, -13.0, 0.1),
                ));
            });
    }
}

/// Visible or not, without a change if it was already.
fn show(shown: &mut Mut<Visibility>, yes: bool) {
    shown.set_if_neq(if yes {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

/// Cracked rock goes when it's smashed, and shivers when the blob is big
/// enough to do it.
pub fn draw_cracked(
    time: Res<Time>,
    mood: Res<Mood>,
    game: Res<Game>,
    mut rocks: Query<(&Cracked, &mut Transform, &mut Visibility)>,
) {
    for (c, mut at, mut shown) in &mut rocks {
        let ((a, b, _), whole) = game.ground.cracked[c.0];
        show(&mut shown, whole);
        let mut shift = (mood.rock * 25.0).sin() * 5.0 * mood.rock;
        if game.is_strong() {
            shift += (time.elapsed_secs() * 40.0).sin() * 1.5;
        }
        at.translation.x = (a.x + b.x) / 2.0 + shift;
    }
}

/// Trampolines squash and stretch when something bounces.
pub fn draw_trampolines(
    time: Res<Time>,
    mut mood: ResMut<Mood>,
    mut springs: Query<&mut Transform, With<Spring>>,
) {
    mood.boing = (mood.boing - time.delta_secs() * 1.8).max(0.0);
    let squash = (mood.boing * 22.0).sin() * 0.25 * mood.boing;
    for mut at in &mut springs {
        at.scale = Vec3::new(1.0 + squash, 1.0 - squash, 1.0);
    }
}

pub fn draw_boulders(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut boulders: Query<(&Boulder, &mut Transform), Without<BoulderSkin>>,
    mut skins: Query<(&BoulderSkin, &mut Transform)>,
    mut faces: Query<(&BoulderFace, &mut Visibility), Without<Snore>>,
    mut snores: Query<
        (&Snore, &mut Transform, &mut Visibility),
        (Without<Boulder>, Without<BoulderSkin>),
    >,
) {
    // Slow breaths.
    let breath = (time.elapsed_secs() * 2.2).sin();
    for (b, mut at) in &mut boulders {
        let ball = &game.boulders[b.0];
        let pos = ball.last_pos.lerp(ball.body.pos, fixed.overstep_fraction());
        at.translation = pos.extend(at.translation.z);
        let puff = if ball.is_awake() { 0.0 } else { breath * 0.02 };
        at.scale = Vec3::new(1.0 - puff, 1.0 + puff, 1.0);
    }
    for (s, mut at) in &mut skins {
        // Turned by how far it has gone sideways, as if rolling.
        let gone = game.boulders[s.0].body.pos.x - game.level.boulders[s.0].x;
        at.rotation = Quat::from_rotation_z(-gone / BOULDER_R);
    }
    for (face, mut shown) in &mut faces {
        let yes = match face {
            BoulderFace::Asleep(i) => !game.boulders[*i].is_awake(),
            BoulderFace::Awake(i) => game.boulders[*i].is_awake(),
        };
        show(&mut shown, yes);
    }
    for (s, mut at, mut shown) in &mut snores {
        show(&mut shown, !game.boulders[s.0].is_awake());
        at.scale = Vec3::splat(0.65 + 0.35 * breath);
    }
}

/// Paint the menu's pictures of the levels, one a frame and only for the page
/// that's open, so the game isn't slow to start.
pub fn paint_tiles(
    mut images: ResMut<Assets<Image>>,
    session: Res<Session>,
    mut tiles: Query<(&Tile, &mut Sprite)>,
    mut painted: Local<Vec<usize>>,
) {
    if !session.menu {
        return;
    }
    let next = tiles
        .iter_mut()
        .filter(|(t, _)| page_of(t.0) == session.page && !painted.contains(&t.0))
        .min_by_key(|(t, _)| t.0);
    if let Some((t, mut sprite)) = next {
        sprite.image = images.add(level_picture(&LEVELS[t.0]));
        sprite.color = Color::WHITE;
        painted.push(t.0);
    }
}

/// The menu: finished levels have a gold frame and a tick, and the next one
/// to play beats, or the arrow towards its page does.
pub fn draw_menu(
    time: Res<Time>,
    session: Res<Session>,
    mut menu: Single<&mut Visibility, (With<Menu>, Without<Tick>)>,
    mut tiles: Query<(&Tile, &mut Transform, &mut Visibility), Without<Menu>>,
    mut frames: Query<(&Frame, &mut Sprite)>,
    mut ticks: Query<(&Tick, &mut Visibility), (Without<Menu>, Without<Tile>)>,
    mut turns: Query<
        (&Turn, &mut Transform, &mut Visibility),
        (Without<Menu>, Without<Tile>, Without<Tick>),
    >,
    mut dots: Query<
        (&Dot, &mut Sprite, &mut Transform),
        (Without<Frame>, Without<Tile>, Without<Turn>),
    >,
) {
    show(&mut menu, session.menu);
    if !session.menu {
        return;
    }
    let beat = (time.elapsed_secs() * 5.0).sin();
    let next = session.next_up();
    for (t, mut at, mut shown) in &mut tiles {
        show(&mut shown, page_of(t.0) == session.page);
        let next = next == Some(t.0);
        at.scale = Vec3::splat(if next { 1.02 + 0.025 * beat } else { 1.0 });
    }
    for (f, mut sprite) in &mut frames {
        sprite.color = if session.is_done(f.0) {
            GOLD
        } else {
            Color::WHITE
        };
    }
    for (t, mut shown) in &mut ticks {
        show(&mut shown, session.is_done(t.0));
    }
    let next_page = next.map_or(session.page, page_of);
    for (Turn(on), mut at, mut shown) in &mut turns {
        let (to, towards) = if *on {
            (session.page_on(), next_page > session.page)
        } else {
            (session.page_back(), next_page < session.page)
        };
        show(&mut shown, to.is_some());
        at.scale = Vec3::splat(if towards { 1.0 + 0.07 * beat } else { 0.9 });
    }
    for (d, mut sprite, mut at) in &mut dots {
        let here = d.0 == session.page;
        sprite.color = if here { BUTTON } else { Color::WHITE };
        at.scale = Vec3::splat(if here { 1.3 } else { 1.0 });
    }
}

pub fn draw_sand(
    mut game: ResMut<Game>,
    sand: Single<&SandPicture>,
    mut images: ResMut<Assets<Image>>,
) {
    if !game.ground.is_dirty() {
        return;
    }
    if let Some(area) = game.ground.take_dirty()
        && let Some(mut image) = images.get_mut(&sand.0)
        && let Some(data) = image.data.as_mut()
    {
        paint_grid(data, &game.ground.sand, SAND, SAND_EDGE, area);
    }
}

pub fn draw_blob(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut mood: ResMut<Mood>,
    mut blob: Single<&mut Transform, (With<Blob>, Without<Skin>)>,
    mut skin: Single<&mut Transform, With<Skin>>,
    mut faces: Query<(&Face, &mut Visibility)>,
) {
    let pos = game.last_pos.lerp(game.blob.pos, fixed.overstep_fraction());
    mood.roll -= (pos.x - blob.translation.x) / game.blob.r;
    blob.translation = pos.extend(4.0);
    skin.rotation = Quat::from_rotation_z(mood.roll);

    // A happy squash and stretch after eating, and a dance after winning.
    mood.chomp = (mood.chomp - time.delta_secs() * 2.0).max(0.0);
    let t = time.elapsed_secs();
    let mut squash = (mood.chomp * 18.0).sin() * 0.22 * mood.chomp;
    if game.phase == Phase::Complete {
        squash += (t * 9.0).sin() * 0.08;
    }
    blob.scale = Vec3::new(1.0 + squash, 1.0 - squash, 1.0);
    blob.scale *= Vec3::new(game.blob.r, game.blob.r, 1.0);

    let near = game.left().any(|c| c.distance(pos) < 110.0);
    let now = if near {
        Face::Open
    } else if game.stuck() {
        Face::Hmm
    } else if game.is_strong() && game.ground.cracked.iter().any(|c| c.1) {
        Face::Mighty
    } else {
        Face::Happy
    };
    for (face, mut shown) in &mut faces {
        show(&mut shown, *face == now);
    }
}

pub fn draw_wobbles(time: Res<Time>, mut wobbly: Query<(&Wobble, &mut Sprite)>) {
    let now = (time.elapsed_secs() * WOBBLES_PER_SECOND) as usize;
    for (Wobble(frames, start), mut sprite) in &mut wobbly {
        let frame = &frames[(now + start) % frames.len()];
        if sprite.image != *frame {
            sprite.image = frame.clone();
        }
    }
}

/// Each balloon goes with its critter, until it pops or is eaten. Then the
/// blob has it for a while, and it shivers when it's about to pop.
pub fn draw_balloons(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut balloons: Query<(&Balloon, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    for (b, mut at, mut shown) in &mut balloons {
        let (body, last_pos, there) = match b.0 {
            Some(i) => {
                let c = &game.critters[i];
                (&c.body, c.last_pos, !game.eaten[i])
            }
            None => (&game.blob, game.last_pos, true),
        };
        show(&mut shown, there && body.floating);
        let pos = last_pos.lerp(body.pos, fixed.overstep_fraction());
        at.translation = pos.extend(at.translation.z);
        at.rotation = Quat::from_rotation_z((t * 1.6).sin() * 0.1);
        let mut size = body.r / CRITTER_R;
        if b.0.is_none() && game.lift_left() < 0.25 {
            size *= 1.0 + 0.07 * (t * 40.0).sin();
        }
        at.scale = Vec3::new(size, size, 1.0);
    }
}

pub fn draw_critters(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut critters: Query<(&Critter, &mut Transform, &mut Visibility)>,
) {
    for (c, mut at, mut shown) in &mut critters {
        show(&mut shown, !game.eaten[c.0]);
        let t = time.elapsed_secs() * 2.5 + c.0 as f32 * 2.0;
        let critter = &game.critters[c.0];
        let pos = critter
            .last_pos
            .lerp(critter.body.pos, fixed.overstep_fraction());
        at.translation = pos.extend(at.translation.z);
        at.rotation = Quat::from_rotation_z((t * 0.7).sin() * 0.12);
    }
}

/// Rock shakes when it's rubbed: it felt that, but it isn't going anywhere.
pub fn draw_rock(
    time: Res<Time>,
    mut mood: ResMut<Mood>,
    mut rock: Single<&mut Transform, With<Rock>>,
) {
    mood.rock = (mood.rock - time.delta_secs() * 3.0).max(0.0);
    rock.translation.x = WORLD.x / 2.0 + (mood.rock * 25.0).sin() * 5.0 * mood.rock;
}

pub fn draw_buttons(
    time: Res<Time>,
    game: Res<Game>,
    mut buttons: Query<(&Button, &mut Transform, &mut Visibility)>,
) {
    let beat = (time.elapsed_secs() * 6.0).sin();
    for (button, mut at, mut shown) in &mut buttons {
        let (show, scale) = match button {
            Button::Restart if game.stuck() => (true, 1.1 + 0.15 * beat),
            Button::Home | Button::Restart => (true, 1.0),
            Button::Again => (game.phase == Phase::Complete, 1.0),
            Button::Next => (game.phase == Phase::Complete, 1.0 + 0.05 * beat),
        };
        at.scale = Vec3::splat(scale);
        self::show(&mut shown, show);
    }
}

/// Until the player rubs some sand or pops a balloon, a hand shows how.
pub fn draw_hint(
    time: Res<Time>,
    game: Res<Game>,
    hand: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<Hand>>,
) {
    let (mut at, mut sprite, mut shown) = hand.into_inner();
    if game.dug {
        shown.set_if_neq(Visibility::Hidden);
        return;
    }
    shown.set_if_neq(Visibility::Inherited);
    // Slide along, then fade out and start over.
    let t = (time.elapsed_secs() / 2.2).fract();
    let slide = (t / 0.75).min(1.0);
    let (a, b) = game.level.hint;
    let tip = a.lerp(b, slide * slide * (3.0 - 2.0 * slide));
    // A hint that goes nowhere is a tap: down and up again.
    let lift = if a == b {
        (slide * std::f32::consts::PI).sin().mul_add(-34.0, 34.0)
    } else {
        0.0
    };
    // From the picture's middle to its fingertip.
    at.translation = (tip + Vec2::new(8.0 + lift, -40.0 - lift)).extend(7.0);
    let alpha = (t / 0.1).min((1.0 - t) / 0.15).clamp(0.0, 1.0);
    sprite.color = Color::WHITE.with_alpha(alpha);
}
