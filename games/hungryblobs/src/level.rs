//! What a level is made of. The levels themselves are in `levels.rs`.

use bevy::math::{Vec2, vec2};

pub use crate::levels::LEVELS;
use crate::physics::{HUNGRY_R, Trampoline};
use crate::sand::{Area, Capsule, Grid, Ground, WORLD, capsule};

#[derive(Clone, Copy)]
pub struct Level {
    /// Never shown. Progress is saved under it, so it can't change.
    pub name: &'static str,
    /// Where the blob starts, in a hollow.
    pub start: Vec2,
    pub critters: &'static [Vec2],
    /// Which critters are in helium balloons, by their place in `critters`.
    pub balloons: &'static [usize],
    pub rocks: &'static [Capsule],
    /// Rock that a big blob or a falling boulder can smash.
    pub cracked: &'static [Capsule],
    pub trampolines: &'static [Trampoline],
    /// Where sleepy boulders start.
    pub boulders: &'static [Vec2],
    /// Water, filling whatever is open in these areas.
    pub water: &'static [Area],
    /// Caves that are there from the start.
    pub caves: &'static [Capsule],
    /// The rub the hint hand shows.
    pub hint: (Vec2, Vec2),
}

impl Level {
    /// Plain sand, to build a level from.
    pub const EMPTY: Self = Self {
        name: "",
        start: Vec2::ZERO,
        critters: &[],
        balloons: &[],
        rocks: &[],
        cracked: &[],
        trampolines: &[],
        boulders: &[],
        water: &[],
        caves: &[],
        hint: (Vec2::ZERO, Vec2::ZERO),
    };
}

pub const BOULDER_R: f32 = 30.0;

/// The hollows things start in fit snugly. Being smaller than a rub matters:
/// from a roomy one, a rub that's a little high leaves a lip that keeps the
/// blob in.
const BLOB_HOLLOW: f32 = HUNGRY_R + 2.0;
const CRITTER_HOLLOW: f32 = 31.0;

/// How thick the rock at each side is.
pub const WALL: f32 = 14.0;

/// How far above the sand's wavy top `p` is.
fn above_top(p: Vec2) -> f32 {
    p.y - (606.0 + 8.0 * (p.x / 80.0).sin())
}

/// The ground before anything was hollowed out, to draw behind the sand.
pub fn backdrop() -> Grid {
    Grid::new(above_top)
}

impl Level {
    pub fn ground(&self) -> Ground {
        let round = |c: &Vec2, r: f32| (*c, *c, r);
        let holes: Vec<Capsule> = self
            .critters
            .iter()
            .map(|c| round(c, CRITTER_HOLLOW))
            .chain([round(&self.start, BLOB_HOLLOW)])
            // A snug fit, so a boulder stays asleep until it's dug out.
            .chain(self.boulders.iter().map(|c| round(c, BOULDER_R)))
            .chain(self.caves.iter().copied())
            .collect();
        let sand = Grid::new(|p| {
            holes
                .iter()
                .map(|&(a, b, r)| -capsule(p, a, b, r))
                .fold(above_top(p), f32::max)
        });
        // Rock also walls in the sides and the bottom, so nothing gets out.
        let frame = [
            (Vec2::ZERO, vec2(0.0, WORLD.y), WALL),
            (vec2(WORLD.x, 0.0), WORLD, WALL),
            (Vec2::ZERO, vec2(WORLD.x, 0.0), 40.0),
        ];
        let rock = Grid::new(|p| {
            self.rocks
                .iter()
                .chain(&frame)
                .map(|&(a, b, r)| capsule(p, a, b, r))
                .fold(f32::MAX, f32::min)
        });
        let mut ground = Ground::new(sand, rock);
        ground.cracked = self.cracked.iter().map(|&c| (c, true)).collect();
        ground
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_differ() {
        for (i, l) in LEVELS.iter().enumerate() {
            assert!(LEVELS[..i].iter().all(|k| k.name != l.name), "{}", l.name);
        }
    }

    #[test]
    fn nothing_starts_in_rock_or_off_the_edge() {
        for l in &LEVELS {
            let ground = l.ground();
            let room = l
                .critters
                .iter()
                .map(|&c| (c, crate::game::CRITTER_R))
                .chain([(l.start, HUNGRY_R)])
                .chain(l.boulders.iter().map(|&b| (b, BOULDER_R)));
            for (c, r) in room {
                assert!(above_top(c) < -r, "{}: {c} pokes out of the top", l.name);
                for i in 0..16 {
                    let p = c + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_8) * r;
                    assert!(!ground.is_rock(p), "{}: {c} is in rock", l.name);
                }
            }
        }
    }
}
