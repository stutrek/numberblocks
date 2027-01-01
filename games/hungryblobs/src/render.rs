//! Pictures, all painted at startup, and the systems that move them to match
//! the `Game`.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use kit::paint::{Canvas, arc, circle, rbox, segment, v};
use kit::rng::XorShift;
use kit::theme::{GOLD, INK};

use crate::fossils;
use crate::game::{CRITTER_R, Game, Phase};
use crate::ground::{GroundMaterial, byte_image, grid_image, update_image};
use crate::level::{self, BOULDER_R, LEVELS, Level};
use crate::physics::{HUNGRY_R, Trampoline};
use crate::sand::{Grid, RAMP, WORLD, capsule};
use crate::session::{
    AGAIN, BACK, HOME, LEAVE, NEXT, ON, PAGES, RESTART, Session, TILE, page_of, tile_at,
};

pub const SKY: Color = Color::srgb(0.66, 0.88, 0.97);
pub const SAND: Color = Color::srgb(0.96, 0.8, 0.47);
const DEEP_SAND: Color = Color::srgb(0.86, 0.47, 0.33);
/// How an outline tints the colour it's around.
const SAND_EDGE: Color = Color::srgb(0.86, 0.7, 0.6);
const SAND_LIGHT: Color = Color::srgba(1.0, 0.95, 0.68, 0.75);
/// The back of a tunnel.
const HOLLOW: Color = Color::srgb(0.55, 0.34, 0.36);
const DEEP_HOLLOW: Color = Color::srgb(0.36, 0.2, 0.34);
const SHADOW: Color = Color::srgba(0.2, 0.08, 0.2, 0.45);
/// Fossils in the sand, and in the back of a tunnel.
const BONE: Color = Color::srgb(1.0, 0.93, 0.76);
const BONE_EDGE: Color = Color::srgb(0.84, 0.7, 0.58);
const OLD_BONE: Color = Color::srgb(0.72, 0.52, 0.5);
const OLD_BONE_EDGE: Color = Color::srgb(0.8, 0.75, 0.8);
const ROCK: Color = Color::srgb(0.43, 0.42, 0.64);
const ROCK_EDGE: Color = Color::srgb(0.66, 0.64, 0.74);
const ROCK_TOP: Color = Color::srgba(0.64, 0.64, 0.86, 0.9);
/// The outline of a boulder or cracked rock.
const STONE_EDGE: Color = Color::srgb(0.28, 0.27, 0.46);
pub const ROCK_LIGHT: Color = Color::srgb(0.7, 0.72, 0.8);
const BLOB: Color = Color::srgb(0.93, 0.36, 0.5);
const BLOB_DARK: Color = Color::srgb(0.8, 0.25, 0.41);
const CREST: Color = Color::srgb(1.0, 0.82, 0.3);
const CREST_DARK: Color = Color::srgb(0.9, 0.58, 0.2);
const BLUSH: Color = Color::srgba(1.0, 0.68, 0.66, 0.8);
const TONGUE: Color = Color::srgb(1.0, 0.55, 0.6);
/// How wide the pictures of the blob's faces are.
const FACE: usize = 176;
pub const CRITTER: Color = Color::srgb(0.35, 0.78, 0.33);
/// A helium balloon, and its edge.
pub const BALLOON: Color = Color::srgb(0.98, 0.45, 0.75);
const BALLOON_DARK: Color = Color::srgb(0.8, 0.22, 0.52);
const CAP: Color = Color::srgb(0.95, 0.3, 0.22);
const CAP_DARK: Color = Color::srgb(0.75, 0.18, 0.14);
const STEM: Color = Color::srgb(0.98, 0.93, 0.82);
const SHARDS: [Color; 3] = [
    Color::srgb(0.78, 0.79, 0.94),
    Color::srgb(0.68, 0.69, 0.89),
    Color::srgb(0.6, 0.6, 0.83),
];
const BUTTON: Color = Color::srgb(0.2, 0.55, 0.9);

const BOULDER: Color = Color::srgb(0.63, 0.57, 0.58);
const GO: Color = Color::srgb(0.25, 0.7, 0.3);

/// The blob opens its mouth for a critter this near, and the critter cheers.
const NEAR: f32 = 110.0;

