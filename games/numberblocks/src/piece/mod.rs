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
    /// The ray track being ridden, if any.
    pub riding: Option<Riding>,
    /// Seconds before a ray can be ridden again after leaving one.
    pub ray_cooldown: f32,
    /// For a follower: the ray the leader took, which it may follow onto.
    /// Followers never get on any other ray.
    pub ray_pass: Option<Entity>,
    /// Seconds of own-ray flight left; refills on the ground.
    pub ray_energy: f32,
    /// Which jets are showing this tick (for drawing).
    pub jets: Jets,
    /// For a follower far behind: seconds without getting closer, and the
    /// closest it has got. Only a stuck follower jumps to the leader.
    pub lost: f32,
    pub lost_best: f32,
    /// How the face looks, and for how many more seconds.
    pub mood: Mood,
    pub mood_t: f32,
}

/// A piece's face says how it feels, for children who can't read the
/// words: a smile for good things, a frown for "can't do that".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    Plain,
    /// Big smile, eyes shut with joy.
    Happy,
    /// Frown and worried brows: hurt, or told no.
    Oops,
    /// Round mouth, big eyes.
    Wow,
}

impl Piece {
    /// Show `mood` on the face for `secs`.
    pub fn feel(&mut self, mood: Mood, secs: f32) {
        self.mood = mood;
        self.mood_t = secs;
    }
}

/// Riding a ray track: which ray, the velocity it gives, and its rule.
#[derive(Clone, Copy, Debug)]
pub struct Riding {
    pub ray: Entity,
    pub vel: Vec2,
    pub k: u32,
    pub vertical: bool,
}

