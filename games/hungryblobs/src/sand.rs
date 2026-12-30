//! The ground: sand that can be rubbed away, and rock that can't. Both are
//! grids of how solid each spot is (0 to 1; the edge is at 0.5), which ramp
//! smoothly across an edge so the blob rolls smoothly and edges draw smoothly.

use bevy::math::{UVec2, Vec2};

/// The world's size, in world units, with y up and (0, 0) at bottom left.
pub const WORLD: Vec2 = Vec2::new(960.0, 720.0);
/// The width of a grid cell.
const CELL: f32 = 4.0;
const COLS: usize = 240;
const ROWS: usize = 180;
/// How many units an edge takes to go from empty to solid.
pub const RAMP: f32 = 8.0;

/// How solid a spot is, from its distance to an edge (negative inside).
fn solidity(distance: f32) -> f32 {
    (0.5 - distance / RAMP).clamp(0.0, 1.0)
}

/// Distance to a thick line with round ends, or a circle if `a == b`.
pub fn capsule(p: Vec2, a: Vec2, b: Vec2, r: f32) -> f32 {
    if a.distance_squared(b) < 1e-4 {
        kit::paint::circle(p, a, r)
    } else {
        kit::paint::segment(p, a, b, r)
    }
}

#[derive(Clone)]
pub struct Grid(Vec<f32>);

impl Grid {
    /// Solid wherever `distance` is negative.
    pub fn new(distance: impl Fn(Vec2) -> f32) -> Self {
        Self(
            (0..COLS * ROWS)
                .map(|i| solidity(distance(centre(i % COLS, i / COLS))))
                .collect(),
        )
    }

    /// How solid the grid is at `p`, blended between cells. Past the
    /// world's edge it goes on as it is at the edge.
    pub fn sample(&self, p: Vec2) -> f32 {
        let max = Vec2::new((COLS - 1) as f32, (ROWS - 1) as f32);
        let g = (p / CELL - 0.5).clamp(Vec2::ZERO, max);
        let (x0, y0) = (g.x as usize, g.y as usize);
        let (x1, y1) = ((x0 + 1).min(COLS - 1), (y0 + 1).min(ROWS - 1));
        let f = g.fract();
        let row = |y: usize| {
            let (a, b) = (self.0[y * COLS + x0], self.0[y * COLS + x1]);
            a + (b - a) * f.x
        };
        let (low, high) = (row(y0), row(y1));
        low + (high - low) * f.y
    }
}

/// How solid the cracked rocks still whole are at `p`.
fn whole(cracked: &[(Capsule, bool)], p: Vec2) -> f32 {
    cracked
        .iter()
        .filter(|(_, whole)| *whole)
        .map(|&((a, b, r), _)| solidity(capsule(p, a, b, r)))
        .fold(0.0, f32::max)
}

fn centre(col: usize, row: usize) -> Vec2 {
    Vec2::new(col as f32 + 0.5, row as f32 + 0.5) * CELL
}

/// A thick line with round ends: from, to, radius.
pub type Capsule = (Vec2, Vec2, f32);

/// Part of the world, as two corners.
pub type Area = (Vec2, Vec2);

pub struct Ground {
    pub sand: Grid,
    pub rock: Grid,
    /// Rock that something heavy can smash, and whether it's still whole.
    pub cracked: Vec<(Capsule, bool)>,
    /// Where the sand has changed since it was last drawn.
    dirty: Option<Area>,
}

impl Ground {
    pub fn new(sand: Grid, rock: Grid) -> Self {
        Self {
            sand,
            rock,
            cracked: Vec::new(),
            dirty: Some((Vec2::ZERO, WORLD)),
        }
    }

    /// Rub sand away along a line, all the way along however fast the finger
    /// moved. Says how much sand in view went, in cells. Rock stays.
    pub fn dig(&mut self, a: Vec2, b: Vec2, r: f32) -> f32 {
        let reach = Vec2::splat(r + RAMP);
        let (min, max) = (a.min(b) - reach, a.max(b) + reach);
        let cell = |p: Vec2| {
            (p / CELL)
                .clamp(Vec2::ZERO, Vec2::new(COLS as f32, ROWS as f32))
                .as_uvec2()
        };
        let (lo, hi): (UVec2, UVec2) = (cell(min), cell(max));
        let mut gone = 0.0;
        let mut changed = false;
        for row in lo.y as usize..hi.y as usize {
            for col in lo.x as usize..hi.x as usize {
                let left = 1.0 - solidity(capsule(centre(col, row), a, b, r));
                let v = &mut self.sand.0[row * COLS + col];
                if left < *v {
                    // Sand hidden behind rock goes too, but doesn't count.
                    if self.rock.0[row * COLS + col].max(whole(&self.cracked, centre(col, row)))
                        < 0.5
                    {
                        gone += *v - left;
                    }
                    changed = true;
                    *v = left;
                }
            }
        }
        if changed {
            self.dirty = Some(match self.dirty {
                Some((lo, hi)) => (lo.min(min), hi.max(max)),
                None => (min, max),
            });
        }
        gone
    }

