//! The player's pieces: stacks of unit blocks. One piece is the leader and the
//! rest follow it, unless they've been told to wait.

pub mod actions;
pub mod follow;
pub mod shape;

use bevy::prelude::*;

use crate::physics::{Aabb, Solid, TILE, TileGrid, fits};
use shape::Shape;

pub const RUN_SPEED: f32 = 7.0 * TILE;
pub const GRAVITY: f32 = 2000.0;
/// Jump speed giving a peak of about 3.5 tiles.
pub const JUMP_SPEED: f32 = 670.0;
pub const MAX_FALL: f32 = 900.0;
pub const COYOTE_TIME: f32 = 0.1;
pub const JUMP_BUFFER: f32 = 0.12;
pub const INVULNERABLE_TIME: f32 = 1.2;
/// How fast an idle piece slides to line up with the tile grid, so it can
/// drop down exact-width tubes.
pub const SNAP_SPEED: f32 = 4.0 * TILE;

#[derive(Component, Debug)]
pub struct Piece {
    pub value: u32,
    pub shape: Shape,
    /// Position in the follow chain; lower numbers follow closer.
    pub order: u32,
    /// Told to wait: doesn't follow the leader.
    pub parked: bool,
    pub facing: f32,
    pub invulnerable: f32,
    /// Seconds left of the "can't do that" wobble.
    pub wobble: f32,
}

impl Piece {
    pub fn new(value: u32, shape: Shape, order: u32) -> Self {
        Self { value, shape, order, parked: false, facing: 1.0, invulnerable: 0.0, wobble: 0.0 }
    }
}

pub fn shape_size(s: Shape) -> Vec2 {
    Vec2::new(s.cols as f32, s.rows as f32) * TILE
}

/// The piece the player is controlling.
#[derive(Component)]
pub struct Leader;

/// A moving box in the world: pieces and popped-out blocks.
#[derive(Component, Debug, Clone, Copy)]
pub struct Body {
    pub rect: Aabb,
    pub vel: Vec2,
    pub grounded: bool,
    pub blocked_x: bool,
}

impl Body {
    pub fn new(rect: Aabb) -> Self {
        Self { rect, vel: Vec2::ZERO, grounded: false, blocked_x: false }
    }
}

/// Movement intent for a piece this tick, from the player or the follow AI.
#[derive(Component, Default, Debug)]
pub struct Intent {
    pub dir: f32,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub coyote: f32,
    pub jump_buffer: f32,
}

/// Rect for `shape` standing with its bottom-centre at `anchor`.
pub fn rect_at(anchor: Vec2, shape: Shape) -> Aabb {
    let size = shape_size(shape);
    Aabb::new(Vec2::new(anchor.x - size.x / 2.0, anchor.y), size)
}

pub fn bottom_center(r: &Aabb) -> Vec2 {
    Vec2::new(r.center().x, r.min.y)
}

/// Find a place for `shape` near `anchor` (bottom-centre), trying small
/// sideways nudges. Returns the first rect that fits.
pub fn place_near(grid: &TileGrid, anchor: Vec2, shape: Shape, extra: &[Solid]) -> Option<Aabb> {
    const NUDGES: [f32; 5] = [0.0, -0.5, 0.5, -1.0, 1.0];
    NUDGES
        .iter()
        .map(|n| rect_at(anchor + Vec2::new(n * TILE, 0.0), shape))
        .find(|r| fits(grid, *r, extra))
}

/// The first of `candidates` that fits near `anchor`, with its rect.
pub fn first_fit(
    grid: &TileGrid,
    anchor: Vec2,
    candidates: &[Shape],
    extra: &[Solid],
) -> Option<(Shape, Aabb)> {
    candidates.iter().find_map(|s| place_near(grid, anchor, *s, extra).map(|r| (*s, r)))
}

pub fn spawn_piece(commands: &mut Commands, value: u32, shape: Shape, rect: Aabb, order: u32, leader: bool, facing: f32) -> Entity {
    let mut piece = Piece::new(value, shape, order);
    piece.facing = facing;
    let mut e = commands.spawn((
        piece,
        Body::new(rect),
        Intent::default(),
        crate::render::PieceVisual::default(),
        crate::level::spawn::LevelEntity,
        Transform::from_translation(rect.min.extend(10.0)),
        Visibility::default(),
    ));
    if leader {
        e.insert(Leader);
    }
    e.id()
}

