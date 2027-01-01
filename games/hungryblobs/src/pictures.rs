//! Every picture, painted at startup or when a level opens. `render.rs` puts
//! them up and moves them about.

use bevy::prelude::*;
use kit::paint::{Canvas, arc, circle, rbox, segment, v};
use kit::rng::XorShift;
use kit::theme::INK;

use crate::dino::Dino;
use crate::game::CRITTER_R;
use crate::level::{self, BOULDER_R, Level};
use crate::physics::{HUNGRY_R, Trampoline};
use crate::render::Face;
use crate::sand::{Grid, RAMP, WORLD, capsule};
use crate::session::TILE;
use crate::worm::Worm;

pub const SKY: Color = Color::srgb(0.66, 0.88, 0.97);
pub const SAND: Color = Color::srgb(0.96, 0.8, 0.47);
pub const DEEP_SAND: Color = Color::srgb(0.86, 0.47, 0.33);
/// How an outline tints the colour it's around.
pub const SAND_EDGE: Color = Color::srgb(0.86, 0.7, 0.6);
pub const SAND_LIGHT: Color = Color::srgba(1.0, 0.95, 0.68, 0.75);
/// The back of a tunnel.
pub const HOLLOW: Color = Color::srgb(0.55, 0.34, 0.36);
pub const DEEP_HOLLOW: Color = Color::srgb(0.36, 0.2, 0.34);
pub const SHADOW: Color = Color::srgba(0.2, 0.08, 0.2, 0.45);
/// Fossils in the sand, and in the back of a tunnel.
pub const WATER: Color = Color::srgb(0.27, 0.66, 0.93);
pub const DEEP_WATER: Color = Color::srgb(0.13, 0.4, 0.78);
pub const WATER_TOP: Color = Color::srgba(0.8, 0.96, 1.0, 0.9);
pub const CLAY: Color = Color::srgb(0.56, 0.3, 0.24);
const CLAY_DARK: Color = Color::srgb(0.38, 0.18, 0.17);
pub const CLAY_LIGHT: Color = Color::srgb(0.74, 0.44, 0.34);
pub const WORM: Color = Color::srgb(1.0, 0.56, 0.66);
const WORM_DARK: Color = Color::srgb(0.78, 0.3, 0.44);
/// A skeleton that can wake up is more golden than the rest.
const GOLDEN: Color = Color::srgb(1.0, 0.86, 0.5);
pub const GOLDEN_EDGE: Color = Color::srgb(0.62, 0.36, 0.16);
pub const BONE: Color = Color::srgb(1.0, 0.93, 0.76);
pub const BONE_EDGE: Color = Color::srgb(0.84, 0.7, 0.58);
pub const OLD_BONE: Color = Color::srgb(0.72, 0.52, 0.5);
pub const OLD_BONE_EDGE: Color = Color::srgb(0.8, 0.75, 0.8);
pub const ROCK: Color = Color::srgb(0.43, 0.42, 0.64);
pub const ROCK_EDGE: Color = Color::srgb(0.66, 0.64, 0.74);
pub const ROCK_TOP: Color = Color::srgba(0.64, 0.64, 0.86, 0.9);
/// The outline of a boulder or cracked rock.
pub const STONE_EDGE: Color = Color::srgb(0.28, 0.27, 0.46);
pub const ROCK_LIGHT: Color = Color::srgb(0.7, 0.72, 0.8);
pub const BLOB: Color = Color::srgb(0.93, 0.36, 0.5);
pub const BLOB_DARK: Color = Color::srgb(0.8, 0.25, 0.41);
pub const CREST: Color = Color::srgb(1.0, 0.82, 0.3);
pub const CREST_DARK: Color = Color::srgb(0.9, 0.58, 0.2);
pub const BLUSH: Color = Color::srgba(1.0, 0.68, 0.66, 0.8);
pub const TONGUE: Color = Color::srgb(1.0, 0.55, 0.6);
/// How wide the pictures of the blob's faces are.
pub const FACE: usize = 176;
pub const CRITTER: Color = Color::srgb(0.35, 0.78, 0.33);
/// A helium balloon, and its edge.
pub const BALLOON: Color = Color::srgb(0.98, 0.45, 0.75);
pub const BALLOON_DARK: Color = Color::srgb(0.8, 0.22, 0.52);
pub const CAP: Color = Color::srgb(0.95, 0.3, 0.22);
pub const CAP_DARK: Color = Color::srgb(0.75, 0.18, 0.14);
pub const STEM: Color = Color::srgb(0.98, 0.93, 0.82);
pub const SHARDS: [Color; 3] = [
    Color::srgb(0.78, 0.79, 0.94),
    Color::srgb(0.68, 0.69, 0.89),
    Color::srgb(0.6, 0.6, 0.83),
];
pub const BUTTON: Color = Color::srgb(0.2, 0.55, 0.9);

