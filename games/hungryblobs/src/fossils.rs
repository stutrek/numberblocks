//! Old bones in the sand, just to look at: each level hides a dinosaur and a
//! few smaller things, in sand that starts out whole. They're painted as
//! distances (like the ground, 0.5 at the edge), so the shader can draw them
//! crisply, and they carry on into the back of a tunnel dug through them.

use bevy::math::{Rot2, UVec2, Vec2};
use kit::paint::{circle, rbox, segment, v};
use kit::rng::XorShift;

use crate::game::Game;
use crate::sand::{Ground, WORLD};

/// The picture's size: a world unit to a pixel, bottom row first.
pub const SIZE: UVec2 = UVec2::new(960, 720);
/// World units from no bone to all bone, across its edge.
const SOFT: f32 = 4.0;

struct Fossil {
    /// Half its width and height.
    half: Vec2,
    /// Distance to its bones, from its middle, y up.
    shape: fn(Vec2) -> f32,
}

/// The big ones, of which a level has one if there's room.
const BIG: [Fossil; 3] = [
    Fossil {
        half: Vec2::new(122.0, 66.0),
        shape: long_neck,
    },
    Fossil {
        half: Vec2::new(104.0, 66.0),
        shape: rex,
    },
    Fossil {
        half: Vec2::new(58.0, 46.0),
        shape: three_horns,
    },
];
const SMALL: [Fossil; 4] = [
    Fossil {
        half: Vec2::new(25.0, 25.0),
        shape: ammonite,
    },
    Fossil {
        half: Vec2::new(44.0, 19.0),
        shape: fish,
    },
    Fossil {
        half: Vec2::new(30.0, 11.0),
        shape: bone,
    },
    Fossil {
        half: Vec2::new(38.0, 18.0),
        shape: fern,
    },
];

/// The nearest of some lines, each from, to, and radius.
fn lines(p: Vec2, all: &[(f32, f32, f32, f32, f32)]) -> f32 {
    all.iter()
        .map(|&(ax, ay, bx, by, r)| segment(p, v(ax, ay), v(bx, by), r))
        .fold(f32::MAX, f32::min)
}

/// A backbone: a thin line through the points, with a bead every few units,
/// its radius going from `from` to `to`.
fn backbone(p: Vec2, points: &[(f32, f32)], from: f32, to: f32) -> f32 {
    const GAP: f32 = 8.0;
    let at = |i: usize| v(points[i].0, points[i].1);
    let whole: f32 = (1..points.len()).map(|i| at(i - 1).distance(at(i))).sum();
    let (mut d, mut gone, mut next) = (f32::MAX, 0.0, 0.0);
    for i in 1..points.len() {
        let (a, b) = (at(i - 1), at(i));
        let long = a.distance(b);
        d = d.min(segment(p, a, b, 1.3));
        while next <= gone + long {
            let bead = a.lerp(b, (next - gone) / long);
            d = d.min(circle(p, bead, from + (to - from) * next / whole));
            next += GAP;
        }
        gone += long;
    }
    d
}

/// Ribs hanging from a line, bent like brackets and shorter at the ends.
fn ribs(p: Vec2, from: Vec2, to: Vec2, count: u32, long: f32) -> f32 {
    (0..count)
        .map(|i| {
            let t = i as f32 / (count - 1) as f32;
            let top = from.lerp(to, t);
            let long = long * (0.55 + 0.45 * (t * std::f32::consts::PI).sin());
            let knee = top + v(5.0, -long * 0.55);
            segment(p, top, knee, 1.7).min(segment(p, knee, top + v(1.0, -long), 1.5))
        })
        .fold(f32::MAX, f32::min)
}

pub fn long_neck(p: Vec2) -> f32 {
    long_neck_with(p, LOOKING_UP, v(-113.0, 48.0), v(-101.0, 53.0))
}

/// With its head on the ground, ready to toss something.
pub fn long_neck_down(p: Vec2) -> f32 {
    long_neck_with(p, HEAD_DOWN, v(-112.0, -46.0), v(-98.0, -38.0))
}

const LOOKING_UP: [(f32, f32); 3] = [(-98.0, 50.0), (-84.0, 42.0), (-70.0, 24.0)];
const HEAD_DOWN: [(f32, f32); 3] = [(-94.0, -34.0), (-84.0, -18.0), (-70.0, 2.0)];