/// Apply intents, gravity and collisions to every piece. Pieces pass through
/// each other sideways but can stand on each other's heads.
pub fn move_pieces(
    time: Res<Time>,
    game: Res<crate::game::Game>,
    mut q: Query<(Entity, &mut Piece, &mut Body, &mut Intent)>,
) {
    let dt = time.delta_secs();
    let mut rects: Vec<(Entity, Aabb)> = q.iter().map(|(e, _, b, _)| (e, b.rect)).collect();
    // Lowest first, so a piece standing on another moves after it.
    rects.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    let order: Vec<Entity> = rects.iter().map(|r| r.0).collect();

    for e in order {
        let Ok((_, mut piece, mut body, mut intent)) = q.get_mut(e) else { continue };
        let mut extra = game.gate_solids.clone();
        extra.extend(rects.iter().filter(|r| r.0 != e).map(|r| Solid { rect: r.1, one_way: true }));

        // Forgiving jumps: coyote time after leaving a ledge, and a buffer
        // for pressing jump just before landing.
        intent.coyote = if body.grounded { COYOTE_TIME } else { (intent.coyote - dt).max(0.0) };
        intent.jump_buffer =
            if intent.jump_pressed { JUMP_BUFFER } else { (intent.jump_buffer - dt).max(0.0) };
        intent.jump_pressed = false;

        let mut dx = intent.dir * RUN_SPEED * dt;
        if intent.dir != 0.0 {
            piece.facing = intent.dir;
        } else if body.grounded {
            // Idle: slide to line up with the grid so tubes are easy to enter.
            let target = (body.rect.min.x / TILE).round() * TILE;
            dx = (target - body.rect.min.x).clamp(-SNAP_SPEED * dt, SNAP_SPEED * dt);
        }

        body.vel.y = (body.vel.y - GRAVITY * dt).max(-MAX_FALL);
        if intent.jump_buffer > 0.0 && intent.coyote > 0.0 {
            body.vel.y = JUMP_SPEED;
            intent.jump_buffer = 0.0;
            intent.coyote = 0.0;
        }
        // Let go of jump early for a short hop.
        if !intent.jump_held && body.vel.y > JUMP_SPEED * 0.45 {
            body.vel.y = JUMP_SPEED * 0.45;
        }

        let mut rect = body.rect;
        if intent.dir != 0.0 && body.grounded && drop_into_hole(&game.level.grid, &mut rect, dx, &extra) {
            dx = 0.0;
        }
        let res = crate::physics::move_and_collide(&game.level.grid, &mut rect, Vec2::new(dx, body.vel.y * dt), &extra);
        body.rect = rect;
        body.grounded = res.hit_down;
        body.blocked_x = res.hit_x;
        if res.hit_down || res.hit_up {
            body.vel.y = 0.0;
        }
        if let Some(r) = rects.iter_mut().find(|r| r.0 == e) {
            r.1 = rect;
        }
    }
}

/// Running over a hole exactly your width would never line up perfectly, so
/// when a piece passes within a few pixels of one, snap it over the hole and
/// let it fall in.
fn drop_into_hole(grid: &TileGrid, rect: &mut Aabb, dx: f32, extra: &[Solid]) -> bool {
    const CATCH: f32 = 6.0;
    let next_x = rect.min.x + dx;
    let aligned = (next_x / TILE).round() * TILE;
    if (next_x - aligned).abs() > CATCH.max(dx.abs()) {
        return false;
    }
    let candidate = Aabb::new(Vec2::new(aligned, rect.min.y), rect.size());
    if !fits(grid, candidate, extra) {
        return false;
    }
    let mut probe = candidate;
    let res = crate::physics::move_and_collide(grid, &mut probe, Vec2::new(0.0, -2.0), extra);
    if res.hit_down {
        return false;
    }
    *rect = candidate;
    true
}
