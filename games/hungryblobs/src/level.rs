//! What a level is made of.

use bevy::math::{Vec2, vec2};

use crate::sand::{Grid, Ground, WORLD, capsule};

/// A thick line with round ends: from, to, radius.
pub type Capsule = (Vec2, Vec2, f32);

pub struct Level {
    /// Where the blob starts, in a hollow.
    pub start: Vec2,
    pub critters: &'static [Vec2],
    pub rocks: &'static [Capsule],
    /// The rub the hint hand shows.
    pub hint: (Vec2, Vec2),
}

/// A gentle zigzag of critters down to the right. A rock sits on the straight
/// line between the first two, so the player learns to go around:
/// over the top, or underneath once the blob is up against it.
pub const FIRST: Level = Level {
    start: vec2(170.0, 520.0),
    critters: &[vec2(350.0, 420.0), vec2(590.0, 290.0), vec2(800.0, 140.0)],
    rocks: &[(vec2(430.0, 352.0), vec2(480.0, 334.0), 20.0)],
    hint: (vec2(190.0, 510.0), vec2(350.0, 420.0)),
};

/// Hollows are a bit bigger than what's in them.
const HOLLOW: f32 = 38.0;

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
        let sand = Grid::new(|p| {
            self.critters
                .iter()
                .chain([&self.start])
                .map(|&c| -capsule(p, c, c, HOLLOW))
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
        Ground::new(sand, rock)
    }
}