fn long_neck_with(p: Vec2, neck: [(f32, f32); 3], nose: Vec2, brow: Vec2) -> f32 {
    let spine = [
        neck[0],
        neck[1],
        neck[2],
        (-52.0, 10.0),
        (-28.0, 12.0),
        (0.0, 16.0),
        (26.0, 10.0),
        (54.0, -6.0),
        (84.0, -20.0),
        (118.0, -22.0),
    ];
    let head = segment(p, nose, brow, 6.5).max(-circle(p, brow + v(-1.0, 0.5), 2.6));
    let legs = lines(
        p,
        &[
            (-44.0, 8.0, -49.0, -22.0, 3.8),
            (-49.0, -22.0, -44.0, -54.0, 3.0),
            (-44.0, -56.0, -52.0, -57.0, 3.4),
            (-32.0, 8.0, -27.0, -20.0, 3.0),
            (-27.0, -20.0, -28.0, -50.0, 2.4),
            (18.0, 10.0, 11.0, -20.0, 4.4),
            (11.0, -20.0, 20.0, -54.0, 3.2),
            (20.0, -56.0, 11.0, -57.0, 3.6),
            (28.0, 6.0, 35.0, -20.0, 3.2),
            (35.0, -20.0, 36.0, -50.0, 2.6),
        ],
    );
    backbone(p, &spine, 3.2, 1.4).min(head).min(legs).min(ribs(
        p,
        v(-26.0, 11.0),
        v(8.0, 14.0),
        6,
        34.0,
    ))
}

/// A big head on its left, tiny arms, and a tail held out.
pub fn rex(p: Vec2) -> f32 {
    let spine = [
        (-58.0, 34.0),
        (-46.0, 22.0),
        (-28.0, 16.0),
        (-4.0, 16.0),
        (16.0, 10.0),
        (44.0, 10.0),
        (72.0, 18.0),
        (100.0, 30.0),
    ];
    let skull = rbox(p, v(-76.0, 45.0), v(22.0, 11.0), 8.0)
        .max(-circle(p, v(-65.0, 48.0), 4.0))
        .max(-circle(p, v(-81.0, 47.0), 2.8));
    let jaw = lines(p, &[(-58.0, 32.0, -92.0, 25.0, 3.4)]);
    // Teeth between the two.
    let teeth = (0..5)
        .map(|i| {
            let x = -93.0 + i as f32 * 6.5;
            segment(p, v(x, 34.0), v(x, 31.0), 1.5)
        })
        .fold(f32::MAX, f32::min);
    let legs = lines(
        p,
        &[
            (-32.0, 4.0, -44.0, -2.0, 1.9),
            (-44.0, -2.0, -50.0, 5.0, 1.6),
            (14.0, 8.0, -4.0, -18.0, 4.8),
            (-4.0, -18.0, 12.0, -38.0, 3.4),
            (12.0, -38.0, 4.0, -58.0, 2.8),
            (4.0, -60.0, -10.0, -61.0, 2.8),
            (20.0, 6.0, 32.0, -18.0, 3.6),
            (32.0, -18.0, 44.0, -36.0, 2.8),
            (44.0, -36.0, 38.0, -58.0, 2.4),
            (38.0, -60.0, 26.0, -61.0, 2.4),
        ],
    );
    backbone(p, &spine, 3.4, 1.3)
        .min(skull)
        .min(jaw)
        .min(teeth)
        .min(legs)
        .min(ribs(p, v(-30.0, 15.0), v(-4.0, 15.0), 5, 27.0))
}

/// A triceratops's skull: a frill with holes, two long horns and a short one.
fn three_horns(p: Vec2) -> f32 {
    let frill = circle(p, v(24.0, 10.0), 30.0)
        .max(-circle(p, v(36.0, 20.0), 6.5))
        .max(-circle(p, v(38.0, 0.0), 5.5));
    // A groove between the frill and the face.
    let face = segment(p, v(4.0, -4.0), v(-32.0, -20.0), 15.0).min(segment(
        p,
        v(-32.0, -22.0),
        v(-48.0, -33.0),
        6.0,
    ));
    let horns = [
        (v(-4.0, 10.0), v(-34.0, 38.0)),
        (v(8.0, 16.0), v(-14.0, 42.0)),
        (v(-38.0, -10.0), v(-46.0, 4.0)),
    ]
    .into_iter()
    .map(|(a, b)| {
        // Thinner towards the point.
        let t = ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0.0, 1.0);
        p.distance(a.lerp(b, t)) - 5.0 * (1.0 - 0.75 * t)
    })
    .fold(f32::MAX, f32::min);
    frill
        .max(2.0 - face)
        .min(face)
        .max(2.0 - horns)
        .min(horns)
        .max(-circle(p, v(-6.0, -4.0), 4.5))
        .max(-segment(p, v(-22.0, -27.0), v(-46.0, -33.0), 1.4))
}

