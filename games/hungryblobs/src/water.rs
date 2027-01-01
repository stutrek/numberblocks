//! Water. It's made of drops that keep their speed, so it gushes, sloshes and
//! splashes, and none is ever lost. Twice a tick the drops' speeds are put on
//! a grid, where pressure stops the water being squashed or going into the
//! ground, and the drops take the new speeds back and move (the method is
//! called FLIP).

use bevy::math::{UVec2, Vec2};

use crate::sand::{Area, CELL, COLS, Grid, Ground, RAMP, ROWS, WORLD};

/// The pressure grid's cells: two of the ground's across.
const WIDE: f32 = CELL * 2.0;
const NX: usize = COLS / 2;
const NY: usize = ROWS / 2;
const STEPS: u32 = 2;
const DT: f32 = 1.0 / crate::physics::TICKS / STEPS as f32;
const GRAVITY: f32 = 900.0;
/// A drop can't go further in a step than about half a thin rock.
const TOP_SPEED: f32 = 900.0;
/// How much of its own speed a drop keeps, over what those around it do.
/// Less is syrup, and 1 never settles.
const LIVELY: f32 = 0.96;
/// How much still-ish water slows in a second, so that sloshing and swirls die
/// down, and how fast water has to go to be spared.
const SLOW: f32 = 2.5;
const SPARED: f32 = 260.0;
/// How close drops get before they push apart.
const APART: f32 = 3.7;
/// How hard crowded water spreads out.
const SPREAD: f32 = 12.0;
/// A cell less open than this holds no water.
const OPEN: f32 = 0.2;
/// Faster than this, a drop can be seen to move.
const MOVING: f32 = 30.0;
/// Water slower than this on average, for so many ticks, goes to sleep.
const CALM: f32 = 11.0;
const SETTLE: u32 = 45;
/// Something moving this fast in it wakes it up.
const STIR: f32 = 45.0;
/// How strongly something moving in the water takes it along, in a step. Never
/// up: it would lift a heap of water that lifts it in turn.
const SHOVE: f32 = 0.2;

#[derive(Clone, Copy)]
struct Drop {
    pos: Vec2,
    vel: Vec2,
}

/// Something round in the water: where, how big and how fast.
pub type Swimmer = (Vec2, f32, Vec2);

/// One direction's speeds, on the sides of the cells that face it.
struct Side {
    /// How many sides across.
    cols: usize,
    rows: usize,
    /// Where the first one is, in cells.
    from: Vec2,
    speed: Vec<f32>,
    /// What it was before pressure.
    before: Vec<f32>,
    /// How much water is near; 0 where the speed means nothing.
    weight: Vec<f32>,
    /// How much of the side isn't blocked, 0 to 1.
    open: Vec<f32>,
}

impl Side {
    fn new(cols: usize, rows: usize, from: Vec2) -> Self {
        let none = vec![0.0; cols * rows];
        Self {
            cols,
            rows,
            from,
            speed: none.clone(),
            before: none.clone(),
            weight: none.clone(),
            open: none,
        }
    }

    /// The four sides around `p`, and how near each is.
    fn around(&self, p: Vec2) -> [(usize, f32); 4] {
        let most = Vec2::new(self.cols as f32 - 1.001, self.rows as f32 - 1.001);
        let g = (p / WIDE - self.from).clamp(Vec2::ZERO, most);
        let i = g.y as usize * self.cols + g.x as usize;
        let f = g.fract();
        [
            (i, (1.0 - f.x) * (1.0 - f.y)),
            (i + 1, f.x * (1.0 - f.y)),
            (i + self.cols, (1.0 - f.x) * f.y),
            (i + self.cols + 1, f.x * f.y),
        ]
    }

    fn clear(&mut self) {
        self.speed.fill(0.0);
        self.weight.fill(0.0);
    }

    fn add(&mut self, p: Vec2, speed: f32) {
        for (i, near) in self.around(p) {
            self.speed[i] += speed * near;
            self.weight[i] += near;
        }
    }

