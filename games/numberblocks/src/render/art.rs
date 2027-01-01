//! The look of the game, "Toy Meadow": glossy blocks, rounded shapes, grass
//! that hangs over the edges. Every picture is painted once at startup with
//! `kit::paint`, under an id that never changes, so anything that draws can
//! use it without being handed a resource: `pic(Paint::Star, size)`,
//! `block(value, i, size)`, `rounded(color, size, radius)`.
//!
//! Pictures that come in many colours are painted white (or in greys, for
//! shading) and tinted by the sprite's colour.

use std::marker::PhantomData;

use bevy::asset::uuid::Uuid;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use kit::paint::*;

use super::colors::{INK, WHITE, block_style, darker, lighter, rgb};
use crate::physics::TILE;

/// Painted pixels for each world pixel, so pictures stay sharp on a
/// high-density screen.
const K: f32 = 3.0;
/// A tile, in painted pixels.
const T: f32 = TILE * K;

/// A picture that isn't a block (see `block`) or a stretchy shape (see
/// `rounded`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paint {
    /// A white disc.
    Dot,
    /// A white glow, fading out from the middle.
    Glow,
    Eye,
    Pupil,
    /// An eye squeezed shut with joy.
    HappyEye,
    /// An eye shut, asleep.
    ShutEye,
    Smile,
    Grin,
    Frown,
    Gasp,
    Cheek,
    /// Three spikes, a tile wide.
    Spikes,
    /// The waves on top of lava: two tiles of them, to slide along.
    Waves,
    /// A star with four thin points, white.
    Twinkle,
    /// A flag's cloth, white.
    Cloth,
    /// An arrow head pointing up, white.
    Chevron,
    Star,
    Flower(u8),
    /// Stones in the ground, see-through.
    Pebbles(u8),
    /// A tile of ground, white, with the corners in the bits rounded off:
    /// 1 top-left, 2 top-right, 4 bottom-right, 8 bottom-left.
    Ground(u8),
    /// Grass over the top of a tile, in greys. Bit 1: it ends on the left,
    /// bit 2: on the right.
    Grass(u8),
    /// Rocket Ten's nose, and its left fin.
    Nose,
    Fin,
    Flame,
    /// Bands and craters for a planet, see-through.
    PlanetSkin,
    Asteroid,
}

/// Flowers, and arrangements of pebbles.
pub const FLOWERS: u8 = 3;
pub const PEBBLES: u8 = 8;
/// How far a grass picture reaches past each side of its tile, and its
/// height, in world px.
pub const GRASS_SPILL: f32 = 4.0;
pub const GRASS_H: f32 = 18.0;
/// Waves are this tall, in world px.
pub const WAVE_H: f32 = 9.0;
/// The grey most of the grass picture is painted in; the lit edge is white.
const GRASS_GREY: f32 = 0.9;

impl Paint {
    fn id(self) -> u128 {
        let (kind, n) = match self {
            Paint::Dot => (1, 0),
            Paint::Glow => (2, 0),
            Paint::Eye => (3, 0),
            Paint::Pupil => (4, 0),
            Paint::HappyEye => (5, 0),
            Paint::ShutEye => (6, 0),
            Paint::Smile => (7, 0),
            Paint::Grin => (8, 0),
            Paint::Frown => (9, 0),
            Paint::Gasp => (10, 0),
            Paint::Spikes => (11, 0),
            Paint::Waves => (12, 0),
            Paint::Cloth => (13, 0),
            Paint::Chevron => (14, 0),
            Paint::Star => (15, 0),
            Paint::Flower(n) => (16, n),
            Paint::Pebbles(n) => (17, n),
            Paint::Ground(n) => (18, n),
            Paint::Grass(n) => (19, n),
            Paint::Nose => (20, 0),
            Paint::Fin => (21, 0),
            Paint::Flame => (22, 0),
            Paint::PlanetSkin => (23, 0),
            Paint::Asteroid => (24, 0),
            Paint::Cheek => (25, 0),
            Paint::Twinkle => (26, 0),
        };
        kind << 8 | n as u128
    }