/// A whole triceratops: the skull, on a low, sturdy body.
pub fn horned(p: Vec2) -> f32 {
    const SIZE: f32 = 0.74;
    let skull = three_horns((p - v(-58.0, 8.0)) / SIZE) * SIZE;
    let spine = [
        (-34.0, 12.0),
        (-14.0, 20.0),
        (14.0, 22.0),
        (38.0, 14.0),
        (64.0, -2.0),
        (96.0, -16.0),
    ];
    let legs = lines(
        p,
        &[
            (-22.0, 12.0, -30.0, -16.0, 5.0),
            (-30.0, -16.0, -25.0, -44.0, 4.0),
            (-25.0, -46.0, -33.0, -47.0, 3.6),
            (-10.0, 10.0, -8.0, -16.0, 3.8),
            (-8.0, -16.0, -10.0, -44.0, 3.0),
            (34.0, 12.0, 24.0, -12.0, 5.4),
            (24.0, -12.0, 34.0, -44.0, 4.2),
            (34.0, -46.0, 25.0, -47.0, 3.8),
            (44.0, 8.0, 50.0, -14.0, 3.8),
            (50.0, -14.0, 52.0, -42.0, 3.0),
        ],
    );
    let body = backbone(p, &spine, 3.8, 1.5).min(legs).min(ribs(
        p,
        v(-12.0, 19.0),
        v(24.0, 19.0),
        6,
        36.0,
    ));
    body.max(2.0 - skull).min(skull)
}

/// A spiral shell, its turns marked by a groove, with notches around the
/// outside.
fn ammonite(p: Vec2) -> f32 {
    use std::f32::consts::{PI, TAU};
    /// How much wider each turn of the spiral is than the one before.
    const GROW: f32 = 1.9;
    // From 0 to 1 around the shell, starting at its mouth.
    let turn = p.to_angle().rem_euclid(TAU) / TAU;
    let edge = |t: f32| 25.0 * GROW.powf(t - 1.0);
    let r = p.length();
    let groove = (0..3)
        .map(|i| (r - edge(turn - i as f32)).abs())
        .skip(1)
        .fold(f32::MAX, f32::min);
    let notch = ((p.to_angle() * 8.0 / PI).rem_euclid(1.0) - 0.5).abs() * r * PI / 8.0;
    let outside = edge(turn) - r;
    (r - edge(turn))
        .max(1.3 - groove)
        .max((1.0 - notch).min(4.5 - outside))
}

fn fish(p: Vec2) -> f32 {
    let head = circle(p, v(-30.0, 0.0), 11.0).max(-circle(p, v(-33.0, 3.0), 2.5));
    let bones = (0..6)
        .map(|i| {
            let x = -14.0 + i as f32 * 7.0;
            let long = 14.0 - i as f32 * 1.7;
            segment(p, v(x, 0.0), v(x + 5.0, long), 1.4).min(segment(
                p,
                v(x, 0.0),
                v(x + 5.0, -long),
                1.4,
            ))
        })
        .fold(f32::MAX, f32::min);
    let rest = [
        (-20.0, 0.0, 32.0, 0.0, 1.9),
        (32.0, 0.0, 42.0, 11.0, 2.2),
        (32.0, 0.0, 42.0, -11.0, 2.2),
        (33.0, 0.0, 39.0, 0.0, 1.8),
    ];
    head.min(bones).min(lines(p, &rest))
}

fn bone(p: Vec2) -> f32 {
    let end = Vec2::new(p.x.abs(), p.y.abs());
    segment(p, v(-20.0, 0.0), v(20.0, 0.0), 4.0).min(circle(end, v(23.0, 4.6), 5.6))
}

/// A frond, its leaves shorter towards the tip.
fn fern(p: Vec2) -> f32 {
    let leaves = (0..7)
        .map(|i| {
            let (x, long) = (-20.0 + i as f32 * 7.5, 15.0 - i as f32 * 1.9);
            // The same on both sides.
            segment(
                v(p.x, p.y.abs()),
                v(x, 0.0),
                v(x + long * 0.6, long),
                2.4 - i as f32 * 0.15,
            )
        })
        .fold(f32::MAX, f32::min);
    leaves.min(segment(p, v(-36.0, 0.0), v(34.0, 0.0), 1.5))
}