/// How wide the frames on the menu are.
const FRAME: f32 = 8.0;
/// In front of everything else.
const MENU_Z: f32 = 40.0;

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
    /// Happy, mid-blink.
    Blink,
    /// Mouth wide open: a critter is near.
    Open,
    /// Puzzled: stuck.
    Hmm,
    /// Big enough to smash the cracked rock.
    Mighty,
}
#[derive(Component)]
pub struct Critter(usize);
#[derive(Component)]
pub struct CritterFace {
    of: usize,
    cheering: bool,
}
/// Whose pupil this is.
#[derive(Clone, Copy)]
pub enum Looker {
    /// Looks at the nearest critter.
    Blob,
    /// These look at the blob.
    Critter(usize),
    Boulder(usize),
}
/// A pupil that moves about in the white of an eye.
#[derive(Component)]
pub struct Pupil {
    of: Looker,
    /// Where it is when it looks straight ahead, and how far it can go.
    home: Vec2,
    reach: f32,
}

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
pub struct Cracked {
    i: usize,
    /// As it was last drawn.
    whole: bool,
}
/// The light in the gaps of a cracked rock the blob can smash.
#[derive(Component)]
pub struct Glow;
/// A bit of smashed rock, flying.
#[derive(Component)]
pub struct Debris {
    speed: Vec2,
    spin: f32,
    age: f32,
}
#[derive(Component)]
pub struct Spring;
/// A mushroom's face: for bouncing, or not.
#[derive(Component)]
pub struct SpringFace(bool);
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
    /// Calm, and cheering.
    critter_faces: [Sprite; 2],
    pupil: Handle<Image>,
    shards: [Handle<Image>; 3],
    /// Dozy, and bouncing.
    spring_faces: [Sprite; 2],
    balloon: Sprite,
    spring: Sprite,
    boulder: Sprite,
    asleep: Sprite,
    awake: Sprite,
    snore: Sprite,
}
/// The picture of what's buried in the level.
#[derive(Resource)]
pub struct Buried(Handle<Image>);
/// A rectangle the size of the world, to draw the ground on.
#[derive(Resource)]
pub struct WorldMesh(Handle<Mesh>);
/// A pair of pupils for eyes on a 128-pixel face, drawn `unit` units to a
/// pixel: where the eyes are, and how big their whites and pupils are.
fn pupils(
    image: &Handle<Image>,
    of: Looker,
    unit: f32,
    eyes: [Vec2; 2],
    white: f32,
    size: f32,
) -> [impl Bundle; 2] {
    eyes.map(|eye| {
        let home = Vec2::new(eye.x - 64.0, 64.0 - eye.y) * unit;
        (
            Pupil {
                of,
                home,
                reach: (white - size - 0.5) * unit,
            },
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::splat(size * 2.0 * unit)),
                ..default()
            },
            Transform::from_translation(home.extend(0.02)),
        )
    })
}

#[derive(Component)]
pub struct Hand;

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

/// A canvas whose (0, 0) is somewhere else.
struct Shifted(Canvas, Vec2);

impl Shifted {
    fn fill(&mut self, color: Color, sdf: impl Fn(Vec2) -> f32) {
        self.0.fill(color, |p| sdf(p - self.1));
    }
}

/// The face and everything else that stays upright: a crest
/// like a baby dinosaur's, rosy
/// cheeks and a shine. Its middle is in the middle of the blob.
fn face_picture(face: Face) -> Image {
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
fn critter_face(cheering: bool) -> Image {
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

fn pupil_picture() -> Image {
    let mut c = Canvas::new(64, 64);
    c.fill(INK, |p| circle(p, v(32.0, 32.0), 30.0));
    c.fill(Color::WHITE, |p| circle(p, v(43.0, 20.0), 11.0));
    c.fill(Color::WHITE, |p| circle(p, v(21.0, 46.0), 5.5));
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
    c.fill(BALLOON_DARK, |p| circle(p, o, 63.0));
    c.fill(BALLOON, |p| circle(p, o - v(2.5, 3.5), 57.0));
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.85), |p| {
        arc(p, o, 51.0, -2.7, -2.1, 3.5).min(circle(p, o + v(-15.0, -50.0), 3.5))
    });
    c.into_image()
}