    /// How much of a circle is ground, 0 to 1. Rock counts: nothing fits there.
    fn filled(&self, c: Vec2, r: f32) -> f32 {
        const STEP: f32 = 6.0;
        let n = (r / STEP) as i32;
        let (mut sum, mut all) = (0.0, 0.0);
        for y in -n..=n {
            for x in -n..=n {
                let d = Vec2::new(x as f32, y as f32) * STEP;
                if d.length_squared() < r * r {
                    sum += self.solid(c + d);
                    all += 1.0;
                }
            }
        }
        sum / all
    }

    /// Where to put a circle that clears `p` while taking as little ground as
    /// it can: at `p` deep in the sand, and slid towards the open by up to
    /// `slide` near an edge. Never down: things fall into what's dug below
    /// `p`, and digging above it does no harm.
    pub fn gentlest(&self, p: Vec2, r: f32, slide: f32) -> Vec2 {
        const TURNS: u32 = 8;
        const STEPS: u32 = 4;
        /// Only enough to settle ties. If sliding had to save much, a spot
        /// nearly clear wouldn't slide, and scribbling would dig ever deeper.
        const WORTH: f32 = 0.002;
        let mut best = (self.filled(p, r), p);
        if best.0 == 0.0 {
            return p;
        }
        for turn in 0..=TURNS {
            let dir = Vec2::from_angle(turn as f32 / TURNS as f32 * std::f32::consts::PI);
            for step in 1..=STEPS {
                let part = step as f32 / STEPS as f32;
                let c = p + dir * slide * part;
                let cost = self.filled(c, r) + WORTH * part;
                if cost < best.0 {
                    best = (cost, c);
                }
            }
        }
        best.1
    }

    pub fn is_rock(&self, p: Vec2) -> bool {
        self.rock.sample(p).max(whole(&self.cracked, p)) > 0.5
    }

    /// Break a cracked rock, and clear the sand behind it and just around it:
    /// a thin crust left above it would hold the blob up.
    pub fn smash(&mut self, i: usize) {
        let ((a, b, r), whole) = &mut self.cracked[i];
        *whole = false;
        let (a, b, r) = (*a, *b, *r);
        self.dig(a, b, r + 16.0);
    }

    /// How solid the ground is at `p`, sand or rock.
    pub fn solid(&self, p: Vec2) -> f32 {
        self.sand
            .sample(p)
            .max(self.rock.sample(p))
            .max(whole(&self.cracked, p))
    }

    /// The way out of the ground at `p`; zero deep inside or in the open.
    pub fn way_out(&self, p: Vec2) -> Vec2 {
        const D: f32 = 3.0;
        let slope = Vec2::new(
            self.solid(p + Vec2::X * D) - self.solid(p - Vec2::X * D),
            self.solid(p + Vec2::Y * D) - self.solid(p - Vec2::Y * D),
        );
        (-slope).normalize_or_zero()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty.is_some()
    }

    pub fn take_dirty(&mut self) -> Option<Area> {
        self.dirty.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROCK: Vec2 = Vec2::new(500.0, 300.0);

    fn ground() -> Ground {
        Ground::new(
            Grid::new(|p| p.y - 600.0),
            Grid::new(|p| capsule(p, ROCK, ROCK, 40.0)),
        )
    }

    #[test]
    fn digging_removes_sand_but_never_rock() {
        let mut g = ground();
        let sand = Vec2::new(420.0, 300.0);
        assert!(g.solid(sand) > 0.9);
        assert!(g.dig(sand, ROCK, 30.0) > 0.0);
        assert!(g.solid(sand) < 0.1);
        assert!(g.solid(ROCK) > 0.9);
        assert!(g.is_rock(ROCK) && !g.is_rock(sand));
    }

    #[test]
    fn a_fast_swipe_leaves_no_gap() {
        let mut g = ground();
        let (a, b) = (Vec2::new(50.0, 500.0), Vec2::new(900.0, 420.0));
        g.dig(a, b, 30.0);
        for i in 0..=200 {
            assert!(g.solid(a.lerp(b, i as f32 / 200.0)) < 0.1);
        }
    }

    #[test]
    fn rubbing_the_same_place_again_removes_nothing() {
        let mut g = ground();
        let p = Vec2::new(200.0, 300.0);
        g.dig(p, p, 30.0);
        g.take_dirty();
        assert_eq!(g.dig(p, p, 30.0), 0.0);
        assert!(!g.is_dirty());
    }

    #[test]
    fn rubbing_outside_the_world_is_harmless() {
        let mut g = ground();
        g.dig(Vec2::new(-300.0, -200.0), Vec2::new(-100.0, 2000.0), 30.0);
        g.dig(Vec2::splat(5000.0), Vec2::splat(6000.0), 30.0);
    }
}