/// A fossil in its place.
struct Buried {
    fossil: &'static Fossil,
    at: Vec2,
    turn: Rot2,
    flip: bool,
}

impl Buried {
    fn distance(&self, p: Vec2) -> f32 {
        let mut local = self.turn.inverse() * (p - self.at);
        if self.flip {
            local.x = -local.x;
        }
        (self.fossil.shape)(local)
    }

    /// How much of the space around it is plain sand.
    fn hidden(&self, ground: &Ground) -> f32 {
        let (mut good, mut all) = (0, 0);
        for y in -4..=4 {
            for x in -4..=4 {
                let local = Vec2::new(x as f32, y as f32) / 4.0 * (self.fossil.half + 8.0);
                let p = self.at + self.turn * local;
                all += 1;
                if ground.sand.sample(p) > 0.95 && !ground.is_rock(p) {
                    good += 1;
                }
            }
        }
        good as f32 / all as f32
    }
}

/// Choose what's buried in a level, and where: the same every time.
fn bury(game: &Game, level: usize) -> Vec<Buried> {
    const TRIES: u32 = 400;
    const MOST: usize = 5;
    let mut rng = XorShift::new(0xD1_05A0 + level as u32 * 7919);
    for _ in 0..8 {
        rng.next_u32();
    }
    let mut found: Vec<Buried> = Vec::new();
    let mut place = |fossil: &'static Fossil, need: f32, tilt: f32| {
        let mut best: Option<(f32, Buried)> = None;
        for _ in 0..TRIES {
            let b = Buried {
                fossil,
                at: Vec2::new(rng.unit() * WORLD.x, 50.0 + rng.unit() * 520.0),
                turn: Rot2::radians(rng.signed() * tilt),
                flip: rng.unit() < 0.5,
            };
            let clear = found.iter().all(|o| {
                ((b.at - o.at).abs() - b.fossil.half - o.fossil.half).max_element() > 24.0
            });
            let sleepers = game
                .level
                .dinos
                .iter()
                .all(|d| ((b.at - d.at).abs() - b.fossil.half - d.half()).max_element() > 16.0);
            let worms = game.worms.iter().all(|w| {
                let near = b.fossil.half.max_element() + 20.0;
                w.trip
                    .dots(20.0)
                    .iter()
                    .all(|(_, p)| p.distance(b.at) > near)
            });
            let stems = game.level.trampolines.iter().all(|t| {
                segment(b.at, t.at, t.at - t.facing() * 60.0, 0.0) > b.fossil.half.max_element()
            });
            let hidden = b.hidden(&game.ground);
            if clear
                && stems
                && sleepers
                && worms
                && hidden >= need
                && best.as_ref().is_none_or(|(h, _)| hidden > *h)
            {
                best = Some((hidden, b));
            }
        }
        best.map(|(_, b)| found.push(b)).is_some()
    };
    for i in 0..BIG.len() {
        // One that wakes up is enough.
        if !game.level.dinos.is_empty() {
            break;
        }
        if place(&BIG[(level + i) % BIG.len()], 0.88, 0.2) {
            break;
        }
    }
    for i in 0..MOST - 1 {
        place(&SMALL[(level + i) % SMALL.len()], 0.99, 0.6);
    }
    found
}

/// Paint a level's fossils, a byte to a pixel.
pub fn paint(game: &Game, level: usize) -> Vec<u8> {
    let mut data = vec![0; (SIZE.x * SIZE.y) as usize];
    let scale = WORLD / SIZE.as_vec2();
    for b in bury(game, level) {
        let reach = b.fossil.half.length() + SOFT;
        let lo = ((b.at - reach) / scale).max(Vec2::ZERO).as_uvec2();
        let hi = ((b.at + reach) / scale).ceil().as_uvec2().min(SIZE);
        for y in lo.y..hi.y {
            for x in lo.x..hi.x {
                let p = (Vec2::new(x as f32, y as f32) + 0.5) * scale;
                let v = (0.5 - b.distance(p) / SOFT).clamp(0.0, 1.0);
                let to = &mut data[(y * SIZE.x + x) as usize];
                *to = (*to).max((v * 255.0) as u8);
            }
        }
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::LEVELS;

    #[test]
    fn every_level_hides_some_fossils() {
        for (i, level) in LEVELS.iter().enumerate() {
            let found = bury(&Game::new(level), i);
            assert!(found.len() >= 2, "{}: {}", level.name, found.len());
        }
    }
}