    fn all() -> Vec<Paint> {
        let mut all = vec![
            Paint::Dot,
            Paint::Glow,
            Paint::Eye,
            Paint::Pupil,
            Paint::HappyEye,
            Paint::ShutEye,
            Paint::Smile,
            Paint::Grin,
            Paint::Frown,
            Paint::Gasp,
            Paint::Cheek,
            Paint::Twinkle,
            Paint::Spikes,
            Paint::Waves,
            Paint::Cloth,
            Paint::Chevron,
            Paint::Star,
            Paint::Nose,
            Paint::Fin,
            Paint::Flame,
            Paint::PlanetSkin,
            Paint::Asteroid,
        ];
        all.extend((0..FLOWERS).map(Paint::Flower));
        all.extend((0..PEBBLES).map(Paint::Pebbles));
        all.extend((0..16).map(Paint::Ground));
        all.extend((0..4).map(Paint::Grass));
        all
    }
}

/// The start of every id here ("number blocks art").
const ART: u128 = 0x6e62_6172_7400_0000_0000_0000_0000_0000;
const BLOCKS: u128 = ART | 1 << 72;
const ROUND: u128 = ART | 2 << 72;

fn handle(id: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(id), PhantomData)
}

/// A picture, `size` world px big.
pub fn pic(p: Paint, size: Vec2) -> Sprite {
    Sprite {
        image: handle(ART | p.id()),
        custom_size: Some(size),
        ..default()
    }
}

/// A picture painted white, in `color`.
pub fn tinted(p: Paint, size: Vec2, color: Color) -> Sprite {
    Sprite {
        color,
        ..pic(p, size)
    }
}

/// Radius of the corners in the picture `rounded` stretches, its size, and
/// how much of each side is corner.
const ROUND_R: f32 = 32.0;
const ROUND_SIZE: f32 = 72.0;
const ROUND_BORDER: f32 = 34.0;

/// A rectangle with rounded corners.
pub fn rounded(color: Color, size: Vec2, radius: f32) -> Sprite {
    // Corners can't be bigger than the picture shrunk to fit.
    let scale = (radius / ROUND_R).min(size.min_element() / ROUND_SIZE);
    Sprite {
        image: handle(ROUND),
        color,
        custom_size: Some(size),
        image_mode: SpriteImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(ROUND_BORDER),
            max_corner_scale: scale,
            ..default()
        }),
        ..default()
    }
}

/// A block's id comes from its colours, so numbers share pictures.
fn block_id((fill, border): (Color, Color)) -> u128 {
    let bits = |c: Color| {
        let [r, g, b, _] = c.to_srgba().to_u8_array();
        (r as u128) << 16 | (g as u128) << 8 | b as u128
    };
    BLOCKS | bits(fill) << 24 | bits(border)
}

/// Block `i` of a piece worth `value`, `size` world px across.
pub fn block(value: u32, i: u32, size: f32) -> Sprite {
    Sprite {
        image: handle(block_id(block_style(value, i))),
        custom_size: Some(Vec2::splat(size)),
        ..default()
    }
}

/// A number on a round white badge (wider for long numbers), which shows
/// against anything.
pub fn badge(c: &mut ChildSpawnerCommands, n: u32, at: Vec2, z: f32) {
    const H: f32 = 24.0;
    let text = n.to_string();
    let size = Vec2::new(H.max(text.len() as f32 * 10.5 + 9.0), H);
    c.spawn((
        rounded(INK, size, H / 2.0),
        Transform::from_translation(at.extend(z)),
        children![
            (
                rounded(WHITE, size - 4.0, H / 2.0 - 2.0),
                Transform::from_xyz(0.0, 0.0, 0.01),
            ),
            (
                Text2d::new(text),
                TextFont::from_font_size(17.0),
                TextColor(INK),
                Transform::from_xyz(0.0, 0.0, 0.02),
            ),
        ],
    ));
}

/// A flag's pole with a gold knob, `h` tall, standing at `x`.
pub fn pole(c: &mut ChildSpawnerCommands, x: f32, h: f32) {
    c.spawn((
        rounded(INK, Vec2::new(6.5, h), 3.0),
        Transform::from_xyz(x, h / 2.0, 0.0),
    ));
    c.spawn((
        rounded(WHITE, Vec2::new(4.0, h - 2.5), 2.0),
        Transform::from_xyz(x, h / 2.0, 0.01),
    ));
    c.spawn((
        tinted(Paint::Dot, Vec2::splat(9.0), rgb(255, 200, 30)),
        Transform::from_xyz(x, h + 1.0, 0.02),
    ));
}

