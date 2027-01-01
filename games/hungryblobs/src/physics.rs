//! How the blob, the critters and the boulders fall, roll and bounce. No physics engine:
//! each is a circle, pushed out of the ground wherever its edge is in it.

use bevy::math::Vec2;

use crate::sand::{Capsule, Ground, RAMP, capsule};
use crate::water::Water;

/// The blob's radius when hungry, and when it has eaten everything.
pub const HUNGRY_R: f32 = 20.0;
pub const FULL_R: f32 = 32.0;
/// How much the radius swells in a tick: gently, so the blob is never deep
/// in the ground.
const SWELL: f32 = 0.3;
/// Steps per second (the game's fixed tick), and smaller steps within one.
pub const TICKS: f32 = 60.0;
const SUBSTEPS: u32 = 8;
const GRAVITY: f32 = 900.0;
/// Slow enough that one small step (under 3 units) can't pass a thin wall.
const MAX_SPEED: f32 = 1000.0;
/// How hard a balloon is pulled up, and how fast it gets.
const LIFT: f32 = 600.0;
const FLOAT_SPEED: f32 = 150.0;
/// How hard water pushes up something that's all under, next to gravity. Over
/// 1, it floats.
const BUOYANT: f32 = 1.6;
const HEAVY: f32 = 0.45;
/// How quickly water slows things, and brings them along with it.
const DRAG: f32 = 4.5;
/// How much of the water's speed it brings them to, sideways and up. With more,
/// the two would keep each other bobbing for ever.
const CARRY: Vec2 = Vec2::new(0.6, 0.2);
/// How much speed a hard landing keeps.
const BOUNCE: f32 = 0.15;
/// Landings slower than this don't bounce, so the blob comes to rest.
const SOFT: f32 = 90.0;
/// Rolling slows by this much a second, so it stops on level ground.
const FRICTION: f32 = 60.0;
/// How many points around the edge are checked.
const POINTS: u32 = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Blob,
    Critter,
    Boulder,
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub pos: Vec2,
    pub vel: Vec2,
    pub r: f32,
    /// The radius it's growing to.
    pub grow_to: f32,
    kind: Kind,
    /// Held up by a helium balloon, so it falls up, gently.
    pub floating: bool,
    /// How fast it swims, and which way, when it's in water.
    pub paddle: f32,
}

/// A springy mushroom. Whatever lands on it leaves at `launch`, however it
/// landed, so a level can count on where it goes.
#[derive(Clone, Copy, Debug)]
pub struct Trampoline {
    pub at: Vec2,
    pub launch: Vec2,
}

impl Trampoline {
    pub const HALF: f32 = 30.0;
    pub const R: f32 = 12.0;

    /// The way its top faces.
    pub fn facing(&self) -> Vec2 {
        self.launch.normalize()
    }

    pub fn cap(&self) -> Capsule {
        let along = self.facing().perp() * Self::HALF;
        (self.at - along, self.at + along, Self::R)
    }
}

/// What bodies move about in.
pub struct World<'a> {
    pub ground: &'a Ground,
    pub trampolines: &'a [Trampoline],
    pub water: Option<&'a Water>,
    /// Heads that toss whatever touches them: where, how big, and how fast.
    pub tossers: &'a [(Vec2, f32, Vec2)],
}

/// Move everything on by one tick. `bodies` can push each other. Says which
/// trampolines flung something; tossers come after them.
pub fn step(bodies: &mut [Body], world: &World) -> Vec<usize> {
    let mut flung = Vec::new();
    for b in bodies.iter_mut() {
        b.r = (b.r + SWELL).min(b.grow_to);
    }
    let dt = 1.0 / TICKS / SUBSTEPS as f32;
    for _ in 0..SUBSTEPS {
        for b in bodies.iter_mut() {
            if b.floating {
                b.vel.y = (b.vel.y + LIFT * dt).min(FLOAT_SPEED);
            } else {
                b.vel.y -= GRAVITY * dt;
            }
            if let Some(water) = world.water {
                b.swim(water, dt);
            }
            b.vel = b.vel.clamp_length_max(MAX_SPEED);
            b.pos += b.vel * dt;
        }
        for i in 1..bodies.len() {
            let (before, rest) = bodies.split_at_mut(i);
            for a in before {
                push_apart(a, &mut rest[0]);
            }
        }
        for b in bodies.iter_mut() {
            for (i, t) in world.trampolines.iter().enumerate() {
                if b.bounce_on(t) && !flung.contains(&i) {
                    flung.push(i);
                }
            }
            for (i, &(at, r, launch)) in world.tossers.iter().enumerate() {
                if b.pos.distance(at) < b.r + r {
                    b.vel = launch;
                    let i = world.trampolines.len() + i;
                    if !flung.contains(&i) {
                        flung.push(i);
                    }
                }
            }
            b.leave_ground(world.ground, dt);
        }
    }
    flung
}