pub const BOULDER: Color = Color::srgb(0.63, 0.57, 0.58);
pub const GO: Color = Color::srgb(0.25, 0.7, 0.3);

/// How wide the frames on the menu are.
pub const FRAME: f32 = 8.0;

/// Distance to an uneven circle. Slow waves run around the edge, some each
/// way, so it looks alive rather than spinning.
pub fn soft_circle(p: Vec2, c: Vec2, r: f32, turn: f32) -> f32 {
    let d = p - c;
    let a = d.to_angle();
    let wave = 0.035 * (2.0 * a + turn).sin()
        + 0.025 * (3.0 * a - turn + 1.0).sin()
        + 0.012 * (5.0 * a + 2.0 * turn).sin();
    d.length() - r * (1.0 + wave)
}

pub fn skin_picture(turn: f32) -> Image {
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

/// A canvas whose (0, 0) is somewhere else.
pub struct Shifted(Canvas, Vec2);

impl Shifted {
    fn fill(&mut self, color: Color, sdf: impl Fn(Vec2) -> f32) {
        self.0.fill(color, |p| sdf(p - self.1));
    }
}

/// The face and everything else that stays upright: a crest
/// like a baby dinosaur's, rosy
/// cheeks and a shine. Its middle is in the middle of the blob.
pub fn face_picture(face: Face) -> Image {
    // The blob fills 128 pixels, with room around it for the crest.
    let corner = Vec2::splat((FACE as f32 - 128.0) / 2.0);
    let mut c = Shifted(Canvas::new(FACE, FACE), corner);
    // Each bump pokes out of the top; the skin's edge is under its foot.
    for (x, y, r) in [(40.0, 9.0, 8.0), (88.0, 9.0, 8.0), (64.0, 1.0, 11.0)] {
        let bump = |p: Vec2| segment(p, v(x, y), v(x + (64.0 - x) * 0.3, y + 10.0), r);
        c.fill(CREST_DARK, |p| bump(p) - 2.5);
        c.fill(CREST, bump);
    }
    for side in [-1.0, 1.0] {
        c.fill(BLUSH, |p| circle(p, v(64.0 + side * 40.0, 74.0), 9.0));
    }
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.55), |p| {
        arc(p, v(64.0, 64.0), 46.0, -2.75, -2.2, 4.0).min(circle(p, v(53.0, 19.5), 3.6))
    });
    for x in [43.0, 85.0] {
        if face == Face::Blink {
            c.fill(INK, |p| arc(p, v(x, 46.0), 12.0, 0.35, 2.79, 3.5));
            continue;
        }
        // Its pupils are apart, to look about.
        c.fill(Color::WHITE, |p| circle(p, v(x, 50.0), 18.0));
    }
    match face {
        // A grin with one tooth.
        Face::Happy | Face::Blink => {
            let mouth = |p: Vec2| circle(p, v(64.0, 76.0), 16.0).max(76.0 - p.y);
            c.fill(INK, |p| mouth(p) - 2.0);
            c.fill(TONGUE, |p| mouth(p).max(circle(p, v(64.0, 93.0), 10.0)));
            c.fill(Color::WHITE, |p| {
                mouth(p).max(rbox(p, v(58.0, 78.0), v(4.5, 5.5), 1.5))
            });
        }
        Face::Open => {
            c.fill(INK, |p| circle(p, v(64.0, 87.0), 20.0));
            c.fill(TONGUE, |p| {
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
    c.0.into_image()
}

/// A little green critter in a bubble.
pub fn critter_picture(turn: f32) -> Image {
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
    // A lighter tummy, and a pair of cheeks.
    c.fill(Color::srgb(0.62, 0.9, 0.45), |p| {
        circle(p, v(64.0, 94.0), 20.0).max(rbox(p, v(64.0, 70.0), v(31.0, 27.0), 25.0))
    });
    for x in [45.0, 83.0] {
        c.fill(Color::srgb(1.0, 0.72, 0.5), |p| circle(p, v(x, 76.0), 5.0));
    }
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.9), |p| {
        segment(p, v(27.0, 40.0), v(37.0, 28.0), 4.0)
    });
    c.into_image()
}

/// A critter's eyes, without pupils, and its mouth. When the blob is near, it
/// cheers with its arms up.
pub fn critter_face(cheering: bool) -> Image {
    let mut c = Canvas::new(128, 128);
    for x in [52.0, 76.0] {
        c.fill(Color::WHITE, |p| circle(p, v(x, 62.0), 11.0));
    }
    if cheering {
        let dark = Color::srgb(0.2, 0.55, 0.22);
        for side in [-1.0, 1.0] {
            let (a, b) = (v(64.0 + side * 32.0, 72.0), v(64.0 + side * 45.0, 52.0));
            c.fill(dark, |p| segment(p, a, b, 4.5));
            c.fill(CRITTER, |p| segment(p, a, b, 2.5));
        }
        let mouth = |p: Vec2| circle(p, v(64.0, 77.0), 10.0).max(77.0 - p.y);
        c.fill(INK, |p| mouth(p) - 1.5);
        c.fill(TONGUE, |p| mouth(p).max(circle(p, v(64.0, 88.0), 7.0)));
    } else {
        c.fill(INK, |p| arc(p, v(64.0, 75.0), 8.0, 0.4, 2.74, 2.4));
    }
    c.into_image()
}

pub fn pupil_picture() -> Image {
    let mut c = Canvas::new(64, 64);
    c.fill(INK, |p| circle(p, v(32.0, 32.0), 30.0));
    c.fill(Color::WHITE, |p| circle(p, v(43.0, 20.0), 11.0));
    c.fill(Color::WHITE, |p| circle(p, v(21.0, 46.0), 5.5));
    c.into_image()
}

/// A helium balloon around a critter's bubble, its middle in the middle of a
/// square twice as wide, with a string below.
pub fn balloon_picture() -> Image {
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
    c.fill(BALLOON_DARK, |p| circle(p, o, 63.0));
    c.fill(BALLOON, |p| circle(p, o - v(2.5, 3.5), 57.0));
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.85), |p| {
        arc(p, o, 51.0, -2.7, -2.1, 3.5).min(circle(p, o + v(-15.0, -50.0), 3.5))
    });
    c.into_image()
}