    fn even(&mut self) {
        for (s, w) in self.speed.iter_mut().zip(&self.weight) {
            if *w > 0.0 {
                *s /= w;
            }
        }
        self.before.copy_from_slice(&self.speed);
    }

    /// The speed at `p`, and how much it just changed by.
    fn sample(&self, p: Vec2) -> Option<(f32, f32)> {
        let (mut now, mut change, mut all) = (0.0, 0.0, 0.0);
        for (i, near) in self.around(p) {
            if self.weight[i] > 0.0 && self.open[i] > 0.0 {
                now += self.speed[i] * near;
                change += (self.speed[i] - self.before[i]) * near;
                all += near;
            }
        }
        (all > 1e-4).then(|| (now / all, change / all))
    }

    fn middle(&self, i: usize) -> Vec2 {
        (Vec2::new((i % self.cols) as f32, (i / self.cols) as f32) + self.from) * WIDE
    }
}

pub struct Water {
    drops: Vec<Drop>,
    /// How solid the ground is, in its own cells.
    solid: Vec<f32>,
    /// How open each of the pressure cells is, 0 to 1.
    room: Vec<f32>,
    /// How many drops there'd be about each of them if all that's open were full.
    full: Vec<f32>,
    across: Side,
    up: Side,
    /// Kept from step to step, as it changes little.
    pressure: Vec<f32>,
    /// How wet each of the ground's cells is, 0 to 1, and how much drops would
    /// add up to there if everything open were full.
    wet: Vec<f32>,
    most: Vec<f32>,
    moved: f32,
    /// Ticks it has been calm for.
    calm: u32,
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

/// Share what's at `p` between the four pressure cells nearest.
fn share(p: Vec2, to: &mut [f32]) {
    let most = Vec2::new(NX as f32 - 1.001, NY as f32 - 1.001);
    let g = (p / WIDE - 0.5).clamp(Vec2::ZERO, most);
    let (i, f) = (g.y as usize * NX + g.x as usize, g.fract());
    to[i] += (1.0 - f.x) * (1.0 - f.y);
    to[i + 1] += f.x * (1.0 - f.y);
    to[i + NX] += (1.0 - f.x) * f.y;
    to[i + NX + 1] += f.x * f.y;
}

/// Which pressure cell this is in.
fn wide(p: Vec2) -> usize {
    let g = (p / WIDE).clamp(Vec2::ZERO, Vec2::new(NX as f32 - 1.0, NY as f32 - 1.0));
    g.y as usize * NX + g.x as usize
}

/// Spread each cell out over those around it, as a drop is wider than a cell.
fn blur(v: &[f32]) -> Vec<f32> {
    let mut row = vec![0.0; COLS * ROWS];
    for i in 1..COLS * ROWS - 1 {
        row[i] = v[i - 1] * 0.25 + v[i] * 0.5 + v[i + 1] * 0.25;
    }
    let mut out = vec![0.0; COLS * ROWS];
    for (y, out) in out
        .as_chunks_mut::<COLS>()
        .0
        .iter_mut()
        .enumerate()
        .skip(1)
        .take(ROWS - 2)
    {
        let [below, here, above] = [y - 1, y, y + 1].map(|y| &row[y * COLS..][..COLS]);
        for x in 0..COLS {
            out[x] = below[x] * 0.25 + here[x] * 0.5 + above[x] * 0.25;
        }
    }
    out
}

impl Water {
    /// Fill whatever is open in these areas.
    pub fn new(ground: &Ground, areas: &[Area]) -> Self {
        let mut water = Self {
            drops: Vec::new(),
            solid: vec![1.0; COLS * ROWS],
            room: vec![0.0; NX * NY],
            full: vec![0.0; NX * NY],
            across: Side::new(NX + 1, NY, Vec2::new(0.0, 0.5)),
            up: Side::new(NX, NY + 1, Vec2::new(0.5, 0.0)),
            pressure: vec![0.0; NX * NY],
            wet: vec![0.0; COLS * ROWS],
            most: vec![0.0; COLS * ROWS],
            moved: 0.0,
            calm: 0,
            dirty: true,
        };
        water.look(ground, (Vec2::ZERO, WORLD));
        for i in 0..COLS * ROWS {
            let pos = middle(i);
            let inside = |(lo, hi): &Area| pos.cmpge(*lo).all() && pos.cmplt(*hi).all();
            if water.solid[i] < 0.5 && areas.iter().any(inside) {
                let vel = Vec2::ZERO;
                water.drops.push(Drop { pos, vel });
            }
        }
        water.soak();
        water
    }

