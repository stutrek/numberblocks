//! Water. It runs down through whatever is dug, fills hollows, finds its own
//! level, and is never lost. Each cell of the ground's grid holds from 0 (dry)
//! to 1 (full).

use bevy::math::{UVec2, Vec2};

use crate::sand::{Area, CELL, COLS, Grid, Ground, ROWS, WORLD};

/// How often water moves by a cell in a tick: falling, and sideways.
const FALLS: u32 = 4;
const SPREADS: u32 = 2;
/// A cell this full counts as full.
const FULL: f32 = 0.98;
/// The least difference that makes water move, so it comes to rest.
const LEAST: f32 = 0.02;
/// Water on a flat floor stops spreading when it's this thin, or it would
/// spread until it couldn't be seen.
const FILM: f32 = 0.25;
/// The most that goes into a cell in one go.
const GULP: f32 = 0.5;
/// How much of the current is left after each tick.
const FADE: f32 = 0.85;
/// How fast a current is, in units a second, for the water that went through a
/// cell in a tick.
const SPEED: f32 = 260.0;
const TOP_SPEED: f32 = 130.0;

pub struct Water {
    amount: Vec<f32>,
    /// What lately went through each cell, to the right.
    flow: Vec<f32>,
    open: Vec<bool>,
    /// How much moved in the last tick, in cells.
    moved: f32,
    /// It has changed since it was last drawn.
    dirty: bool,
}

fn cell(p: Vec2) -> Option<usize> {
    let g = p / CELL;
    (g.x >= 0.0 && g.y >= 0.0 && g.x < COLS as f32 && g.y < ROWS as f32)
        .then(|| g.y as usize * COLS + g.x as usize)
}

fn middle(i: usize) -> Vec2 {
    Vec2::new((i % COLS) as f32 + 0.5, (i / COLS) as f32 + 0.5) * CELL
}

impl Water {
    /// Fill whatever is open in these areas.
    pub fn new(ground: &Ground, areas: &[Area]) -> Self {
        let mut water = Self {
            amount: vec![0.0; COLS * ROWS],
            flow: vec![0.0; COLS * ROWS],
            open: vec![false; COLS * ROWS],
            // So it settles at the start.
            moved: 1.0,
            dirty: true,
        };
        water.reopen(ground, (Vec2::ZERO, WORLD));
        for i in 0..COLS * ROWS {
            let p = middle(i);
            let wet = |(lo, hi): &Area| p.cmpge(*lo).all() && p.cmplt(*hi).all();
            if water.open[i] && areas.iter().any(wet) {
                water.amount[i] = 1.0;
            }
        }
        water
    }

    /// The ground in this area has changed: see where water can go now.
    pub fn reopen(&mut self, ground: &Ground, (lo, hi): Area) {
        let size = Vec2::new(COLS as f32, ROWS as f32);
        let lo = (lo / CELL).floor().clamp(Vec2::ZERO, size).as_uvec2();
        let hi = (hi / CELL).ceil().clamp(Vec2::ZERO, size).as_uvec2();
        for y in lo.y as usize..hi.y as usize {
            for x in lo.x as usize..hi.x as usize {
                let i = y * COLS + x;
                self.open[i] = ground.solid(middle(i)) < 0.5;
            }
        }
        // Wake it up.
        self.moved = self.moved.max(1.0);
    }

    /// How much water went somewhere in the last tick, in cells.
    pub fn moved(&self) -> f32 {
        self.moved
    }

    #[cfg(test)]
    pub fn total(&self) -> f64 {
        self.amount.iter().map(|a| *a as f64).sum()
    }

    /// How wet it is at `p`, 0 to 1.
    pub fn at(&self, p: Vec2) -> f32 {
        cell(p).map_or(0.0, |i| self.amount[i])
    }

    /// How fast the water at `p` is going sideways, in units a second.
    pub fn current(&self, p: Vec2) -> f32 {
        cell(p).map_or(0.0, |i| (self.flow[i] * SPEED).clamp(-TOP_SPEED, TOP_SPEED))
    }