/// A mushroom facing up, its cap in the middle of a 120-unit square.
pub fn spring_picture() -> Image {
    let mut c = Canvas::new(240, 240);
    let o = v(120.0, 120.0);
    let (half, r) = (Trampoline::HALF * 2.0, Trampoline::R * 2.0);
    let stem = |p: Vec2| segment(p, o + v(0.0, 20.0), v(120.0, 240.0), 17.0);
    c.fill(CAP_DARK, |p| stem(p) - 3.0);
    c.fill(STEM, stem);
    // The shade of the cap on it.
    c.fill(Color::srgb(0.9, 0.78, 0.64), |p| stem(p).max(p.y - 156.0));
    // Gills.
    let gills = |p: Vec2| segment(p, o + v(-34.0, 21.0), o + v(34.0, 21.0), 9.0);
    c.fill(CAP_DARK, |p| gills(p) - 3.0);
    c.fill(STEM, gills);
    for i in -3..=3 {
        let x = i as f32 * 11.0;
        c.fill(Color::srgb(0.85, 0.7, 0.56), |p| {
            segment(p, o + v(x, 20.0), o + v(x * 0.9, 28.0), 1.2)
        });
    }
    let cap = |p: Vec2| segment(p, o - v(half, 0.0), o + v(half, 0.0), r);
    c.fill(CAP_DARK, cap);
    c.fill(CAP, |p| cap(p) + 4.0);
    // Spots at both ends, clear of its face.
    for (x, y, r) in [
        (-62.0, 3.0, 9.0),
        (-41.0, -10.0, 6.0),
        (43.0, -9.0, 7.0),
        (64.0, 4.0, 8.0),
    ] {
        c.fill(Color::WHITE, |p| circle(p, o + v(x, y), r));
    }
    // Shine along its top.
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.4), |p| {
        segment(
            p,
            o + v(-half * 0.5, -r * 0.7),
            o + v(half * 0.4, -r * 0.7),
            2.2,
        )
    });
    c.into_image()
}

