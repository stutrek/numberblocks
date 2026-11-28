//! Followers: pieces that aren't the leader walk along the leader's trail,
//! keeping a gap, and jump when they need to.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::{Body, Intent, Leader, Piece, bottom_center, place_near};
use crate::game::Game;
use crate::physics::TILE;

const POINT_SPACING: f32 = 4.0;
const MAX_POINTS: usize = 1500;
const GAP: f32 = TILE * 0.4;
const TELEPORT_DISTANCE: f32 = TILE * 14.0;

/// Where the leader has been, newest first, as bottom-centre points.
#[derive(Resource, Default)]
pub struct Trail(VecDeque<Vec2>);

impl Trail {
    pub fn reset(&mut self, p: Vec2) {
        self.0.clear();
        self.0.push_front(p);
    }

    fn record(&mut self, p: Vec2) {
        match self.0.front() {
            Some(last) if last.distance(p) < POINT_SPACING => {}
            _ => {
                self.0.push_front(p);
                self.0.truncate(MAX_POINTS);
            }
        }
    }

    /// The point `dist` pixels back along the trail.
    fn at_distance(&self, dist: f32) -> Option<Vec2> {
        let mut walked = 0.0;
        let mut prev = *self.0.front()?;
        for &p in self.0.iter().skip(1) {
            let seg = prev.distance(p);
            if walked + seg >= dist {
                return Some(prev.lerp(p, (dist - walked) / seg.max(0.001)));
            }
            walked += seg;
            prev = p;
        }
        Some(prev)
    }
}

pub fn record_trail(mut trail: ResMut<Trail>, leader: Query<&Body, With<Leader>>) {
    if let Ok(body) = leader.single() {
        trail.record(bottom_center(&body.rect));
    }
}

pub fn follow_leader(
    game: Res<Game>,
    trail: Res<Trail>,
    leader: Query<&Body, With<Leader>>,
    mut followers: Query<(&Piece, &mut Body, &mut Intent), Without<Leader>>,
) {
    let Ok(lbody) = leader.single() else { return };
    let mut chain: Vec<_> = followers.iter_mut().collect();
    chain.sort_by_key(|(p, ..)| p.order);

    let mut dist = lbody.rect.size().x / 2.0;
    for (piece, body, intent) in chain {
        let intent = intent.into_inner();
        if piece.parked {
            *intent = Intent::default();
            continue;
        }
        let half = body.rect.size().x / 2.0;
        dist += GAP + half;
        let Some(target) = trail.at_distance(dist) else {
            continue;
        };
        dist += half;

        let here = bottom_center(&body.rect);
        let body = body.into_inner();

        // Too far behind (stuck or fell): catch up if there's room.
        if here.distance(target) > TELEPORT_DISTANCE
            && let Some(rect) = place_near(&game.level.grid, target, piece.shape, &game.gate_solids)
        {
            body.rect = rect;
            body.vel = Vec2::ZERO;
            *intent = Intent::default();
            continue;
        }

        let dx = target.x - here.x;
        intent.dir = if dx.abs() > 6.0 { dx.signum() } else { 0.0 };
        let needs_up = target.y > here.y + TILE * 0.6 && dx.abs() < TILE * 3.0;
        let stuck = body.blocked_x && intent.dir != 0.0;
        intent.jump_pressed = body.grounded && (needs_up || stuck);
        intent.jump_held = body.vel.y > 0.0 || intent.jump_pressed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trail_walks_back_by_distance() {
        let mut t = Trail::default();
        for x in 0..=100 {
            t.record(Vec2::new(x as f32 * 2.0, 0.0));
        }
        let p = t.at_distance(50.0).unwrap();
        assert!((p.x - 150.0).abs() < 4.1, "{p}");
        // Past the end: the oldest point.
        assert_eq!(t.at_distance(10_000.0).unwrap(), Vec2::ZERO);
    }
}