/// Cloth that flutters from its left edge.
#[derive(Component)]
pub struct Flutter;

/// A flag's cloth, flying right from `at`.
pub fn cloth(color: Color, size: Vec2, at: Vec3) -> impl Bundle {
    (
        Flutter,
        tinted(Paint::Cloth, size, color),
        Anchor::CENTER_LEFT,
        Transform::from_translation(at),
    )
}

pub fn animate_flags(time: Res<Time>, mut flags: Query<&mut Transform, With<Flutter>>) {
    let t = time.elapsed_secs();
    for mut tf in &mut flags {
        let p = t * 3.5 + tf.translation.x;
        tf.scale.x = 1.0 + 0.07 * p.sin();
        tf.rotation = Quat::from_rotation_z(0.05 * (p * 0.7).sin());
    }
}

/// Black or white, whichever shows up better on `c`.
pub fn ink_on(c: Color) -> Color {
    if c.to_linear().luminance() > 0.42 {
        INK
    } else {
        WHITE
    }
}

/// The tint that makes the grass picture come out as `c`, with a lighter
/// edge on top.
pub fn grass_tint(c: Color) -> Color {
    let grey = Color::srgb(GRASS_GREY, GRASS_GREY, GRASS_GREY)
        .to_linear()
        .red;
    let c = c.to_linear();
    Color::linear_rgb(c.red / grey, c.green / grey, c.blue / grey)
}

/// The rounded font every label, badge and menu is written in, in place of
/// Bevy's own. ASCII only (see `assets/fonts`).
const FONT: &[u8] = include_bytes!("../../assets/fonts/Fredoka-subset.ttf");

/// Paint everything, before the first frame.
pub fn paint_art(mut images: ResMut<Assets<Image>>, mut fonts: ResMut<Assets<Font>>) {
    fonts
        .insert(AssetId::default(), Font::from_bytes(FONT.to_vec()))
        .expect("the default font has a fixed id");
    let mut add = |id: u128, mut image: Image| {
        bleed(&mut image);
        images
            .insert(&handle(id), image)
            .expect("painted pictures have fixed ids");
    };
    for p in Paint::all() {
        let image = match p {
            Paint::Glow => paint_glow(),
            Paint::Star => crate::ui::preview::paint_star(),
            _ => paint(p).into_image(),
        };
        add(ART | p.id(), image);
    }
    let mut round = Canvas::new(ROUND_SIZE as usize, ROUND_SIZE as usize);
    let mid = Vec2::splat(ROUND_SIZE / 2.0);
    round.fill(WHITE, |p| rbox(p, mid, mid, ROUND_R));
    add(ROUND, round.into_image());
    let mut done = Vec::new();
    for value in (1..=10).chain((20..=100).step_by(10)) {
        for i in 0..value {
            let id = block_id(block_style(value, i));
            if !done.contains(&id) {
                done.push(id);
                let mut cv = Canvas::new(T as usize, T as usize);
                paint_block(&mut cv, Vec2::ZERO, T, block_style(value, i));
                add(id, cv.into_image());
            }
        }
    }
}

/// Give clear pixels the colour of the painted ones beside them. Otherwise
/// they count as black when the picture is scaled, and darken its edges.
fn bleed(image: &mut Image) {
    let w = image.width() as usize;
    let Some(data) = image.data.as_mut() else {
        return;
    };
    let was = data.clone();
    let painted = |i: usize| was[i * 4 + 3] > 0;
    let count = was.len() / 4;
    for i in (0..count).filter(|&i| !painted(i)) {
        let x = i % w;
        let near = [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then_some(i + 1),
            i.checked_sub(w),
            Some(i + w).filter(|&j| j < count),
        ];
        if let Some(j) = near.into_iter().flatten().find(|&j| painted(j)) {
            data[i * 4..i * 4 + 3].copy_from_slice(&was[j * 4..j * 4 + 3]);
        }
    }
}