    /// The ground in this area has changed: see where water can go now.
    pub fn reopen(&mut self, ground: &Ground, area: Area) {
        self.look(ground, area);
        // Only if there's water near enough to go anywhere.
        let (lo, hi) = (area.0 - WIDE * 2.0, area.1 + WIDE * 2.0);
        let near = |d: &Drop| d.pos.cmpge(lo).all() && d.pos.cmple(hi).all();
        if self.drops.iter().any(near) {
            self.calm = 0;
        }
    }

    fn look(&mut self, ground: &Ground, (lo, hi): Area) {
        let size = Vec2::new(COLS as f32, ROWS as f32);
        let lo = (lo / CELL - 1.0).floor().clamp(Vec2::ZERO, size);
        let hi = (hi / CELL + 1.0).ceil().clamp(Vec2::ZERO, size);
        for y in lo.y as usize..hi.y as usize {
            for x in lo.x as usize..hi.x as usize {
                let i = y * COLS + x;
                self.solid[i] = ground.solid(middle(i));
            }
        }
        // And everything worked out from that, a little further round.
        let (lo, hi) = ((lo - 4.0) * CELL, (hi + 4.0) * CELL);
        let within = |p: Vec2| p.cmpge(lo).all() && p.cmple(hi).all();
        for i in 0..NX * NY {
            let p = (Vec2::new((i % NX) as f32, (i / NX) as f32) + 0.5) * WIDE;
            if within(p) {
                let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
                let open = corners.map(|(x, y)| self.gap(p + Vec2::new(x, y) * CELL / 2.0));
                self.room[i] = open.iter().sum::<f32>() / 4.0;
            }
        }
        let shut = |room: &[f32], x: usize, y: usize| room[y * NX + x] < OPEN;
        for i in 0..self.across.open.len() {
            let p = self.across.middle(i);
            if within(p) {
                let (x, y) = (i % (NX + 1), i / (NX + 1));
                let blocked =
                    x == 0 || x == NX || shut(&self.room, x - 1, y) || shut(&self.room, x, y);
                self.across.open[i] = if blocked { 0.0 } else { self.gaps(p, Vec2::Y) };
            }
        }
        for i in 0..self.up.open.len() {
            let p = self.up.middle(i);
            if within(p) {
                let (x, y) = (i % NX, i / NX);
                let blocked =
                    y == 0 || y == NY || shut(&self.room, x, y - 1) || shut(&self.room, x, y);
                self.up.open[i] = if blocked { 0.0 } else { self.gaps(p, Vec2::X) };
            }
        }
        let open: Vec<f32> = self.solid.iter().map(|s| f32::from(*s < 0.5)).collect();
        self.most = blur(&open);
        self.full.fill(0.0);
        for (i, _) in open.iter().enumerate().filter(|(_, open)| **open > 0.0) {
            share(middle(i), &mut self.full);
        }
    }

