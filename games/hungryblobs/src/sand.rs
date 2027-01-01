//! The ground: sand that can be rubbed away, and rock that can't. Both are
//! grids of how solid each spot is (0 to 1; the edge is at 0.5), which ramp
//! smoothly across an edge so the blob rolls smoothly and edges draw smoothly.

use bevy::math::{UVec2, Vec2};

/// The world's size, in world units, with y up and (0, 0) at bottom left.
pub const WORLD: Vec2 = Vec2::new(960.0, 720.0);
/// The width of a grid cell.
pub const CELL: f32 = 4.0;
pub const COLS: usize = 240;
pub const ROWS: usize = 180;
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
    /// How many cells across and up.
    pub const SIZE: UVec2 = UVec2::new(COLS as u32, ROWS as u32);

    /// Solid wherever `distance` is negative.
    pub fn new(distance: impl Fn(Vec2) -> f32) -> Self {
        Self(
            (0..COLS * ROWS)
                .map(|i| solidity(distance(centre(i % COLS, i / COLS))))
                .collect(),
        )
    }

    /// Write the cells in an area to a picture, 0 to 255, bottom row first.
    /// Each is blended with those around it, so the grid's steps don't show as
    /// ripples along a gentle slope. That moves an edge by a fraction of a unit.
    pub fn write(&self, data: &mut [u8], area: Area) {
        let cell = |p: Vec2| p.clamp(Vec2::ZERO, Self::SIZE.as_vec2()).as_uvec2();
        let (lo, hi) = (
            cell((area.0 / CELL).floor() - 1.0),
            cell((area.1 / CELL).ceil() + 1.0),
        );
        for row in lo.y as usize..hi.y as usize {
            let up = (row + 1).min(ROWS - 1);
            let rows = [row.saturating_sub(1), row, row, up].map(|r| r * COLS);
            for col in lo.x as usize..hi.x as usize {
                let right = (col + 1).min(COLS - 1);
                let cols = [col.saturating_sub(1), col, col, right];
                let sum: f32 = rows
                    .iter()
                    .flat_map(|r| cols.iter().map(move |c| self.0[r + c]))
                    .sum();
                data[row * COLS + col] = (sum / 16.0 * 255.0).round() as u8;
            }
        }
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

/// How solid what's left of the clay is at `p`.
fn clayey(clay: &[Lump], p: Vec2) -> f32 {
    clay.iter()
        .filter(|l| l.left > 0.0)
        .map(|l| solidity(l.distance(p)))
        .fold(0.0, f32::max)
}

/// A lump of clay. Fingers can't dig it, but it melts away if water, a worm or
/// a charging dinosaur gets to it.
pub struct Lump {
    pub shape: Capsule,
    /// How much is left, from 1 to 0.
    pub left: f32,
    /// How much goes in a tick, once it's melting.
    melting: f32,
}

impl Lump {
    /// How long it takes to melt, in ticks, and when it's rammed.
    const SLOW: f32 = 80.0;
    const FAST: f32 = 12.0;

    pub fn distance(&self, p: Vec2) -> f32 {
        let (a, b, r) = self.shape;
        capsule(p, a, b, r * self.left)
    }

    pub fn is_melting(&self) -> bool {
        self.melting > 0.0
    }

    /// Start it melting. Says whether it wasn't already.
    pub fn melt(&mut self, fast: bool) -> bool {
        let before = self.is_melting();
        let ticks = if fast { Self::FAST } else { Self::SLOW };
        self.melting = self.melting.max(1.0 / ticks);
        !before
    }

    /// Places all around it, just outside.
    pub fn rim(&self) -> Vec<Vec2> {
        let (a, b, r) = self.shape;
        let far = r + CELL;
        let along = (b - a).normalize_or(Vec2::X);
        let count = (a.distance(b) / CELL) as u32 + 1;
        let sides = (0..=count).flat_map(|i| {
            let p = a.lerp(b, i as f32 / count as f32);
            [p + along.perp() * far, p - along.perp() * far]
        });
        let ends = (0..16).flat_map(|i| {
            let out = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_8) * far;
            [if out.dot(along) < 0.0 { a } else { b } + out]
        });
        sides.chain(ends).collect()
    }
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
    pub clay: Vec<Lump>,
    /// Where the sand has changed since it was last drawn.
    dirty: Option<Area>,
    /// Where the ground has changed since the water last looked.
    opened: Option<Area>,
}