/// A mushroom's face, in the same square: dozy, or going "whee!".
pub fn spring_face(bouncing: bool) -> Image {
    let mut c = Canvas::new(240, 240);
    let o = v(120.0, 120.0);
    for side in [-1.0, 1.0] {
        let eye = o + v(side * 17.0, -2.0);
        c.fill(Color::srgb(1.0, 0.62, 0.5), |p| {
            circle(p, o + v(side * 30.0, 8.0), 5.5)
        });
        if bouncing {
            c.fill(INK, |p| arc(p, eye + v(0.0, 4.0), 7.5, -2.7, -0.44, 3.0));
        } else {
            c.fill(Color::WHITE, |p| circle(p, eye, 9.0));
            c.fill(INK, |p| circle(p, eye + v(0.0, -2.0), 5.5));
            c.fill(Color::WHITE, |p| circle(p, eye + v(2.0, -4.5), 2.0));
        }
    }
    let y = if bouncing { 5.0 } else { 6.0 };
    let mouth = o + v(0.0, y);
    if bouncing {
        c.fill(INK, |p| circle(p, mouth, 10.5).max(mouth.y - p.y));
        c.fill(TONGUE, |p| {
            circle(p, mouth, 8.5)
                .max(circle(p, mouth + v(0.0, 10.0), 6.0))
                .max(mouth.y - p.y)
        });
    } else {
        c.fill(INK, |p| arc(p, mouth, 6.0, 0.4, 2.74, 2.0));
    }
    c.into_image()
}

/// Cut a picture up into angular pieces, one around each of some points:
/// which piece `p` is in, and how far it is from that piece's edge.
pub fn piece(p: Vec2, middles: &[Vec2]) -> (usize, f32) {
    let mut near = (0, f32::MAX);
    for (i, m) in middles.iter().enumerate() {
        let d = p.distance_squared(*m);
        if d < near.1 {
            near = (i, d);
        }
    }
    let here = middles[near.0];
    let edge = middles
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != near.0)
        .map(|(_, m)| ((here + *m) / 2.0 - p).dot((*m - here).normalize_or_zero()))
        .fold(f32::MAX, f32::min);
    (near.0, edge)
}

/// Fill a shape with pieces in three tints, lit from the top left, with gaps
/// `gap` wide between them showing what's behind.
pub fn fill_pieces(
    c: &mut Canvas,
    middles: &[Vec2],
    gap: f32,
    tints: [Color; 3],
    shape: impl Fn(Vec2) -> f32,
) {
    for (k, tint) in tints.into_iter().enumerate() {
        let part = |p: Vec2| {
            let (i, edge) = piece(p, middles);
            if i % 3 == k {
                (gap / 2.0 - edge).max(shape(p))
            } else {
                1.0
            }
        };
        c.fill(tint, part);
        // The facet that faces the light.
        c.fill(tint.mix(&Color::WHITE, 0.4), |p| {
            (part(p) + 1.5).max(-part(p + v(4.0, 5.0)) - 3.0)
        });
    }
}