    /// How solid it is at `p`, blended between cells.
    fn solid(&self, p: Vec2) -> f32 {
        let most = Vec2::new(COLS as f32 - 1.001, ROWS as f32 - 1.001);
        let g = (p / CELL - 0.5).clamp(Vec2::ZERO, most);
        let (i, f) = (g.y as usize * COLS + g.x as usize, g.fract());
        let s = &self.solid;
        let low = s[i] + (s[i + 1] - s[i]) * f.x;
        let high = s[i + COLS] + (s[i + COLS + 1] - s[i + COLS]) * f.x;
        low + (high - low) * f.y
    }

    /// Is this spot open? 0 to 1, as the edge crosses it.
    fn gap(&self, p: Vec2) -> f32 {
        ((0.5 - self.solid(p)) * RAMP / CELL + 0.5).clamp(0.0, 1.0)
    }

    /// How much of a side is open.
    fn gaps(&self, p: Vec2, along: Vec2) -> f32 {
        let open = [-3.0, -1.0, 1.0, 3.0].map(|d| self.gap(p + along * d));
        open.iter().sum::<f32>() / 4.0
    }

    /// How many drops are on the move. Each is one of the ground's cells full.
    pub fn moved(&self) -> f32 {
        self.moved
    }

    #[cfg(test)]
    pub fn total(&self) -> usize {
        self.drops.len()
    }

    /// How wet it is at `p`, 0 to 1.
    pub fn at(&self, p: Vec2) -> f32 {
        cell(p).map_or(0.0, |i| self.wet[i])
    }

    /// How fast the water at `p` is going.
    pub fn current(&self, p: Vec2) -> Vec2 {
        if self.calm >= SETTLE {
            return Vec2::ZERO;
        }
        let speed = |s: &Side| s.sample(p).map_or(0.0, |(now, _)| now);
        Vec2::new(speed(&self.across), speed(&self.up))
    }

    /// Move on by one tick.
    pub fn tick(&mut self, swimmers: &[Swimmer]) {
        let stirs = |&(p, r, vel): &Swimmer| {
            vel.length() > STIR && [0.0, r, -r].iter().any(|y| self.at(p + Vec2::Y * y) > 0.4)
        };
        if swimmers.iter().any(stirs) {
            self.calm = 0;
        }
        if self.calm >= SETTLE {
            self.moved = 0.0;
            return;
        }
        for _ in 0..STEPS {
            self.step(swimmers);
        }
        self.soak();
        self.dirty = true;
        let speed: f32 = self.drops.iter().map(|d| d.vel.length_squared()).sum();
        self.moved = self
            .drops
            .iter()
            .filter(|d| d.vel.length() > MOVING)
            .count() as f32;
        if (speed / self.drops.len().max(1) as f32).sqrt() < CALM {
            self.calm += 1;
        } else {
            self.calm = 0;
        }
        if self.calm >= SETTLE {
            self.moved = 0.0;
            for d in &mut self.drops {
                d.vel = Vec2::ZERO;
            }
        }
    }

    fn step(&mut self, swimmers: &[Swimmer]) {
        for i in 0..self.drops.len() {
            let Drop { mut pos, mut vel } = self.drops[i];
            vel.y -= GRAVITY * DT;
            let slow = SLOW * (1.0 - vel.length() / SPARED).max(0.03);
            vel = (vel * (1.0 - slow * DT)).clamp_length_max(TOP_SPEED);
            pos += vel * DT;
            self.drops[i] = self.kept_out(pos, vel);
        }
        self.part();
        self.across.clear();
        self.up.clear();
        for d in &self.drops {
            self.across.add(d.pos, d.vel.x);
            self.up.add(d.pos, d.vel.y);
        }
        self.across.even();
        self.up.even();
        for &(at, r, vel) in swimmers.iter().filter(|s| s.2.length() > STIR) {
            for (side, speed) in [(&mut self.across, vel.x), (&mut self.up, vel.y.min(0.0))] {
                for i in 0..side.speed.len() {
                    if side.weight[i] > 0.0 && side.middle(i).distance_squared(at) < r * r {
                        side.speed[i] += (speed - side.speed[i]) * SHOVE;
                    }
                }
            }
        }
        self.press();
        for d in &mut self.drops {
            let take = |side: &Side, own: &mut f32| {
                if let Some((now, change)) = side.sample(d.pos) {
                    *own = now + (*own + change - now) * LIVELY;
                }
            };
            take(&self.across, &mut d.vel.x);
            take(&self.up, &mut d.vel.y);
        }
    }