/// A glossy toy block, `s` px across with its top-left at `at`.
pub fn paint_block(cv: &mut Canvas, at: Vec2, s: f32, (fill, border): (Color, Color)) {
    let c = at + s / 2.0;
    let half = s / 2.0;
    let (min, max) = (at - 1.0, at + s + 1.0);
    cv.fill_within(border, min, max, |p| rbox(p, c, v(half, half), s * 0.2));
    // The edge is thicker below, as if lit from above.
    let edge = (s * 0.075).max(1.0);
    cv.fill_within(fill, min, max, |p| {
        rbox(
            p,
            c - v(0.0, edge * 0.2),
            v(half - edge, half - edge * 1.2),
            s * 0.15,
        )
    });
    let shine = if fill == WHITE {
        lighter(border, 0.86)
    } else {
        lighter(fill, 0.5)
    };
    cv.fill_within(shine, min, max, |p| {
        rbox(
            p,
            v(c.x, at.y + s * 0.2),
            v(s * 0.355, s * 0.065),
            s * 0.065,
        )
    });
}

/// A white glow that fades out smoothly.
fn paint_glow() -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    const N: u32 = 64;
    let data = (0..N * N)
        .flat_map(|i| {
            let p = v((i % N) as f32 + 0.5, (i / N) as f32 + 0.5);
            let k = (1.0 - p.distance(Vec2::splat(N as f32 / 2.0)) / (N as f32 / 2.0)).max(0.0);
            [255, 255, 255, (k * k * k * (3.0 - 2.0 * k) * 255.0) as u8]
        })
        .collect();
    Image::new(
        Extent3d {
            width: N,
            height: N,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// An oval, near enough to fill smoothly.
fn oval(p: Vec2, c: Vec2, half: Vec2) -> f32 {
    (((p - c) / half).length() - 1.0) * half.min_element()
}

/// A curve through points, `w` thick, with round ends.
fn curve(p: Vec2, points: &[Vec2], w: f32) -> f32 {
    points
        .windows(2)
        .map(|s| segment(p, s[0], s[1], w / 2.0))
        .fold(f32::MAX, f32::min)
}

/// A bow from `a` to `b` that bends down by `dip`.
fn bow(a: Vec2, b: Vec2, dip: f32) -> Vec<Vec2> {
    (0..=12)
        .map(|i| {
            let t = i as f32 / 12.0;
            a.lerp(b, t) + v(0.0, dip * 4.0 * t * (1.0 - t))
        })
        .collect()
}

fn paint(p: Paint) -> Canvas {
    match p {
        Paint::Dot => {
            let mut cv = Canvas::new(128, 128);
            cv.fill(WHITE, |p| circle(p, v(64.0, 64.0), 63.0));
            cv
        }
        Paint::Eye => {
            let mut cv = Canvas::new(40, 48);
            let c = v(20.0, 24.0);
            // A soft rim, so eyes show on a white block too.
            cv.fill(INK.with_alpha(0.45), |p| oval(p, c, v(19.0, 23.0)));
            cv.fill(WHITE, |p| oval(p, c, v(17.0, 21.0)));
            cv
        }
        Paint::Pupil => {
            let mut cv = Canvas::new(24, 24);
            cv.fill(INK, |p| circle(p, v(12.0, 12.0), 11.5));
            cv.fill(WHITE, |p| circle(p, v(15.5, 8.0), 3.8));
            cv
        }
        Paint::HappyEye => {
            let mut cv = Canvas::new(40, 28);
            let pts = bow(v(5.0, 22.0), v(35.0, 22.0), -15.0);
            cv.fill(INK, |p| curve(p, &pts, 8.0));
            cv
        }
        Paint::ShutEye => {
            let mut cv = Canvas::new(40, 20);
            let pts = bow(v(5.0, 6.0), v(35.0, 6.0), 8.0);
            cv.fill(INK, |p| curve(p, &pts, 7.0));
            cv
        }
        Paint::Smile => {
            let mut cv = Canvas::new(44, 28);
            let pts = bow(v(5.0, 6.0), v(39.0, 6.0), 14.0);
            cv.fill(INK, |p| curve(p, &pts, 7.0));
            cv
        }
        Paint::Frown => {
            let mut cv = Canvas::new(44, 28);
            let pts = bow(v(6.0, 20.0), v(38.0, 20.0), -11.0);
            cv.fill(INK, |p| curve(p, &pts, 7.0));
            cv
        }
        Paint::Grin => {
            // A half-moon mouth with a tongue.
            let mut cv = Canvas::new(48, 34);
            let moon =
                |p: Vec2, r: f32| circle(p, v(24.0, 7.0), r).max(5.0 + (20.0 - r) * 0.8 - p.y);
            cv.fill(INK, |p| moon(p, 22.5));
            cv.fill(rgb(150, 28, 50), |p| moon(p, 18.0));
            cv.fill(rgb(255, 120, 130), |p| {
                circle(p, v(24.0, 27.0), 10.0).max(moon(p, 18.0))
            });
            cv
        }
        Paint::Gasp => {
            let mut cv = Canvas::new(28, 32);
            cv.fill(INK, |p| oval(p, v(14.0, 16.0), v(13.0, 15.0)));
            cv.fill(rgb(150, 28, 50), |p| oval(p, v(14.0, 17.0), v(8.5, 10.0)));
            cv
        }
        Paint::Cheek => {
            let mut cv = Canvas::new(28, 18);
            cv.fill(Color::srgba(1.0, 0.42, 0.53, 0.65), |p| {
                oval(p, v(14.0, 9.0), v(13.0, 8.0))
            });
            cv
        }
        Paint::Twinkle => {
            let mut cv = Canvas::new(64, 64);
            cv.fill(WHITE, |p| {
                // Between four circles that nearly touch.
                let d = (p - v(32.0, 32.0)).abs();
                (31.0 - d.distance(v(32.0, 32.0))).max(d.max_element() - 31.0)
            });
            cv
        }
        Paint::Spikes => {
            let mut cv = Canvas::new(T as usize, 72);
            let w = T / 3.0;
            for i in 0..3 {
                let x = (i as f32 + 0.5) * w;
                let (tip, l, r) = (v(x, 5.0), v(x - 11.0, 76.0), v(x + 11.0, 76.0));
                cv.fill(rgb(108, 117, 140), |p| triangle(p, tip, l, r) - 4.0);
                cv.fill(rgb(160, 169, 189), |p| triangle(p, tip, l, r) - 1.0);
                cv.fill(rgb(222, 228, 239), |p| {
                    triangle(p, tip + v(0.0, 4.0), l, v(x - 1.0, 76.0))
                });
            }
            cv
        }
        Paint::Waves => {
            let mut cv = Canvas::new(2 * T as usize, (WAVE_H * K) as usize);
            let top = |x: f32| 8.0 + (x / T * std::f32::consts::TAU).sin() * 5.0;
            cv.fill(rgb(255, 214, 92), |p| top(p.x) - p.y);
            cv.fill(rgb(255, 160, 50), |p| top(p.x) + 8.0 - p.y);
            cv
        }
        Paint::Cloth => {
            let mut cv = Canvas::new(90, 66);
            let wave = |x: f32| ((x / 90.0) * std::f32::consts::TAU).sin() * 5.0;
            let shape = |p: Vec2| rbox(p + v(0.0, wave(p.x)), v(44.0, 33.0), v(44.0, 26.0), 7.0);
            cv.fill(WHITE, shape);
            // A fold, darker.
            cv.fill(Color::BLACK.with_alpha(0.1), |p| {
                shape(p).max((p.x - 52.0).abs() - 12.0)
            });
            cv
        }
        Paint::Chevron => {
            let mut cv = Canvas::new(48, 44);
            cv.fill(WHITE, |p| {
                curve(p, &[v(8.0, 35.0), v(24.0, 10.0), v(40.0, 35.0)], 13.0)
            });
            cv
        }
        Paint::Flower(n) => {
            let mut cv = Canvas::new(42, 54);
            let petal = [rgb(255, 143, 176), rgb(255, 255, 255), rgb(255, 214, 50)][n as usize % 3];
            let stem = rgb(61, 143, 56);
            cv.fill(stem, |p| segment(p, v(21.0, 20.0), v(21.0, 56.0), 2.5));
            cv.fill(stem, |p| oval(p, v(28.0, 42.0), v(7.0, 3.5)));
            for i in 0..5 {
                let c = v(21.0, 18.0) + Vec2::from_angle(i as f32 * 1.2566 - 1.57) * 9.0;
                cv.fill(darker(petal, 0.85), |p| circle(p, c + v(0.0, 1.0), 8.0));
            }
            for i in 0..5 {
                let c = v(21.0, 18.0) + Vec2::from_angle(i as f32 * 1.2566 - 1.57) * 9.0;
                cv.fill(petal, |p| circle(p, c, 7.0));
            }
            cv.fill(rgb(255, 170, 0), |p| circle(p, v(21.0, 18.0), 6.0));
            cv
        }
        Paint::Pebbles(n) => {
            let mut cv = Canvas::new(T as usize, T as usize);
            let mut rng = kit::rng::XorShift::new(n as u32 * 77 + 5);
            for i in 0..2 {
                let c = v(
                    18.0 + rng.unit() * 60.0,
                    20.0 + i as f32 * 40.0 + rng.unit() * 18.0,
                );
                let half = v(7.0 + rng.unit() * 6.0, 5.0 + rng.unit() * 3.0);
                let color = if (i + n as i32) % 2 == 0 {
                    Color::WHITE.with_alpha(0.2)
                } else {
                    Color::BLACK.with_alpha(0.16)
                };
                cv.fill(color, |p| oval(p, c, half));
            }
            cv
        }
        Paint::Ground(corners) => {
            let mut cv = Canvas::new(T as usize, T as usize);
            let r = 24.0;
            cv.fill(WHITE, |p| {
                let (left, top) = (p.x < T / 2.0, p.y < T / 2.0);
                let bit = match (left, top) {
                    (true, true) => 1,
                    (false, true) => 2,
                    (false, false) => 4,
                    (true, false) => 8,
                };
                let r = if corners & bit != 0 { r } else { 0.0 };
                // Square corners are full, right to the edge.
                rbox(p, v(T / 2.0, T / 2.0), v(T / 2.0, T / 2.0), r)
            });
            cv
        }
        Paint::Grass(ends) => {
            let spill = GRASS_SPILL * K;
            let mut cv = Canvas::new((T + 2.0 * spill) as usize, (GRASS_H * K) as usize);
            let (left, right) = (ends & 1 != 0, ends & 2 != 0);
            // Where it goes on, it laps over its neighbour so no seam shows.
            let x0 = spill + if left { -spill * 0.7 } else { -2.0 };
            let x1 = T + spill + if right { spill * 0.7 } else { 2.0 };
            // Blades hang down from a turf that's round where it ends.
            let round = |p: Vec2, y1: f32| {
                let (a, b) = (
                    if left { x0 } else { x0 - 40.0 },
                    if right { x1 } else { x1 + 40.0 },
                );
                let (min, max) = (v(a, 1.0), v(b, y1));
                rbox(p, (min + max) / 2.0, (max - min) / 2.0, 12.0)
            };
            let clip = |p: Vec2| (x0 - p.x).max(p.x - x1);
            let turf = |p: Vec2| {
                let w = T / 4.0;
                let blades = (0..4).map(|i| {
                    let x = spill + (i as f32 + 0.5) * w;
                    let len = [38.0, 31.0, 41.0, 33.0][i];
                    segment(p, v(x, 14.0), v(x, len - w / 2.0), w / 2.0 + 0.5)
                });
                blades.fold(round(p, 27.0), f32::min).max(clip(p))
            };
            let grey = Color::srgb(GRASS_GREY, GRASS_GREY, GRASS_GREY);
            cv.fill(Color::BLACK.with_alpha(0.14), |p| turf(p - v(0.0, 6.0)));
            cv.fill(grey, turf);
            cv.fill(WHITE, |p| round(p, 11.0).max(clip(p)));
            cv
        }
        Paint::Nose => {
            // As wide as Rocket Ten: 2 tiles.
            let mut cv = Canvas::new(192, 144);
            let red = super::colors::RED;
            let cone = |p: Vec2, cut: f32| {
                // Where two big circles overlap: a pointed arch.
                circle(p, v(96.0 + 64.0, 150.0), 160.0 - cut).max(circle(
                    p,
                    v(96.0 - 64.0, 150.0),
                    160.0 - cut,
                ))
            };
            cv.fill(darker(red, 0.72), |p| cone(p, 0.0));
            cv.fill(red, |p| cone(p, 7.0));
            cv.fill(lighter(red, 0.45), |p| {
                curve(p, &[v(52.0, 112.0), v(60.0, 82.0), v(74.0, 54.0)], 11.0)
            });
            cv
        }
        Paint::Fin => {
            let mut cv = Canvas::new(84, 168);
            let red = super::colors::RED;
            let fin = |p: Vec2| {
                circle(p, v(112.0, 116.0), 110.0)
                    .max(p.x - 84.0)
                    .max(segment(p, v(112.0, 30.0), v(40.0, 320.0), 200.0))
                    .max(p.y - (164.0 - p.x * 0.55))
            };
            cv.fill(darker(red, 0.6), fin);
            cv.fill(darker(red, 0.88), |p| fin(p) + 7.0);
            cv
        }
        Paint::Flame => {
            let mut cv = Canvas::new(108, 156);
            let drop = |p: Vec2, w: f32, len: f32| {
                let t = (p.y / len).clamp(0.0, 1.0);
                let half = w * (1.0 - t * t).max(0.0).sqrt() * (1.0 - 0.35 * t);
                ((p.x - 54.0).abs() - half).max(p.y - len)
            };
            cv.fill(rgb(255, 110, 20), |p| drop(p, 50.0, 152.0));
            cv.fill(rgb(255, 170, 40), |p| drop(p, 36.0, 118.0));
            cv.fill(rgb(255, 232, 120), |p| drop(p, 22.0, 80.0));
            cv
        }
        Paint::PlanetSkin => {
            let n = 320.0;
            let mut cv = Canvas::new(n as usize, n as usize);
            let c = v(n / 2.0, n / 2.0);
            let on = move |p: Vec2| circle(p, c, n / 2.0 - 1.0);
            let light = Color::WHITE.with_alpha(0.2);
            let dark = Color::BLACK.with_alpha(0.13);
            cv.fill(light, |p| {
                on(p).max(rbox(p, v(120.0, 74.0), v(150.0, 17.0), 17.0))
            });
            cv.fill(dark, |p| {
                on(p).max(rbox(p, v(230.0, 262.0), v(130.0, 15.0), 15.0))
            });
            cv.fill(dark, |p| on(p).max(circle(p, v(268.0, 128.0), 24.0)));
            cv.fill(dark, |p| on(p).max(circle(p, v(52.0, 196.0), 15.0)));
            // In shade down the right, lit at the top-left.
            cv.fill(dark, |p| on(p).max(n * 0.47 - p.distance(v(130.0, 130.0))));
            cv.fill(Color::WHITE.with_alpha(0.5), |p| {
                oval(p, v(84.0, 48.0), v(22.0, 9.0))
            });
            cv
        }
        Paint::Asteroid => {
            let mut cv = Canvas::new(120, 120);
            let lump = |p: Vec2, by: f32| {
                let d = p - v(60.0, 60.0);
                let a = d.y.atan2(d.x);
                d.length() - (53.0 + (a * 3.0).sin() * 3.0 + (a * 5.0 + 1.0).sin() * 2.5 - by)
            };
            cv.fill(rgb(84, 74, 88), |p| lump(p, 0.0));
            cv.fill(rgb(142, 128, 138), |p| lump(p, 6.0));
            cv.fill(rgb(176, 162, 168), |p| {
                lump(p, 11.0)
                    .max(38.0 - p.distance(v(84.0, 88.0)))
                    .max(p.x + p.y - 92.0)
            });
            for (c, r) in [
                (v(42.0, 48.0), 13.0),
                (v(80.0, 74.0), 10.0),
                (v(78.0, 36.0), 6.0),
            ] {
                cv.fill(rgb(104, 92, 104), |p| circle(p, c, r));
                cv.fill(rgb(122, 109, 120), |p| circle(p, c + v(1.5, 2.5), r - 3.0));
            }
            cv
        }
        Paint::Glow | Paint::Star => unreachable!("painted another way"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_has_its_own_id_and_something_on_it() {
        let mut ids: Vec<u128> = Paint::all().iter().map(|p| p.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), Paint::all().len());
        for p in Paint::all() {
            // Pebbles and planet skins are see-through on purpose.
            if !matches!(
                p,
                Paint::Glow | Paint::Star | Paint::Pebbles(_) | Paint::PlanetSkin
            ) {
                assert!(paint(p).coverage() > 0.05, "{p:?} is blank");
            }
        }
    }

    #[test]
    fn every_block_of_every_number_is_painted() {
        let painted: Vec<u128> = (1..=10)
            .chain((20..=100).step_by(10))
            .flat_map(|n| (0..n).map(move |i| block_id(block_style(n, i))))
            .collect();
        for n in 1..=399 {
            for i in 0..n {
                assert!(painted.contains(&block_id(block_style(n, i))), "{n}: {i}");
            }
        }
    }
}