/// A mossy old rock.
pub fn boulder_picture() -> Image {
    let mut c = Canvas::new(128, 128);
    let o = v(64.0, 64.0);
    let outline = |p: Vec2| soft_circle(p, o, 60.0, 0.8);
    c.fill(STONE_EDGE, |p| circle(p, o, 63.0).min(outline(p)));
    let middles = [
        (60.0, 58.0),
        (22.0, 40.0),
        (52.0, 16.0),
        (100.0, 30.0),
        (106.0, 78.0),
        (76.0, 106.0),
        (28.0, 92.0),
    ]
    .map(|(x, y)| v(x, y));
    let tints = [
        BOULDER,
        Color::srgb(0.69, 0.63, 0.65),
        Color::srgb(0.57, 0.52, 0.56),
    ];
    fill_pieces(&mut c, &middles, 1.0, tints, |p| outline(p) + 4.0);
    let moss = |p: Vec2| (outline(p) + 3.0).max(p.y - 24.0 - 5.0 * (p.x * 0.22).sin());
    c.fill(Color::srgb(0.25, 0.55, 0.34), |p| {
        moss(p - v(0.0, 3.0)).max(outline(p) + 3.0)
    });
    c.fill(Color::srgb(0.45, 0.76, 0.4), moss);
    c.into_image()
}