    /// A drop that got into the ground goes back to its edge, and stops going in.
    fn kept_out(&self, mut pos: Vec2, mut vel: Vec2) -> Drop {
        /// How solid it is where a drop stops: a little way off the edge.
        const EDGE: f32 = 0.4;
        pos.x = pos.x.clamp(1.0, WORLD.x - 1.0);
        pos.y = pos.y.max(1.0);
        for _ in 0..4 {
            let solid = self.solid(pos);
            if solid <= EDGE {
                break;
            }
            const D: f32 = 3.0;
            let slope = Vec2::new(
                self.solid(pos + Vec2::X * D) - self.solid(pos - Vec2::X * D),
                self.solid(pos + Vec2::Y * D) - self.solid(pos - Vec2::Y * D),
            );
            let out = (-slope).normalize_or(-vel.normalize_or(Vec2::NEG_Y));
            pos += out * (solid - EDGE) * RAMP;
            vel -= out * vel.dot(out).min(0.0);
        }
        Drop { pos, vel }
    }

    /// Drops too close together push apart, or they'd heap up and the water
    /// would shrink.
    fn part(&mut self) {
        // Sorted by where they are, so that near ones are soon found.
        let place = |d: &Drop| cell(d.pos.clamp(Vec2::ZERO, WORLD - 1.0)).unwrap_or(0);
        let mut first = vec![0u32; COLS * ROWS + 1];
        for d in &self.drops {
            first[place(d) + 1] += 1;
        }
        for i in 0..COLS * ROWS {
            first[i + 1] += first[i];
        }
        let mut next = first.clone();
        let mut sorted = self.drops.clone();
        for d in &self.drops {
            let at = &mut next[place(d)];
            sorted[*at as usize] = *d;
            *at += 1;
        }
        self.drops = sorted;
        let drops = &mut self.drops;
        for y in 0..ROWS {
            for x in 0..COLS {
                let here = y * COLS + x;
                let (from, to) = (first[here] as usize, first[here + 1] as usize);
                if from == to {
                    continue;
                }
                // Those after it in its own cell and the next, and the three
                // above. The others have seen to it already.
                let right = (x + 1).min(COLS - 1);
                let own = first[y * COLS + right + 1] as usize;
                let above = if y + 1 < ROWS {
                    let row = here - x + COLS;
                    first[row + x.saturating_sub(1)] as usize..first[row + right + 1] as usize
                } else {
                    0..0
                };
                for i in from..to {
                    for j in (i + 1..own).chain(above.clone()) {
                        let gap = drops[j].pos - drops[i].pos;
                        let far = gap.length_squared();
                        if far < APART * APART {
                            let far = far.sqrt();
                            let n = if far > 1e-4 { gap / far } else { Vec2::Y };
                            let push = n * (APART - far) / 2.0;
                            drops[i].pos -= push;
                            drops[j].pos += push;
                        }
                    }
                }
            }
        }
        for i in 0..self.drops.len() {
            let Drop { pos, vel } = self.drops[i];
            self.drops[i] = self.kept_out(pos, vel);
        }
    }