    /// Move on by one tick.
    pub fn tick(&mut self) {
        if self.moved == 0.0 {
            return;
        }
        self.moved = 0.0;
        for f in &mut self.flow {
            *f *= FADE;
        }
        for _ in 0..FALLS {
            self.fall();
        }
        for turn in 0..SPREADS {
            self.spread(turn == 0);
            self.fall();
            self.level();
        }
        if self.moved == 0.0 {
            self.flow.fill(0.0);
        }
        self.dirty = true;
    }

    fn pass(&mut self, from: usize, to: usize, much: f32) {
        self.amount[from] -= much;
        self.amount[to] += much;
        // No crumbs left over from rounding.
        if self.amount[from] < 1e-4 {
            self.amount[to] += std::mem::take(&mut self.amount[from]);
        }
        self.moved += much;
    }

    /// From the bottom up, so a column falls as one.
    fn fall(&mut self) {
        for i in COLS..COLS * ROWS {
            let (here, below) = (self.amount[i], i - COLS);
            if here > 0.0 && self.open[below] && self.amount[below] < 1.0 {
                let much = here.min(1.0 - self.amount[below]);
                if much > 1e-5 {
                    self.pass(i, below, much);
                }
            }
        }
    }

    /// Nothing can fall out of this cell.
    fn held(&self, i: usize) -> bool {
        i < COLS || !self.open[i - COLS] || self.amount[i - COLS] >= FULL
    }

    /// Water that can't fall runs sideways, and over edges.
    fn spread(&mut self, right_first: bool) {
        for y in 0..ROWS {
            for k in 0..COLS {
                let x = if right_first { COLS - 1 - k } else { k };
                let i = y * COLS + x;
                if self.amount[i] <= 0.0 || !self.held(i) {
                    continue;
                }
                let sides = if right_first { [1, -1] } else { [-1, 1] };
                for side in sides {
                    let Some(to) = x.checked_add_signed(side).filter(|x| *x < COLS) else {
                        continue;
                    };
                    let to = y * COLS + to;
                    if !self.open[to] {
                        continue;
                    }
                    let (here, there) = (self.amount[i], self.amount[to]);
                    let much = if !self.held(to) {
                        here.min(1.0 - there).min(GULP)
                    } else if there == 0.0 && here < FILM * 2.0 {
                        0.0
                    } else {
                        ((here - there) / 2.0).min(GULP)
                    };
                    if much > LEAST / 2.0 || (!self.held(to) && much > 0.0) {
                        self.pass(i, to, much);
                        self.flow[i] += much * side as f32;
                        self.flow[to] += much * side as f32;
                    }
                }
            }
        }
    }