impl Riding {
    /// The shape for a new value while riding (after collecting a block).
    pub fn shape_for(&self, value: u32) -> Option<Shape> {
        shape::ray_shape(self.k, self.vertical, value)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Jets {
    /// One jet down from every column.
    pub down: bool,
    /// One jet out of the back of every row.
    pub side: bool,
}

pub const RAY_ENERGY: f32 = 1.2;
/// Upward push from own rays, per column, shared by every block.
pub const RAY_LIFT: f32 = 2700.0;

impl Piece {
    pub fn new(value: u32, shape: Shape, order: u32) -> Self {
        Self {
            value,
            shape,
            order,
            parked: false,
            facing: 1.0,
            invulnerable: 0.0,
            wobble: 0.0,
            riding: None,
            ray_cooldown: 0.0,
            ray_pass: None,
            ray_energy: RAY_ENERGY,
            jets: Jets::default(),
            lost: 0.0,
            lost_best: f32::MAX,
            mood: Mood::Plain,
            mood_t: 0.0,
        }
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
    /// Where `rect.min` was at the start of this fixed tick, so drawing can
    /// blend between ticks (see `drawn_min`).
    pub prev: Vec2,
}

/// Further than this between two ticks is a jump (respawn, a race track
/// looping back), drawn at once rather than slid across.
const TELEPORT: f32 = 3.0 * TILE;

impl Body {
    pub fn new(rect: Aabb) -> Self {
        Self {
            rect,
            vel: Vec2::ZERO,
            grounded: false,
            blocked_x: false,
            prev: rect.min,
        }
    }

    /// Where to draw the bottom-left corner, `a` (0..1) of the way from the
    /// last fixed tick to the next. Gameplay runs at a fixed 60 Hz but the
    /// screen draws whenever it likes; without this, a frame that falls
    /// between ticks (or gets two) makes moving pieces stutter.
    pub fn drawn_min(&self, a: f32) -> Vec2 {
        if self.prev.distance(self.rect.min) > TELEPORT {
            self.rect.min
        } else {
            self.prev.lerp(self.rect.min, a)
        }
    }
}

/// First thing each fixed tick: remember where every body was.
pub fn remember_positions(mut bodies: Query<&mut Body>) {
    for mut b in &mut bodies {
        b.prev = b.rect.min;
    }
}

/// Movement intent for a piece this tick, from the player or the follow AI.
#[derive(Component, Default, Debug)]
pub struct Intent {
    pub dir: f32,
    pub jump_pressed: bool,
    pub jump_held: bool,
    /// Holding the rays button: fly on your own rays.
    pub rays: bool,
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

pub fn top_center(r: &Aabb) -> Vec2 {
    Vec2::new(r.center().x, r.max.y)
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
    candidates
        .iter()
        .find_map(|s| place_near(grid, anchor, *s, extra).map(|r| (*s, r)))
}

/// The shape and rect a piece of `shape` at `rect` takes when it becomes
/// worth `value`: the nearest shape to its current one that has room where
/// it stands, or `None` if none does.
pub fn refit(
    game: &crate::game::Game,
    shape: Shape,
    rect: Aabb,
    value: u32,
) -> Option<(Shape, Aabb)> {
    first_fit(
        &game.level.grid,
        bottom_center(&rect),
        &shape::resize_candidates(shape, value),
        &game.gate_solids,
    )
}

pub fn spawn_piece(
    commands: &mut Commands,
    value: u32,
    shape: Shape,
    rect: Aabb,
    order: u32,
    leader: bool,
    facing: f32,
) -> Entity {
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

/// Count down the per-piece timers: invulnerability after a hit, the
/// "can't do that" wobble, and the pause before riding another ray.
pub fn tick_timers(time: Res<Time>, mut pieces: Query<&mut Piece>) {
    let dt = time.delta_secs();
    for mut p in &mut pieces {
        p.invulnerable = (p.invulnerable - dt).max(0.0);
        p.wobble = (p.wobble - dt).max(0.0);
        p.ray_cooldown = (p.ray_cooldown - dt).max(0.0);
        if p.mood_t > 0.0 {
            p.mood_t -= dt;
            if p.mood_t <= 0.0 {
                p.mood = Mood::Plain;
            }
        }
    }
}

/// Apply intents, gravity and collisions to every piece. Pieces pass through
/// each other sideways but can stand on each other's heads.
pub fn move_pieces(
    time: Res<Time>,
    game: Res<crate::game::Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut q: Query<
        (
            Entity,
            &mut Piece,
            &mut Body,
            &mut Intent,
            Has<crate::rocket::Rocket>,
            Has<Leader>,
            // A racer is moved by `race::run_race` instead.
        ),
        // A piece being copied on a copy pad holds still.
        (
            Without<crate::race::Racer>,
            Without<crate::copy_pad::Copying>,
        ),
    >,
) {
    let dt = time.delta_secs();
    let rays_level = game.level.kind == crate::level::LevelKind::Rays;
    let mut rects: Vec<(Entity, Aabb)> = q.iter().map(|(e, _, b, ..)| (e, b.rect)).collect();
    // Lowest first, so a piece standing on another moves after it.
    rects.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    let order: Vec<Entity> = rects.iter().map(|r| r.0).collect();

    for e in order {
        let Ok((_, mut piece, mut body, mut intent, rocket, leader)) = q.get_mut(e) else {
            continue;
        };
        let mut extra = game.solids_for(piece.shape);
        extra.extend(rects.iter().filter(|r| r.0 != e).map(|r| Solid {
            rect: r.1,
            one_way: true,
        }));
        piece.jets = Jets::default();

        // Forgiving jumps: coyote time after leaving a ledge, and a buffer
        // for pressing jump just before landing.
        intent.coyote = if body.grounded {
            COYOTE_TIME
        } else {
            (intent.coyote - dt).max(0.0)
        };
        intent.jump_buffer = if intent.jump_pressed {
            JUMP_BUFFER
        } else {
            (intent.jump_buffer - dt).max(0.0)
        };
        intent.jump_pressed = false;
        if intent.dir != 0.0 {
            piece.facing = intent.dir;
        }

        let mut dx = if rocket {
            steer_rocket(&game, &mut body, &mut intent, dt)
        } else if let Some(riding) = piece.riding {
            ride(&mut piece, &mut body, &mut intent, riding, dt)
        } else {
            walk(
                &mut piece,
                &mut body,
                &mut intent,
                &mut sfx,
                leader,
                rays_level,
                dt,
            )
        };

        let mut rect = body.rect;
        if !rocket
            && piece.riding.is_none()
            && intent.dir != 0.0
            && body.grounded
            && drop_into_hole(&game.level.grid, &mut rect, dx, &extra)
        {
            dx = 0.0;
        }
        let res = crate::physics::move_and_collide(
            &game.level.grid,
            &mut rect,
            Vec2::new(dx, body.vel.y * dt),
            &extra,
        );
        // The top of the level is a ceiling.
        let top = game.level.size_px().y;
        if rect.max.y > top {
            rect = rect.translated(Vec2::new(0.0, top - rect.max.y));
            body.vel.y = body.vel.y.min(0.0);
        }
        body.rect = rect;
        body.grounded = res.hit_down;
        body.blocked_x = res.hit_x;
        if res.hit_down || res.hit_up {
            body.vel.y = 0.0;
        }
        if rocket && res.hit_x {
            body.vel.x *= -0.3;
        }
        // A ray that runs into a wall drops you off.
        if let Some(r) = piece.riding
            && ((!r.vertical && res.hit_x) || (r.vertical && (res.hit_up || res.hit_down)))
        {
            piece.riding = None;
            piece.ray_cooldown = 0.4;
        }
        if let Some(r) = rects.iter_mut().find(|r| r.0 == e) {
            r.1 = rect;
        }
    }
}

/// A rocket steers and thrusts (see `rocket::fly`). Returns how far it moves
/// across this tick.
fn steer_rocket(game: &crate::game::Game, body: &mut Body, intent: &mut Intent, dt: f32) -> f32 {
    // Blasting off from a land level ends it: the rocket flies itself up
    // and away.
    if game.level.kind != crate::level::LevelKind::Rocket {
        intent.jump_held = true;
        intent.dir = 0.0;
    }
    crate::rocket::fly(body, intent, dt);
    body.vel.x * dt
}

/// Carried by a ray track; jump to get off. Vertical rays push on your
/// columns (jets below), horizontal ones on your rows. Returns how far it
/// moves across this tick.
fn ride(piece: &mut Piece, body: &mut Body, intent: &mut Intent, riding: Riding, dt: f32) -> f32 {
    let ride = riding.vel;
    body.vel = ride;
    if riding.vertical {
        piece.jets.down = true;
    } else {
        piece.jets.side = true;
    }
    if intent.jump_buffer > 0.0 {
        piece.riding = None;
        piece.ray_cooldown = 0.4;
        body.vel = Vec2::new(ride.x, JUMP_SPEED);
        intent.jump_buffer = 0.0;
    }
    ride.x * dt
}

/// Walk, jump and fly on your own rays. Each column pushes up and every
/// block weighs it down, so flat shapes fly and tall ones only float; each
/// row pushes sideways, so tall shapes are quicker across. Returns how far
/// it moves across this tick.
fn walk(
    piece: &mut Piece,
    body: &mut Body,
    intent: &mut Intent,
    sfx: &mut crate::sound::Sfx,
    leader: bool,
    rays_level: bool,
    dt: f32,
) -> f32 {
    let flying = rays_level && intent.rays && piece.ray_energy > 0.0;
    let rows = piece.shape.rows as f32;
    let mut speed = RUN_SPEED;
    if flying {
        piece.ray_energy = (piece.ray_energy - dt).max(0.0);
        piece.jets.down = true;
        if intent.dir != 0.0 {
            piece.jets.side = true;
            speed *= (0.7 + 0.15 * rows).min(1.6);
        }
    } else if body.grounded {
        piece.ray_energy = (piece.ray_energy + dt * 1.5).min(RAY_ENERGY);
    }

    let mut dx = intent.dir * speed * dt;
    if intent.dir == 0.0 && body.grounded {
        // Idle: slide to line up with the grid so tubes are easy to enter.
        let target = (body.rect.min.x / TILE).round() * TILE;
        dx = (target - body.rect.min.x).clamp(-SNAP_SPEED * dt, SNAP_SPEED * dt);
    }

    body.vel.y = (body.vel.y - GRAVITY * dt).max(-MAX_FALL);
    if flying {
        // Never fall fast on rays: tall shapes float down gently.
        body.vel.y = (body.vel.y + RAY_LIFT / rows * dt).clamp(-150.0, 220.0);
    }
    if intent.jump_buffer > 0.0 && intent.coyote > 0.0 {
        if leader {
            sfx.play(crate::sound::Sound::Jump);
        }
        body.vel.y = JUMP_SPEED;
        intent.jump_buffer = 0.0;
        intent.coyote = 0.0;
    }
    // Let go of jump early for a short hop.
    if !flying && !intent.jump_held && body.vel.y > JUMP_SPEED * 0.45 {
        body.vel.y = JUMP_SPEED * 0.45;
    }
    dx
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