    /// Find the pressure that stops water piling up anywhere or going into the
    /// ground, and push with it. It's a big set of sums, one to a wet cell, each
    /// depending on its neighbours (solved by conjugate gradients).
    fn press(&mut self) {
        const ROUNDS: u32 = 60;
        /// Close enough, in units a second.
        const ENOUGH: f32 = 1.5;
        let mut wet = vec![false; NX * NY];
        let mut near = vec![0.0f32; NX * NY];
        for d in &self.drops {
            wet[wide(d.pos)] = true;
            share(d.pos, &mut near);
        }
        const DRY: u32 = u32::MAX;
        let mut number = vec![DRY; NX * NY];
        let mut cells = Vec::new();
        for i in 0..NX * NY {
            if wet[i] && self.room[i] >= OPEN {
                number[i] = cells.len() as u32;
                cells.push(i);
            }
        }
        let n = cells.len();
        // For each cell: how open it is to the left, right, below and above, and
        // which cell is there.
        let mut links = Vec::with_capacity(n);
        let mut all = vec![0.0f32; n];
        let mut left = vec![0.0f32; n];
        // With one more, for anywhere dry: no pressure.
        let mut p = vec![0.0f32; n + 1];
        for (k, &i) in cells.iter().enumerate() {
            let (x, y) = (i % NX, i / NX);
            let (l, r) = (y * (NX + 1) + x, y * (NX + 1) + x + 1);
            let (b, t) = (i, i + NX);
            let open = [
                self.across.open[l],
                self.across.open[r],
                self.up.open[b],
                self.up.open[t],
            ];
            let next = [
                (x > 0).then(|| i - 1),
                (x + 1 < NX).then_some(i + 1),
                (y > 0).then(|| i.wrapping_sub(NX)),
                (y + 1 < NY).then_some(i + NX),
            ]
            .map(|c| c.map_or(DRY, |c| number[c]));
            links.push([0, 1, 2, 3].map(|s| (next[s].min(n as u32), open[s])));
            // A pocket full to the brim has no one answer. The little extra picks
            // one, or the sums would run away.
            all[k] = open.iter().sum::<f32>() + 2e-4;
            let out = open[1] * self.across.speed[r] - open[0] * self.across.speed[l]
                + open[3] * self.up.speed[t]
                - open[2] * self.up.speed[b];
            // Water that's crowded spreads, and water that's thin draws in, but
            // not at the surface, where it's only the edge.
            let inside = (0..4).all(|s| open[s] == 0.0 || next[s] != DRY);
            let crowd = near[i] / self.full[i].max(1.0) - 1.0;
            let thin = if inside { -0.5 } else { 0.0 };
            left[k] = crowd.clamp(thin, 1.0) * SPREAD - out;
            p[k] = self.pressure[i];
        }
        let times = |v: &[f32], out: &mut [f32]| {
            for (((out, links), all), v_k) in out.iter_mut().zip(&links).zip(&all).zip(v) {
                let near: f32 = links.iter().map(|(c, open)| open * v[*c as usize]).sum();
                *out = all * v_k - near;
            }
        };
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
        let mut push = vec![0.0f32; n];
        times(&p, &mut push);
        for k in 0..n {
            left[k] -= push[k];
        }
        let mut z: Vec<f32> = left.iter().zip(&all).map(|(l, a)| l / a).collect();
        let mut way = z.clone();
        way.push(0.0);
        let mut size = dot(&left, &z);
        for _ in 0..ROUNDS {
            if left.iter().all(|l| l.abs() < ENOUGH) {
                break;
            }
            times(&way, &mut push);
            let stiff = dot(&way, &push);
            if stiff <= 1e-9 {
                break;
            }
            let far = size / stiff;
            for k in 0..n {
                p[k] += far * way[k];
                left[k] -= far * push[k];
                z[k] = left[k] / all[k];
            }
            let now = dot(&left, &z);
            let keep = now / size.max(1e-9);
            size = now;
            for k in 0..n {
                way[k] = z[k] + keep * way[k];
            }
        }
        self.pressure.fill(0.0);
        for (k, &i) in cells.iter().enumerate() {
            self.pressure[i] = p[k];
        }
        for &i in &cells {
            let (x, y) = (i % NX, i / NX);
            let here = self.pressure[i];
            let l = y * (NX + 1) + x;
            self.across.speed[l] -= here;
            self.across.speed[l + 1] += here;
            self.up.speed[i] -= here;
            self.up.speed[i + NX] += here;
        }
    }