    /// Joined-up water stands equally high everywhere, even when it's joined
    /// only underneath.
    fn level(&mut self) {
        let mut seen = vec![false; COLS * ROWS];
        let mut queue = Vec::new();
        let mut tops = Vec::new();
        for start in 0..COLS * ROWS {
            if seen[start] || self.amount[start] < FULL {
                continue;
            }
            tops.clear();
            queue.push(start);
            seen[start] = true;
            while let Some(i) = queue.pop() {
                let x = i % COLS;
                let up = i + COLS;
                if up < COLS * ROWS && self.open[up] && self.amount[up] < FULL {
                    tops.push(up);
                }
                let sides = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < COLS).then_some(i + 1),
                    (up < COLS * ROWS).then_some(up),
                    i.checked_sub(COLS),
                ];
                for n in sides.into_iter().flatten() {
                    if !seen[n] && self.amount[n] >= FULL {
                        seen[n] = true;
                        queue.push(n);
                    }
                }
            }
            self.even_out(&mut tops);
        }
    }

    /// Pass water from the highest of these to the lowest. Each is the cell on
    /// top of a full one.
    fn even_out(&mut self, tops: &mut [usize]) {
        let height = |w: &Self, i: usize| (i / COLS) as f32 + w.amount[i];
        tops.sort_by(|a, b| height(self, *a).total_cmp(&height(self, *b)).then(a.cmp(b)));
        let (mut low, mut high) = (0, tops.len());
        while low + 1 < high {
            let (to, from) = (tops[low], tops[high - 1]);
            let gap = height(self, from) - height(self, to);
            if gap <= LEAST {
                break;
            }
            // An empty one gives from the full cell under it.
            let from = if self.amount[from] > 0.0 {
                from
            } else {
                from - COLS
            };
            let much = (gap / 2.0)
                .min(GULP)
                .min(self.amount[from])
                .min(1.0 - self.amount[to]);
            if much > 0.0 {
                self.pass(from, to, much);
            }
            low += 1;
            high -= 1;
        }
    }

    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// A picture of it, a byte to a cell, bottom row first. It carries on a
    /// little way into the ground, which is drawn in front, so no gap shows.
    pub fn write(&self, data: &mut [u8]) {
        let mut shown: Vec<f32> = self
            .amount
            .iter()
            .map(|a| 1.0 - (1.0 - a.min(1.0)).powi(2))
            .collect();
        for _ in 0..2 {
            let before = shown.clone();
            for i in COLS..COLS * (ROWS - 1) {
                if !self.open[i] {
                    shown[i] = [i, i - 1, i + 1, i - COLS, i + COLS]
                        .into_iter()
                        .map(|n| before[n])
                        .fold(0.0, f32::max);
                }
            }
        }
        for (to, v) in data.iter_mut().zip(shown) {
            *to = (v * 255.0) as u8;
        }
    }

    pub const SIZE: UVec2 = Grid::SIZE;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sand::capsule;

    /// Two chambers in solid sand, the left one half full.
    fn chambers() -> (Ground, Water) {
        let (a, b) = (Vec2::new(200.0, 400.0), Vec2::new(600.0, 300.0));
        let sand = Grid::new(|p| -capsule(p, a, a, 90.0).min(capsule(p, b, b, 90.0)));
        let ground = Ground::new(sand, Grid::new(|_| 100.0));
        let area = (Vec2::new(0.0, 0.0), Vec2::new(300.0, 400.0));
        let water = Water::new(&ground, &[area]);
        (ground, water)
    }

    fn run(ground: &mut Ground, water: &mut Water, ticks: u32) {
        for _ in 0..ticks {
            if let Some(area) = ground.take_opened() {
                water.reopen(ground, area);
            }
            water.tick();
        }
    }

    /// The highest wet spot at `x`.
    fn top(w: &Water, x: f32) -> f32 {
        (0..ROWS)
            .rev()
            .map(|y| (y as f32 + 0.5) * CELL)
            .find(|y| w.at(Vec2::new(x, *y)) > 0.3)
            .unwrap_or(0.0)
    }

    #[test]
    fn still_water_stays_still() {
        let (mut g, mut w) = chambers();
        let before = (w.total(), top(&w, 200.0));
        run(&mut g, &mut w, 60);
        assert_eq!(w.moved(), 0.0);
        assert!((w.total() - before.0).abs() < 0.01);
        assert!((top(&w, 200.0) - before.1).abs() < 5.0);
    }

    #[test]
    fn it_runs_down_a_tunnel_and_none_is_lost() {
        let (mut g, mut w) = chambers();
        let before = w.total();
        g.dig(Vec2::new(200.0, 340.0), Vec2::new(600.0, 290.0), 36.0);
        for _ in 0..1200 {
            run(&mut g, &mut w, 1);
            for (amount, open) in w.amount.iter().zip(&w.open) {
                assert!(*amount == 0.0 || *open, "in the ground");
                assert!((0.0..=1.001).contains(amount), "{amount}");
            }
        }
        assert!((w.total() - before).abs() < 0.1, "{before} {}", w.total());
        assert!(w.at(Vec2::new(600.0, 220.0)) > 0.9);
        assert_eq!(w.moved(), 0.0, "it comes to rest");
    }

    #[test]
    fn joined_underneath_it_stands_equally_high() {
        let (mut g, mut w) = chambers();
        let low = Vec2::new(400.0, 150.0);
        g.dig(Vec2::new(200.0, 340.0), low, 36.0);
        g.dig(low, Vec2::new(600.0, 290.0), 36.0);
        // Enough to fill it all.
        for (i, amount) in w.amount.iter_mut().enumerate() {
            if middle(i).y < 290.0 && g.solid(middle(i)) < 0.5 {
                *amount = 1.0;
            }
        }
        run(&mut g, &mut w, 1500);
        let (a, b) = (top(&w, 245.0), top(&w, 600.0));
        assert!(a > 200.0 && (a - b).abs() < 9.0, "{a} {b}");
        assert_eq!(w.moved(), 0.0, "it comes to rest");
    }
}