/// Two circles that overlap move apart, the lighter one more.
fn push_apart(a: &mut Body, b: &mut Body) {
    // The blob eats critters and a mouthful mustn't slow it down. Boulders roll
    // past them, so as not to shove them where the blob can't follow.
    if a.is_food() != b.is_food() {
        return;
    }
    let gap = b.pos - a.pos;
    let overlap = a.r + b.r - gap.length();
    if overlap <= 0.0 {
        return;
    }
    let n = gap.normalize_or(Vec2::Y);
    let share = b.weight() / (a.weight() + b.weight());
    a.pos -= n * overlap * share;
    b.pos += n * overlap * (1.0 - share);
    let closing = (a.vel - b.vel).dot(n);
    if closing > 0.0 {
        a.vel -= n * closing * share;
        b.vel += n * closing * (1.0 - share);
    }
}

impl Body {
    pub fn at(pos: Vec2) -> Self {
        Self {
            pos,
            vel: Vec2::ZERO,
            r: HUNGRY_R,
            grow_to: HUNGRY_R,
            kind: Kind::Blob,
            floating: false,
            paddle: 0.0,
        }
    }

    pub fn critter(pos: Vec2, r: f32, balloon: bool) -> Self {
        Self {
            r,
            grow_to: r,
            kind: Kind::Critter,
            floating: balloon,
            ..Self::at(pos)
        }
    }

    pub fn boulder(pos: Vec2, r: f32) -> Self {
        Self {
            r,
            grow_to: r,
            kind: Kind::Boulder,
            ..Self::at(pos)
        }
    }

    fn is_food(&self) -> bool {
        self.kind == Kind::Critter
    }

    fn weight(&self) -> f32 {
        let density = match self.kind {
            Kind::Boulder => 3.0,
            _ => 1.0,
        };
        density * self.r * self.r
    }

    /// Is it within `gap` of this?
    pub fn touches(&self, (a, b, r): Capsule, gap: f32) -> bool {
        capsule(self.pos, a, b, r) < self.r + gap
    }

    /// Water holds it up, slows it, and carries it along.
    fn swim(&mut self, water: &Water, dt: f32) {
        const RINGS: [(f32, u32); 3] = [(0.0, 1), (0.5, 6), (0.85, 12)];
        // Its balloon is stronger.
        if self.floating {
            return;
        }
        let (mut wet, mut current, mut all) = (0.0, Vec2::ZERO, 0.0);
        for (far, count) in RINGS {
            for i in 0..count {
                let a = i as f32 / count as f32 * std::f32::consts::TAU;
                let p = self.pos + Vec2::from_angle(a) * far * self.r;
                let here = water.at(p);
                wet += here;
                current += here * water.current(p);
                all += 1.0;
            }
        }
        if wet == 0.0 {
            return;
        }
        let under = wet / all;
        let lift = match self.kind {
            Kind::Boulder => HEAVY,
            _ => BUOYANT,
        };
        self.vel.y += GRAVITY * lift * under * dt;
        let with = current / wet * CARRY + Vec2::X * self.paddle;
        self.vel += (with - self.vel) * (DRAG * under * dt).min(1.0);
    }

    /// Fly off a trampoline's top, or be stopped by its underside.
    fn bounce_on(&mut self, t: &Trampoline) -> bool {
        let (a, b, r) = t.cap();
        let along = (self.pos - a).dot(b - a) / (b - a).length_squared();
        let gap = self.pos - a.lerp(b, along.clamp(0.0, 1.0));
        let overlap = self.r + r - gap.length();
        if overlap <= 0.0 {
            return false;
        }
        let n = gap.normalize_or(t.facing());
        self.pos += n * overlap;
        if n.dot(t.facing()) > 0.0 {
            self.vel = t.launch;
            return true;
        }
        self.vel -= n * self.vel.dot(n).min(0.0);
        false
    }