/// A mushroom facing up, its cap in the middle of a 120-unit square.
fn spring_picture() -> Image {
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
fn spring_face(bouncing: bool) -> Image {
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
fn piece(p: Vec2, middles: &[Vec2]) -> (usize, f32) {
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
fn fill_pieces(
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
fn boulder_picture() -> Image {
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

fn boulder_face(awake: bool) -> Image {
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

fn snore_picture() -> Image {
    let mut c = Canvas::new(64, 64);
    let o = v(32.0, 32.0);
    c.fill(Color::srgba(0.8, 0.94, 1.0, 0.6), |p| circle(p, o, 30.0));
    c.fill(Color::WHITE, |p| circle(p, o, 28.0).abs() - 2.0);
    c.into_image()
}

/// Cracked rock lying flat, `long` units between its round ends: loose
/// shards, and the glow between them for when the blob could smash it.
fn cracked_pictures(long: f32, r: f32) -> [Image; 2] {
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

/// A bit of smashed rock.
fn shard_picture(kind: usize) -> Image {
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
    mut meshes: ResMut<Assets<Mesh>>,
    mut grounds: ResMut<Assets<GroundMaterial>>,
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

    let back = images.add(grid_image(&level::backdrop()));
    let sand = images.add(grid_image(&game.ground.sand));
    let empty = vec![0; (fossils::SIZE.x * fossils::SIZE.y) as usize];
    let buried = images.add(byte_image(fossils::SIZE, empty));
    commands.insert_resource(Buried(buried.clone()));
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
    let pupil = images.add(pupil_picture());
    let shards = [0, 1, 2].map(|kind| images.add(shard_picture(kind)));
    let mut picture = |image: Image, size: Vec2| Sprite {
        image: images.add(image),
        custom_size: Some(size),
        ..default()
    };
    let middle = |z: f32| Transform::from_translation((WORLD / 2.0).extend(z));

    let world = meshes.add(Rectangle::from_size(WORLD));
    commands.spawn((
        Mesh2d(world.clone()),
        MeshMaterial2d(
            grounds.add(
                GroundMaterial::new(back, HOLLOW, DEEP_HOLLOW, Color::WHITE, SHADOW)
                    .under(sand.clone())
                    .with_fossils(buried.clone(), OLD_BONE, OLD_BONE_EDGE),
            ),
        ),
        middle(0.0),
    ));
    commands.spawn((
        SandPicture(sand.clone()),
        Mesh2d(world.clone()),
        MeshMaterial2d(
            grounds.add(
                GroundMaterial::new(sand, SAND, DEEP_SAND, SAND_EDGE, SAND_LIGHT)
                    .with_fossils(buried, BONE, BONE_EDGE),
            ),
        ),
        middle(1.0),
    ));
    commands.insert_resource(WorldMesh(world));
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
    let faces = [
        Face::Happy,
        Face::Blink,
        Face::Open,
        Face::Hmm,
        Face::Mighty,
    ]
    .map(|f| (f, picture(face_picture(f), size * FACE as f32 / 128.0)));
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
                let mut it = blob.spawn((face, sprite, Transform::from_xyz(0.0, 0.0, 0.1)));
                if face != Face::Blink {
                    let eyes = [v(43.0, 50.0), v(85.0, 50.0)];
                    for p in pupils(&pupil, Looker::Blob, 1.0 / 64.0, eyes, 18.0, 11.0) {
                        it.with_child(p);
                    }
                }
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
        critter_faces: [false, true]
            .map(|cheering| picture(critter_face(cheering), Vec2::splat(CRITTER_R * 2.4))),
        pupil,
        shards,
        spring_faces: [false, true]
            .map(|bouncing| picture(spring_face(bouncing), Vec2::splat(120.0))),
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
    mut grounds: ResMut<Assets<GroundMaterial>>,
    world: Res<WorldMesh>,
    buried: Res<Buried>,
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
    if let Some(mut image) = images.get_mut(&buried.0) {
        image.data = Some(fossils::paint(&game, session.index));
    }
    let rock = images.add(grid_image(&game.ground.rock));
    let mut picture = |image: Image, size: Vec2| Sprite {
        image: images.add(image),
        custom_size: Some(size),
        ..default()
    };
    let at = |p: Vec2, z: f32| Transform::from_translation(p.extend(z));
    commands.spawn((
        LevelPicture,
        Rock,
        Mesh2d(world.0.clone()),
        MeshMaterial2d(grounds.add(GroundMaterial::new(rock, ROCK, ROCK, ROCK_EDGE, ROCK_TOP))),
        at(WORLD / 2.0, 2.0),
    ));
    for (i, &c) in game.level.critters.iter().enumerate() {
        let (Wobble(frames, _), sprite) = &art.critter;
        commands
            .spawn((
                LevelPicture,
                Critter(i),
                Wobble(frames.clone(), i * 11),
                sprite.clone(),
                at(c, 3.0),
            ))
            .with_children(|critter| {
                for cheering in [false, true] {
                    critter.spawn((
                        CritterFace { of: i, cheering },
                        art.critter_faces[cheering as usize].clone(),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    ));
                }
                let (unit, eyes) = (CRITTER_R * 2.4 / 128.0, [v(52.0, 62.0), v(76.0, 62.0)]);
                for p in pupils(&art.pupil, Looker::Critter(i), unit, eyes, 11.0, 7.0) {
                    critter.spawn(p);
                }
            });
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
        let size = Vec2::new(long + 2.0 * r, 2.0 * r);
        let [shards, glow] = cracked_pictures(long, r);
        commands
            .spawn((
                LevelPicture,
                Cracked { i, whole: true },
                picture(shards, size),
                at((a + b) / 2.0, 2.1).with_rotation(Quat::from_rotation_z((b - a).to_angle())),
            ))
            .with_child((
                Glow,
                picture(glow, size),
                Transform::from_xyz(0.0, 0.0, 0.01),
            ));
    }
    for t in game.level.trampolines {
        commands
            .spawn((
                LevelPicture,
                Spring,
                art.spring.clone(),
                // Behind the rock, which hides the foot of its stem.
                at(t.at, 1.5).with_rotation(Quat::from_rotation_arc_2d(Vec2::Y, t.facing())),
            ))
            .with_children(|spring| {
                for bouncing in [false, true] {
                    spring.spawn((
                        SpringFace(bouncing),
                        art.spring_faces[bouncing as usize].clone(),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    ));
                }
            });
    }
    for (i, &p) in game.level.boulders.iter().enumerate() {
        commands
            .spawn((LevelPicture, Boulder(i), at(p, 2.8), Visibility::default()))
            .with_children(|b| {
                b.spawn((BoulderSkin(i), art.boulder.clone()));
                let front = Transform::from_xyz(0.0, 0.0, 0.05);
                b.spawn((BoulderFace::Asleep(i), art.asleep.clone(), front));
                let mut awake = b.spawn((BoulderFace::Awake(i), art.awake.clone(), front));
                let (unit, eyes) = (BOULDER_R / 64.0, [v(44.0, 56.0), v(84.0, 56.0)]);
                for p in pupils(&art.pupil, Looker::Boulder(i), unit, eyes, 15.0, 8.0) {
                    awake.with_child(p);
                }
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

/// Cracked rock flies to bits when it's smashed. When the blob is big enough
/// to do it, it shivers and light shows through its gaps.
pub fn draw_cracked(
    mut commands: Commands,
    time: Res<Time>,
    mood: Res<Mood>,
    game: Res<Game>,
    art: Res<Art>,
    mut rocks: Query<(&mut Cracked, &mut Transform, &mut Visibility), Without<Glow>>,
    mut glows: Query<(&mut Sprite, &mut Visibility), With<Glow>>,
) {
    let t = time.elapsed_secs();
    let strong = game.is_strong();
    for (mut c, mut at, mut shown) in &mut rocks {
        let ((a, b, r), whole) = game.ground.cracked[c.i];
        show(&mut shown, whole);
        if c.whole && !whole {
            let mut rng = XorShift::new(0x5A5A + c.i as u32);
            let count = (a.distance(b) / 7.0) as usize + 6;
            for k in 0..count {
                let side = Vec2::new(rng.signed(), rng.signed()) * r * 0.6;
                let from = a.lerp(b, (k as f32 + 0.5) / count as f32) + side;
                let size = r * (0.8 + 0.8 * rng.unit());
                commands.spawn((
                    LevelPicture,
                    Debris {
                        speed: Vec2::new(rng.signed() * 170.0, 90.0 + 210.0 * rng.unit()),
                        spin: rng.signed() * 9.0,
                        age: 0.0,
                    },
                    Sprite {
                        image: art.shards[k % 3].clone(),
                        custom_size: Some(Vec2::splat(size)),
                        ..default()
                    },
                    Transform::from_translation(from.extend(5.0)),
                ));
            }
        }
        if c.whole != whole {
            c.whole = whole;
        }
        let mut shift = (mood.rock * 25.0).sin() * 5.0 * mood.rock;
        if strong {
            shift += (t * 40.0).sin() * 1.5;
        }
        at.translation.x = (a.x + b.x) / 2.0 + shift;
    }
    for (mut sprite, mut shown) in &mut glows {
        show(&mut shown, strong);
        if strong {
            sprite.color = Color::WHITE.with_alpha(0.8 + 0.2 * (t * 5.0).sin());
        }
    }
}

/// Bits of smashed rock tumble, fall and fade. They're only for show.
pub fn draw_debris(
    mut commands: Commands,
    time: Res<Time>,
    mut bits: Query<(Entity, &mut Debris, &mut Transform, &mut Sprite)>,
) {
    const LIFE: f32 = 1.1;
    let dt = time.delta_secs();
    for (e, mut bit, mut at, mut sprite) in &mut bits {
        bit.age += dt;
        if bit.age > LIFE {
            commands.entity(e).try_despawn();
            continue;
        }
        bit.speed.y -= 800.0 * dt;
        at.translation += (bit.speed * dt).extend(0.0);
        at.rotate_z(bit.spin * dt);
        sprite.color = Color::WHITE.with_alpha(((LIFE - bit.age) / 0.35).min(1.0));
    }
}

/// Trampolines squash and stretch when something bounces, and enjoy it.
pub fn draw_trampolines(
    time: Res<Time>,
    mut mood: ResMut<Mood>,
    mut springs: Query<&mut Transform, With<Spring>>,
    mut faces: Query<(&SpringFace, &mut Visibility)>,
) {
    mood.boing = (mood.boing - time.delta_secs() * 1.8).max(0.0);
    let squash = (mood.boing * 22.0).sin() * 0.25 * mood.boing;
    for mut at in &mut springs {
        at.scale = Vec3::new(1.0 + squash, 1.0 - squash, 1.0);
    }
    for (face, mut shown) in &mut faces {
        show(&mut shown, face.0 == (mood.boing > 0.0));
    }
}

/// Everyone's eyes: the blob watches the nearest critter, and the rest watch
/// the blob.
pub fn draw_pupils(time: Res<Time>, game: Res<Game>, mut pupils: Query<(&Pupil, &mut Transform)>) {
    /// Nearer than this, they look less far to the side.
    const CLOSE: f32 = 50.0;
    let blob = game.blob.pos;
    let food = game
        .left()
        .min_by(|a, b| a.distance(blob).total_cmp(&b.distance(blob)));
    let ease = (time.delta_secs() * 9.0).min(1.0);
    for (pupil, mut at) in &mut pupils {
        let look = match pupil.of {
            Looker::Blob => food.map_or(Vec2::ZERO, |f| f - blob),
            Looker::Critter(i) => blob - game.critters[i].body.pos,
            Looker::Boulder(i) => blob - game.boulders[i].body.pos,
        };
        let to = pupil.home + (look / CLOSE).clamp_length_max(1.0) * pupil.reach;
        let now = at.translation.truncate();
        at.translation = now.lerp(to, ease).extend(at.translation.z);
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
    {
        update_image(&mut image, &game.ground.sand, area);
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

    let near = game.left().any(|c| c.distance(pos) < NEAR);
    let now = if near {
        Face::Open
    } else if game.stuck() {
        Face::Hmm
    } else if game.is_strong() && game.ground.cracked.iter().any(|c| c.1) {
        Face::Mighty
    } else if (t / 3.7).fract() < 0.04 {
        Face::Blink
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
    mut critters: Query<(&Critter, &mut Transform, &mut Visibility), Without<CritterFace>>,
    mut faces: Query<(&CritterFace, &mut Visibility)>,
) {
    let cheers = |i: usize| game.critters[i].body.pos.distance(game.blob.pos) < NEAR;
    for (face, mut shown) in &mut faces {
        show(&mut shown, face.cheering == cheers(face.of));
    }
    for (c, mut at, mut shown) in &mut critters {
        show(&mut shown, !game.eaten[c.0]);
        let t = time.elapsed_secs() * 2.5 + c.0 as f32 * 2.0;
        let critter = &game.critters[c.0];
        let pos = critter
            .last_pos
            .lerp(critter.body.pos, fixed.overstep_fraction());
        at.translation = pos.extend(at.translation.z);
        at.rotation = Quat::from_rotation_z((t * 0.7).sin() * 0.12);
        let hop = if cheers(c.0) {
            0.05 * (t * 5.0).sin()
        } else {
            0.0
        };
        at.scale = Vec3::new(1.0 - hop, 1.0 + hop, 1.0);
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