pub fn boulder_face(awake: bool) -> Image {
    let mut c = Canvas::new(128, 128);
    for x in [44.0, 84.0] {
        if awake {
            c.fill(Color::WHITE, |p| circle(p, v(x, 56.0), 15.0));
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

pub fn snore_picture() -> Image {
    let mut c = Canvas::new(64, 64);
    let o = v(32.0, 32.0);
    c.fill(Color::srgba(0.8, 0.94, 1.0, 0.6), |p| circle(p, o, 30.0));
    c.fill(Color::WHITE, |p| circle(p, o, 28.0).abs() - 2.0);
    c.into_image()
}

/// Cracked rock lying flat, `long` units between its round ends: loose
/// shards, and the glow between them for when the blob could smash it.
pub fn cracked_pictures(long: f32, r: f32) -> [Image; 2] {
    let (w, h) = ((long + 2.0 * r) * 2.0, 4.0 * r);
    let (a, b) = (v(2.0 * r, h / 2.0), v(w - 2.0 * r, h / 2.0));
    let mut rng = XorShift::new(0xC4AC + long as u32);
    // Two rows of shards, out of step.
    let count = (w / (r * 2.2)).ceil().max(2.0) as usize;
    let wide = w / count as f32;
    let middles: Vec<Vec2> = (0..count * 2 + 1)
        .map(|i| {
            let (along, row) = (i / 2, i % 2);
            let x = (along as f32 + if row == 0 { 0.1 } else { 0.6 }) * wide;
            let y = if row == 0 { 0.24 } else { 0.76 } * h;
            v(x + rng.signed() * wide * 0.2, y + rng.signed() * h * 0.13)
        })
        .collect();
    let all = |p: Vec2| capsule(p, a, b, 2.0 * r);

    let mut c = Canvas::new(w as usize, h as usize);
    c.fill(STONE_EDGE, all);
    fill_pieces(&mut c, &middles, 4.0, SHARDS, |p| all(p) + 4.0);

    let mut glow = Canvas::new(w as usize, h as usize);
    let gap = |p: Vec2| piece(p, &middles).1;
    glow.fill(Color::srgba(1.0, 0.6, 0.15, 0.55), |p| {
        (gap(p) - 6.0).max(all(p) + 3.0)
    });
    glow.fill(Color::srgb(1.0, 0.88, 0.3), |p| {
        (gap(p) - 2.4).max(all(p) + 4.0)
    });
    [c.into_image(), glow.into_image()]
}

/// A smooth lump of clay lying flat, `long` units between its round ends.
pub fn clay_picture(long: f32, r: f32) -> Image {
    let (w, h) = ((long + 2.0 * r) * 2.0, 4.0 * r);
    let (a, b) = (v(2.0 * r, h / 2.0), v(w - 2.0 * r, h / 2.0));
    let all = |p: Vec2| capsule(p, a, b, 2.0 * r);
    let mut c = Canvas::new(w as usize, h as usize);
    c.fill(CLAY_DARK, all);
    c.fill(CLAY, |p| all(p) + 5.0);
    // Wet-looking: a long shine, and swirls.
    c.fill(CLAY_LIGHT, |p| {
        (all(p) + 9.0).max(-(all(p + v(0.0, -6.0)) + 9.0))
    });
    let count = (w / 52.0) as usize;
    for i in 0..count {
        let x = (i as f32 + 0.5) / count as f32 * w;
        let y = h * if i % 2 == 0 { 0.58 } else { 0.44 };
        c.fill(CLAY_DARK.with_alpha(0.55), |p| {
            arc(p, v(x, y), 9.0, 0.3, 4.2, 1.8).max(all(p) + 9.0)
        });
    }
    c.into_image()
}

/// A ring of a worm's body.
pub fn worm_part() -> Image {
    let mut c = Canvas::new(64, 64);
    let o = v(32.0, 32.0);
    c.fill(WORM_DARK, |p| circle(p, o, 31.0));
    c.fill(WORM, |p| circle(p, o, 27.0));
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.4), |p| {
        segment(p, v(24.0, 15.0), v(38.0, 13.0), 4.0)
    });
    c.into_image()
}

pub fn worm_face(awake: bool) -> Image {
    let mut c = Canvas::new(64, 64);
    for x in [21.0, 43.0] {
        if awake {
            c.fill(Color::WHITE, |p| circle(p, v(x, 26.0), 9.0));
            c.fill(INK, |p| circle(p, v(x, 27.0), 5.0));
        } else {
            c.fill(INK, |p| arc(p, v(x, 24.0), 7.0, 0.3, 2.84, 2.0));
        }
        c.fill(BLUSH, |p| circle(p, v(x, 39.0), 4.5));
    }
    if awake {
        c.fill(INK, |p| circle(p, v(32.0, 43.0), 5.5));
    } else {
        c.fill(INK, |p| arc(p, v(32.0, 38.0), 5.0, 0.4, 2.74, 1.8));
    }
    c.into_image()
}

/// Room around a dinosaur's bones in its picture.
pub const DINO_ROOM: f32 = 10.0;

/// A dinosaur's bones, facing left, two pixels to a unit.
pub fn dino_picture(dino: &Dino, awake: bool) -> Image {
    let half = dino.half() + DINO_ROOM;
    let mut c = Canvas::new((half.x * 4.0) as usize, (half.y * 4.0) as usize);
    let local = |p: Vec2| Vec2::new(p.x / 2.0 - half.x, half.y - p.y / 2.0);
    let bones = dino.bones(awake);
    c.fill(GOLDEN_EDGE, |p| (bones(local(p)) - 2.2) * 2.0);
    c.fill(GOLDEN, |p| bones(local(p)) * 2.0);
    let (eye, r) = dino.eye(awake);
    if awake {
        c.fill(INK, |p| (circle(local(p), eye, r) - 1.2) * 2.0);
        c.fill(Color::WHITE, |p| circle(local(p), eye, r) * 2.0);
        let look = eye - v(1.5, 0.5);
        c.fill(INK, |p| circle(local(p), look, r * 0.55) * 2.0);
    } else {
        // Shut: a curve, like the boulder's.
        c.fill(GOLDEN, |p| circle(local(p), eye, r) * 2.0);
        c.fill(INK, |p| {
            let p = local(p);
            arc(
                v(p.x, -p.y),
                v(eye.x, -eye.y - 1.5),
                r * 0.7,
                0.2,
                2.94,
                1.0,
            ) * 2.0
        });
    }
    c.into_image()
}

/// A bit of smashed rock.
pub fn shard_picture(kind: usize) -> Image {
    let mut c = Canvas::new(64, 64);
    let corners = [
        [v(8.0, 20.0), v(40.0, 6.0), v(56.0, 36.0), v(24.0, 56.0)],
        [v(12.0, 10.0), v(54.0, 18.0), v(44.0, 54.0), v(14.0, 42.0)],
        [v(30.0, 6.0), v(56.0, 30.0), v(34.0, 56.0), v(8.0, 38.0)],
    ][kind];
    let shape = |p: Vec2| {
        (0..4)
            .map(|i| {
                let (a, b) = (corners[i], corners[(i + 1) % 4]);
                -(b - a).perp().normalize().dot(p - a)
            })
            .fold(f32::MIN, f32::max)
    };
    c.fill(STONE_EDGE, shape);
    c.fill(SHARDS[kind], |p| shape(p) + 4.0);
    c.fill(SHARDS[kind].mix(&Color::WHITE, 0.4), |p| {
        (shape(p) + 5.0).max(-shape(p + v(6.0, 8.0)) - 3.0)
    });
    c.into_image()
}

/// A little picture of a level, for the menu.
pub fn level_picture(level: &Level) -> Image {
    const SCALE: f32 = 4.0;
    let mut c = Canvas::new((WORLD.x / SCALE) as usize, (WORLD.y / SCALE) as usize);
    let world = |p: Vec2| Vec2::new(p.x * SCALE, WORLD.y - p.y * SCALE);
    let ground = level.ground();
    let back = level::backdrop();
    let grid = |g: &Grid, p: Vec2| (0.5 - g.sample(world(p))) * RAMP / SCALE;
    c.fill(SKY, |_| -1.0);
    c.fill(HOLLOW, |p| grid(&back, p));
    c.fill(SAND, |p| grid(&ground.sand, p));
    for &(lo, hi) in level.water {
        // Whatever is open in it.
        c.fill(WATER, |p| {
            let (at, half) = (world(p), (hi - lo) / 2.0);
            let open = (ground.solid(at) - 0.5) * RAMP / SCALE;
            (rbox(at, lo + half, half, 0.0) / SCALE).max(open)
        });
    }
    for &(a, b, r) in level.clay {
        c.fill(CLAY, |p| capsule(world(p), a, b, r) / SCALE);
    }
    for path in level.worms {
        let worm = Worm::new(path);
        for part in worm.parts() {
            c.fill(WORM, |p| (world(p).distance(part) - 18.0) / SCALE);
        }
    }
    for d in level.dinos {
        let bones = d.bones(false);
        // A bit fatter, to show when it's this small.
        c.fill(BONE, |p| (bones(d.local(world(p))) - 2.0) / SCALE);
    }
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
pub fn frame_picture() -> Image {
    let size = TILE + FRAME * 2.0;
    let mut c = Canvas::new(size.x as usize, size.y as usize);
    let o = size / 2.0;
    c.fill(Color::WHITE, |p| {
        rbox(p, o, size / 2.0, 20.0).max(-rbox(p, o, TILE / 2.0, 14.0))
    });
    c.into_image()
}

pub fn dot_picture() -> Image {
    let mut c = Canvas::new(48, 48);
    c.fill(Color::WHITE, |p| circle(p, v(24.0, 24.0), 23.0));
    c.into_image()
}

pub fn tick_picture() -> Image {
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
pub fn button_canvas(color: Color) -> Canvas {
    let mut c = Canvas::new(192, 192);
    let o = v(96.0, 96.0);
    c.fill(Color::WHITE, |p| circle(p, o, 94.0));
    c.fill(color, |p| circle(p, o, 84.0));
    c
}

/// Four little pictures: back to the menu.
pub fn home_picture() -> Image {
    let mut c = button_canvas(BUTTON);
    for (x, y) in [(70.0, 72.0), (122.0, 72.0), (70.0, 120.0), (122.0, 120.0)] {
        c.fill(Color::WHITE, |p| rbox(p, v(x, y), v(21.0, 18.0), 6.0));
    }
    c.into_image()
}

/// On to the next level.
pub fn next_picture(color: Color) -> Image {
    let mut c = button_canvas(color);
    c.arrow(Color::WHITE, v(46.0, 96.0), v(152.0, 96.0), 24.0, 56.0);
    c.into_image()
}

/// A round button with a "go round again" arrow.
pub fn again_picture(color: Color) -> Image {
    let mut c = button_canvas(color);
    c.arc_arrow(Color::WHITE, v(96.0, 96.0), 42.0, -2.6, 1.9, 9.0, 44.0);
    c.into_image()
}

/// A pointing hand; its fingertip is at the top of the picture.
pub fn hand_picture() -> Image {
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