    fn leave_ground(&mut self, ground: &Ground, dt: f32) {
        let mut out = Vec2::ZERO;
        let mut depth = 0.0f32;
        for i in 0..POINTS {
            let dir = Vec2::from_angle(i as f32 / POINTS as f32 * std::f32::consts::TAU);
            let p = self.pos + dir * self.r;
            let inside = ground.solid(p) - 0.5;
            if inside <= 0.0 {
                continue;
            }
            out += ground.way_out(p).normalize_or(-dir) * inside;
            depth = depth.max(inside * RAMP);
        }
        if depth == 0.0 {
            return;
        }
        // Squeezed equally from both sides: there's no way out, so stay.
        let Some(n) = out.try_normalize() else {
            self.vel = Vec2::ZERO;
            return;
        };
        self.pos += n * depth;
        let into = self.vel.dot(n);
        if into < 0.0 {
            let bounce = if into < -SOFT { BOUNCE } else { 0.0 };
            self.vel -= n * into * (1.0 + bounce);
        }
        let along = self.vel - n * self.vel.dot(n);
        self.vel -= along.clamp_length_max(FRICTION * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sand::Grid;

    const DIG_R: f32 = crate::game::RUB_R;

    fn world<'a>(ground: &'a Ground, trampolines: &'a [Trampoline]) -> World<'a> {
        World {
            ground,
            trampolines,
            water: None,
            tossers: &[],
        }
    }

    fn run(body: &mut Body, ground: &Ground, ticks: u32) {
        for _ in 0..ticks {
            step(std::slice::from_mut(body), &world(ground, &[]));
        }
    }

    fn no_rock() -> Grid {
        Grid::new(|_| 100.0)
    }

    #[test]
    fn rests_on_level_sand() {
        let g = Ground::new(Grid::new(|p| p.y - 300.0), no_rock());
        let mut b = Body::at(Vec2::new(400.0, 400.0));
        run(&mut b, &g, 240);
        assert!((b.pos.y - 300.0 - b.r).abs() < 3.0, "{b:?}");
        assert!((b.pos.x - 400.0).abs() < 1.0, "{b:?}");
        assert!(b.vel.length() < 8.0, "{b:?}");
    }

    #[test]
    fn rolls_down_a_slope() {
        let g = Ground::new(Grid::new(|p| (p.y - 500.0 + p.x * 0.3) / 1.044), no_rock());
        let mut b = Body::at(Vec2::new(200.0, 480.0));
        run(&mut b, &g, 120);
        assert!(b.pos.x > 400.0, "{b:?}");
    }

    #[test]
    fn fits_down_a_rubbed_tunnel() {
        let mut g = Ground::new(Grid::new(|_| -100.0), no_rock());
        let (a, m, z) = (
            Vec2::new(100.0, 600.0),
            Vec2::new(500.0, 400.0),
            Vec2::new(300.0, 150.0),
        );
        g.dig(a, m, DIG_R);
        g.dig(m, z, DIG_R);
        // At its biggest, and while growing on the way.
        for r in [HUNGRY_R, FULL_R] {
            let mut b = Body::at(a);
            b.r = r;
            b.grow_to = FULL_R;
            run(&mut b, &g, 480);
            assert!(b.pos.distance(z) < 20.0, "{b:?}");
        }
    }

    #[test]
    fn never_falls_through_a_thin_rock() {
        let (a, z) = (Vec2::new(0.0, 100.0), Vec2::new(960.0, 100.0));
        let g = Ground::new(Grid::new(|_| 100.0), Grid::new(|p| capsule(p, a, z, 8.0)));
        let mut b = Body::at(Vec2::new(480.0, 700.0));
        for _ in 0..300 {
            run(&mut b, &g, 1);
            assert!(b.pos.y > 100.0, "{b:?}");
        }
    }

    #[test]
    fn a_trampoline_always_throws_the_same_way() {
        let g = Ground::new(no_rock(), no_rock());
        let t = Trampoline {
            at: Vec2::new(300.0, 100.0),
            launch: Vec2::new(200.0, 700.0),
        };
        for x in [285.0, 300.0, 315.0] {
            let mut b = [Body::at(Vec2::new(x, 300.0))];
            let flung = (0..60).any(|_| !step(&mut b, &world(&g, &[t])).is_empty());
            assert!(flung);
            assert!(b[0].vel.y > 0.0 || b[0].pos.y > 300.0, "{b:?}");
            assert!((b[0].vel.x - 200.0).abs() < 1.0, "{b:?}");
        }
    }

    #[test]
    fn a_boulder_shoves_the_blob_more_than_the_blob_shoves_it() {
        let g = Ground::new(Grid::new(|p| p.y - 300.0), no_rock());
        let mut b = [
            Body::at(Vec2::new(400.0, 320.0)),
            Body::boulder(Vec2::new(500.0, 330.0), 30.0),
        ];
        b[1].vel.x = -300.0;
        for _ in 0..30 {
            step(&mut b, &world(&g, &[]));
        }
        let (blob, boulder) = (400.0 - b[0].pos.x, 500.0 - b[1].pos.x);
        assert!(blob > 30.0, "{b:?}");
        assert!(boulder > 0.0, "{b:?}");
        let gap = b[0].pos.distance(b[1].pos);
        assert!(gap > b[0].r + b[1].r - 1.0, "{b:?}");
    }
}
