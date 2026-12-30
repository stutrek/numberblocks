//! How the blob falls and rolls. No physics engine: the blob is a circle,
//! pushed out of the ground wherever its edge is in it.

use bevy::math::Vec2;

use crate::sand::{Ground, RAMP};

/// The blob's radius when hungry, and when it has eaten everything.
pub const HUNGRY_R: f32 = 20.0;
pub const FULL_R: f32 = 32.0;
/// How much the radius swells in a tick: gently, so the blob is never deep
/// in the ground.
const SWELL: f32 = 0.3;
/// Steps per second (the game's fixed tick), and smaller steps within one.
pub const TICKS: f32 = 60.0;
const SUBSTEPS: u32 = 4;
const GRAVITY: f32 = 900.0;
/// Slow enough that one small step (under 3 units) can't pass a thin wall.
const MAX_SPEED: f32 = 650.0;
/// How much speed a hard landing keeps.
const BOUNCE: f32 = 0.25;
/// Landings slower than this don't bounce, so the blob comes to rest.
const SOFT: f32 = 90.0;
/// Rolling slows by this much a second, so it stops on level ground.
const FRICTION: f32 = 40.0;
/// How many points around the edge are checked.
const POINTS: u32 = 32;

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub pos: Vec2,
    pub vel: Vec2,
    pub r: f32,
    /// The radius it's growing to.
    pub grow_to: f32,
}

impl Body {
    pub fn at(pos: Vec2) -> Self {
        Self {
            pos,
            vel: Vec2::ZERO,
            r: HUNGRY_R,
            grow_to: HUNGRY_R,
        }
    }

    /// Move on by one tick.
    pub fn step(&mut self, ground: &Ground) {
        self.r = (self.r + SWELL).min(self.grow_to);
        let dt = 1.0 / TICKS / SUBSTEPS as f32;
        for _ in 0..SUBSTEPS {
            self.vel.y -= GRAVITY * dt;
            self.vel = self.vel.clamp_length_max(MAX_SPEED);
            self.pos += self.vel * dt;
            self.leave_ground(ground, dt);
        }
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
    use crate::sand::{Grid, capsule};

    const DIG_R: f32 = crate::game::RUB_R;

    fn run(body: &mut Body, ground: &Ground, ticks: u32) {
        for _ in 0..ticks {
            body.step(ground);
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
            b.step(&g);
            assert!(b.pos.y > 100.0, "{b:?}");
        }
    }
}
