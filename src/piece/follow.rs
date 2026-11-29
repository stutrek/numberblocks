//! Followers: pieces that aren't the leader walk along the leader's trail,
//! keeping a gap, and jump when they need to. Asleep ones stay put.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::{Body, Intent, Leader, Piece, bottom_center, place_near};
use crate::game::Game;
use crate::mechanisms::Plate;
use crate::physics::{Aabb, TILE, Tile, TileGrid};

const POINT_SPACING: f32 = 4.0;
const MAX_POINTS: usize = 1500;
const GAP: f32 = TILE * 0.4;
const TELEPORT_DISTANCE: f32 = TILE * 14.0;
/// How long a far-off follower must fail to get closer before it jumps to
/// the leader. A follower that is just far away (say, after SWAP) walks.
const STUCK_TIME: f32 = 1.5;
/// How far behind its spot a standing follower lets itself fall before it
/// sets off again. More than the half-tile idle grid snap.
const START_DISTANCE: f32 = TILE * 0.75;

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
    time: Res<Time>,
    game: Res<Game>,
    trail: Res<Trail>,
    leader: Query<&Body, With<Leader>>,
    mut followers: Query<(&mut Piece, &mut Body, &mut Intent), Without<Leader>>,
) {
    let Ok(lbody) = leader.single() else { return };
    let mut chain: Vec<_> = followers.iter_mut().collect();
    chain.sort_by_key(|(p, ..)| p.order);

    let mut dist = lbody.rect.size().x / 2.0;
    for (mut piece, body, intent) in chain {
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

        // Too far behind and not getting closer (stuck or fell): catch up
        // if there's room.
        let far = here.distance(target);
        if far <= TELEPORT_DISTANCE {
            piece.lost = 0.0;
            piece.lost_best = f32::MAX;
        } else if far < piece.lost_best - TILE {
            piece.lost_best = far;
            piece.lost = 0.0;
        } else {
            piece.lost += time.delta_secs();
        }
        if far > TELEPORT_DISTANCE
            && piece.lost > STUCK_TIME
            && game
                .door_between(piece.value, here.x, target.x, here.y)
                .is_none()
            && let Some(rect) = place_near(&game.level.grid, target, piece.shape, &game.gate_solids)
        {
            body.rect = rect;
            body.vel = Vec2::ZERO;
            *intent = Intent::default();
            piece.lost = 0.0;
            piece.lost_best = f32::MAX;
            continue;
        }

        let dx = target.x - here.x;
        // Walk until close, but once stopped wait until the target is well
        // away: standing still snaps a piece up to half a tile to the grid,
        // and a single threshold made followers shiver between the two.
        let threshold = if intent.dir != 0.0 {
            6.0
        } else {
            START_DISTANCE
        };
        intent.dir = if dx.abs() > threshold {
            dx.signum()
        } else {
            0.0
        };
        // Followers aren't brave: they won't walk off an edge into a hazard
        // or a bottomless drop (the leader may have ridden a ray across).
        if intent.dir != 0.0
            && body.grounded
            && !safe_step(&game.level.grid, &body.rect, intent.dir)
        {
            intent.dir = 0.0;
        }
        // A number door that won't have them: wait at it instead of
        // jumping at it forever.
        // Probe from the front edge: from the middle, a wide piece's probe
        // can end exactly at the door and miss it.
        if intent.dir != 0.0
            && game
                .door_between(
                    piece.value,
                    here.x,
                    here.x + intent.dir * (half + TILE * 0.5),
                    here.y,
                )
                .is_some()
        {
            *intent = Intent::default();
            continue;
        }
        let needs_up = target.y > here.y + TILE * 0.6 && dx.abs() < TILE * 3.0;
        let stuck = body.blocked_x && intent.dir != 0.0;
        intent.jump_pressed = body.grounded && (needs_up || stuck);
        intent.jump_held = body.vel.y > 0.0 || intent.jump_pressed;
    }
}

/// A follower that lands on a weight plate it can hold down by itself (with
/// any other followers already there) falls asleep on it, to keep its gate
/// open. One too light to press the plate keeps following.
pub fn sleep_on_plates(
    mut fx: ResMut<crate::fx::Fx>,
    plates: Query<&Plate>,
    mut pieces: Query<(&mut Piece, &Body, Has<Leader>)>,
) {
    const NEAR: f32 = 3.0;
    let on = |plate: &Plate, r: &Aabb| {
        (r.min.y - plate.rect.min.y).abs() < NEAR
            && r.center().x > plate.rect.min.x
            && r.center().x < plate.rect.max.x
    };
    for plate in &plates {
        let mut here: Vec<_> = pieces
            .iter_mut()
            .filter(|(p, b, leader)| {
                !leader && p.riding.is_none() && b.grounded && on(plate, &b.rect)
            })
            .collect();
        let weight: u32 = here.iter().map(|(p, ..)| p.value).sum();
        if weight < plate.weight {
            continue;
        }
        for (p, body, _) in &mut here {
            if !p.parked {
                p.parked = true;
                fx.say(super::top_center(&body.rect), "Zzz");
            }
        }
    }
}

/// Is it safe to step forward: is there ground (not a hazard) somewhere
/// below the leading edge, within a few tiles?
pub fn safe_step(grid: &TileGrid, rect: &Aabb, dir: f32) -> bool {
    const LOOK_DOWN: i32 = 5;
    let edge_x = if dir > 0.0 {
        rect.max.x + TILE * 0.25
    } else {
        rect.min.x - TILE * 0.25
    };
    let tx = (edge_x / TILE).floor() as i32;
    let top = (rect.min.y / TILE).round() as i32 - 1;
    for y in (top - LOOK_DOWN..=top).rev() {
        match grid.get(tx, y) {
            Tile::Solid | Tile::OneWay => return true,
            Tile::Lava | Tile::Spikes => return false,
            Tile::Empty => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn followers_avoid_lava_and_pits() {
        let g = TileGrid::from_ascii(&["........", "........", "###..###", "###LL###", "########"]);
        let on_left = Aabb::new(Vec2::new(2.0, 3.0) * TILE, Vec2::splat(TILE));
        assert!(!safe_step(&g, &on_left, 1.0), "lava ahead");
        assert!(safe_step(&g, &on_left, -1.0), "solid behind");
        let cliff = TileGrid::from_ascii(&["....", "##..", "##.."]);
        let edge = Aabb::new(Vec2::new(1.0, 2.0) * TILE, Vec2::splat(TILE));
        assert!(!safe_step(&cliff, &edge, 1.0), "bottomless drop");
    }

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