    /// Work out how wet everywhere is.
    fn soak(&mut self) {
        let mut drops = vec![0.0; COLS * ROWS];
        let most = Vec2::new(COLS as f32 - 1.001, ROWS as f32 - 1.001);
        for d in &self.drops {
            let g = (d.pos / CELL - 0.5).clamp(Vec2::ZERO, most);
            let (i, f) = (g.y as usize * COLS + g.x as usize, g.fract());
            drops[i] += (1.0 - f.x) * (1.0 - f.y);
            drops[i + 1] += f.x * (1.0 - f.y);
            drops[i + COLS] += (1.0 - f.x) * f.y;
            drops[i + COLS + 1] += f.x * f.y;
        }
        self.wet = blur(&drops);
        for ((wet, most), solid) in self.wet.iter_mut().zip(&self.most).zip(&self.solid) {
            // In a narrow crack there's little to go by.
            *wet = (*wet / most.max(0.35)).min(1.0) * f32::from(*solid < 0.5);
        }
    }

    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// A picture of it, a byte to a cell, bottom row first. It carries on a
    /// little way into the ground, which is drawn in front, so no gap shows.
    pub fn write(&self, data: &mut [u8]) {
        // So that a few drops together show.
        const BOLD: f32 = 1.5;
        let mut shown: Vec<f32> = self.wet.iter().map(|a| (a * BOLD).min(1.0)).collect();
        for _ in 0..2 {
            let before = shown.clone();
            for i in COLS..COLS * (ROWS - 1) {
                if self.solid[i] >= 0.5 {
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
            water.tick(&[]);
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
        assert_eq!(w.total(), before.0);
        assert!((top(&w, 200.0) - before.1).abs() < 5.0);
    }

    #[test]
    fn it_runs_down_a_tunnel_and_none_is_lost() {
        let (mut g, mut w) = chambers();
        let before = w.total();
        g.dig(Vec2::new(200.0, 340.0), Vec2::new(600.0, 290.0), 36.0);
        for _ in 0..1200 {
            run(&mut g, &mut w, 1);
            for d in &w.drops {
                assert!(g.solid(d.pos) < 0.6, "{} is in the ground", d.pos);
            }
        }
        assert_eq!(w.total(), before);
        assert!(w.at(Vec2::new(600.0, 220.0)) > 0.9);
        assert_eq!(w.moved(), 0.0, "it comes to rest");
    }

    #[test]
    fn joined_underneath_it_stands_equally_high() {
        let (mut g, _) = chambers();
        let low = Vec2::new(400.0, 150.0);
        g.dig(Vec2::new(200.0, 340.0), low, 36.0);
        g.dig(low, Vec2::new(600.0, 290.0), 36.0);
        // Enough to fill it all.
        let mut w = Water::new(&g, &[(Vec2::ZERO, Vec2::new(400.0, 400.0))]);
        w.calm = 0;
        run(&mut g, &mut w, 1500);
        let (a, b) = (top(&w, 245.0), top(&w, 600.0));
        assert!(a > 200.0 && (a - b).abs() < 9.0, "{a} {b}");
        assert_eq!(w.moved(), 0.0, "it comes to rest");
    }

    #[test]
    fn a_pocket_full_to_the_brim_stays_full() {
        let at = Vec2::new(400.0, 300.0);
        let sand = Grid::new(|p| -capsule(p, at, at, 26.0));
        let mut g = Ground::new(sand, Grid::new(|_| 100.0));
        let mut w = Water::new(&g, &[(Vec2::ZERO, WORLD)]);
        for _ in 0..600 {
            w.calm = 0;
            run(&mut g, &mut w, 1);
            assert!(w.drops.iter().all(|d| d.pos.distance(at) < 30.0));
        }
        assert!(w.at(at) > 0.8, "{}", w.at(at));
    }
}