impl Ground {
    pub fn new(sand: Grid, rock: Grid) -> Self {
        Self {
            sand,
            rock,
            cracked: Vec::new(),
            clay: Vec::new(),
            dirty: Some((Vec2::ZERO, WORLD)),
            opened: None,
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
                    let p = centre(col, row);
                    let front = whole(&self.cracked, p).max(clayey(&self.clay, p));
                    if self.rock.0[row * COLS + col].max(front) < 0.5 {
                        gone += *v - left;
                    }
                    changed = true;
                    *v = left;
                }
            }
        }
        if changed {
            self.mark(min, max);
        }
        gone
    }

    /// Wear away the thin bits of sand near a line: lips, spikes and crusts
    /// with mostly air around them, which would trap the blob. Level floors,
    /// walls and the insides of curves stay as they are.
    pub fn crumble(&mut self, a: Vec2, b: Vec2) {
        /// How far from the line, and how far around each spot to look.
        const NEAR: f32 = 70.0;
        const LOOK: i32 = 5;
        const TIMES: u32 = 2;
        /// How many units the share of ground around a straight edge takes to
        /// go from none to all.
        const SPREAD: f32 = 31.0;
        let around: Vec<(i32, i32)> = (-LOOK..=LOOK)
            .flat_map(|y| (-LOOK..=LOOK).map(move |x| (x, y)))
            .filter(|(x, y)| x * x + y * y <= LOOK * LOOK)
            .collect();
        let (min, max) = (a.min(b) - NEAR, a.max(b) + NEAR);
        let size = Vec2::new(COLS as f32, ROWS as f32);
        let cell = |p: Vec2| (p / CELL).clamp(Vec2::ZERO, size).as_uvec2();
        let (lo, hi) = (cell(min), cell(max));
        let mut changed = false;
        for _ in 0..TIMES {
            let all = |col: i32, row: i32| {
                let i = row.clamp(0, ROWS as i32 - 1) as usize * COLS
                    + col.clamp(0, COLS as i32 - 1) as usize;
                self.sand.0[i].max(self.rock.0[i])
            };
            let mut worn = Vec::new();
            for row in lo.y as i32..hi.y as i32 {
                for col in lo.x as i32..hi.x as i32 {
                    let i = row as usize * COLS + col as usize;
                    let old = self.sand.0[i];
                    if old == 0.0 || capsule(centre(col as usize, row as usize), a, b, NEAR) > 0.0 {
                        continue;
                    }
                    // Deep in the ground, as most of it is: nothing to do.
                    let rim = [
                        (0, 5),
                        (4, 3),
                        (5, 0),
                        (4, -3),
                        (0, -5),
                        (-4, -3),
                        (-5, 0),
                        (-4, 3),
                    ];
                    if rim.iter().all(|(x, y)| all(col + x, row + y) > 0.99) {
                        continue;
                    }
                    let sum: f32 = around.iter().map(|(x, y)| all(col + x, row + y)).sum();
                    let share = sum / around.len() as f32;
                    let left = solidity((0.5 - share) * SPREAD);
                    if left < old {
                        worn.push((i, left));
                    }
                }
            }
            changed |= !worn.is_empty();
            for (i, left) in worn {
                self.sand.0[i] = left;
            }
        }
        if changed {
            self.mark(min, max);
        }
    }

    /// The sand between these corners has changed.
    fn mark(&mut self, min: Vec2, max: Vec2) {
        for area in [&mut self.dirty, &mut self.opened] {
            *area = Some(match *area {
                Some((lo, hi)) => (lo.min(min), hi.max(max)),
                None => (min, max),
            });
        }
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
    /// it can: at `deep` if it's all sand, and slid from `p` towards the open
    /// by up to `slide` near an edge. Never lower than `deep`: things fall
    /// into what's dug below `p`, and digging above it does no harm.
    pub fn gentlest(&self, p: Vec2, deep: Vec2, r: f32, slide: f32) -> Vec2 {
        const TURNS: u32 = 8;
        const STEPS: u32 = 4;
        /// Only enough to settle ties. If sliding had to save much, a spot
        /// nearly clear wouldn't slide, and scribbling would dig ever deeper.
        const WORTH: f32 = 0.002;
        let mut best = (self.filled(deep, r), deep);
        if best.0 == 0.0 {
            return deep;
        }
        for turn in 0..=TURNS {
            let dir = Vec2::from_angle(turn as f32 / TURNS as f32 * std::f32::consts::PI);
            for step in 1..=STEPS {
                let part = step as f32 / STEPS as f32;
                let c = (p + dir * slide * part).max(Vec2::new(f32::MIN, deep.y));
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
        // Even if there was no sand to clear.
        self.mark(a.min(b) - r, a.max(b) + r);
    }

    /// Put in lumps of clay.
    pub fn add_clay(&mut self, lumps: &[Capsule]) {
        self.clay.extend(lumps.iter().map(|&shape| Lump {
            shape,
            left: 1.0,
            melting: 0.0,
        }));
    }

    /// Which lump of clay `p` is in.
    pub fn clay_at(&self, p: Vec2) -> Option<usize> {
        self.clay
            .iter()
            .position(|l| l.left > 0.0 && l.distance(p) < 0.0)
    }

    /// Let clay that's melting melt a bit more. Says whether any is, and which
    /// lumps have just gone.
    pub fn melt(&mut self) -> (bool, Vec<Capsule>) {
        let (mut any, mut all_gone) = (false, Vec::new());
        for i in 0..self.clay.len() {
            let lump = &mut self.clay[i];
            if lump.left <= 0.0 || !lump.is_melting() {
                continue;
            }
            any = true;
            lump.left = (lump.left - lump.melting).max(0.0);
            let ((a, b, r), gone) = (lump.shape, lump.left == 0.0);
            self.mark(a.min(b) - r - RAMP, a.max(b) + r + RAMP);
            if gone {
                // And any crust of sand around it.
                self.dig(a, b, r + 10.0);
                all_gone.push((a, b, r));
            }
        }
        (any, all_gone)
    }

    /// How solid the ground is at `p`, sand or rock.
    pub fn solid(&self, p: Vec2) -> f32 {
        self.sand
            .sample(p)
            .max(self.rock.sample(p))
            .max(whole(&self.cracked, p))
            .max(clayey(&self.clay, p))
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

    /// The ground has changed since the last tick.
    pub fn is_changed(&self) -> bool {
        self.opened.is_some()
    }

    pub fn take_opened(&mut self) -> Option<Area> {
        self.opened.take()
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
    fn thin_bits_crumble_but_floors_and_rock_stay() {
        let mut g = ground();
        // Two tunnels with a thin wall between them, and a wide floor.
        g.dig(Vec2::new(100.0, 400.0), Vec2::new(250.0, 400.0), 30.0);
        g.dig(Vec2::new(100.0, 330.0), Vec2::new(250.0, 330.0), 30.0);
        let (wall, floor) = (Vec2::new(175.0, 365.0), Vec2::new(175.0, 296.0));
        assert!(g.solid(wall) > 0.5);
        for _ in 0..30 {
            g.crumble(Vec2::new(100.0, 365.0), Vec2::new(250.0, 365.0));
        }
        assert!(g.solid(wall) < 0.1, "{}", g.solid(wall));
        assert!(g.solid(floor) > 0.5);
        g.crumble(ROCK, ROCK);
        assert!(g.solid(ROCK) > 0.9);
    }

    #[test]
    fn rubbing_outside_the_world_is_harmless() {
        let mut g = ground();
        g.dig(Vec2::new(-300.0, -200.0), Vec2::new(-100.0, 2000.0), 30.0);
        g.dig(Vec2::splat(5000.0), Vec2::splat(6000.0), 30.0);
    }
}
