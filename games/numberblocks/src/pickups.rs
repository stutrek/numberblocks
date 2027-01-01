//! Blocks lying around the level, and blocks knocked off by hazards.

use bevy::prelude::*;

use crate::game::Game;
use crate::level::spawn::LevelEntity;
use crate::physics::{Aabb, TILE, move_and_collide};
use crate::piece::{Body, GRAVITY, MAX_FALL, Piece, bottom_center, rect_at, refit, top_center};
use crate::render::{INK, Paint, block, block_style, ink_on, rounded, tinted};

#[derive(Component)]
pub struct Pickup {
    pub value: u32,
    /// Seconds before it can be collected (popped blocks).
    pub delay: f32,
    /// Bottom-left corner of the pickup.
    pub pos: Vec2,
    /// Placed in the level (counts toward "found them all"), rather than
    /// knocked off a piece.
    pub placed: bool,
    /// A "x2" pickup: doubles the piece instead of adding `value`.
    pub double: bool,
    /// One of a row of blocks worth the same, taken one after another to
    /// skip count: "3, 6, 9", then "3 x 3 = 9".
    pub bundle: Option<Bundle>,
}

/// Which row of bundle blocks a block belongs to, and how many are in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bundle {
    pub id: u32,
    pub of: u32,
}

const PICKUP_SIZE: f32 = TILE * 0.8;

impl Pickup {
    /// The pickup's box when its tile's bottom-left is at `pos`.
    pub fn rect_at(pos: Vec2) -> Aabb {
        let inset = (TILE - PICKUP_SIZE) / 2.0;
        Aabb::new(pos + Vec2::splat(inset), Vec2::splat(PICKUP_SIZE))
    }

    /// Spawn a pickup with its tile's bottom-left at `pos`. With `vel`, it's
    /// a popped block that flies out and falls.
    pub fn spawn(commands: &mut Commands, value: u32, pos: Vec2, vel: Option<Vec2>) {
        Self::spawn_kind(commands, value, false, vel.is_none(), pos, vel, None);
    }

    /// Spawn one block of a bundle: a row of blocks worth `value` each.
    pub fn spawn_bundle(commands: &mut Commands, value: u32, bundle: Bundle, pos: Vec2) {
        Self::spawn_kind(commands, value, false, true, pos, None, Some(bundle));
    }

    /// Spawn a block that doesn't count toward "found them all" (one that
    /// comes back every round of a staircase level).
    pub fn spawn_uncounted(commands: &mut Commands, value: u32, double: bool, pos: Vec2) {
        Self::spawn_kind(commands, value, double, false, pos, None, None);
    }

    /// Spawn a "x2" pickup placed in the level: it doubles whoever takes it.
    pub fn spawn_double(commands: &mut Commands, pos: Vec2) {
        Self::spawn_kind(commands, 2, true, false, pos, None, None);
    }

    fn spawn_kind(
        commands: &mut Commands,
        value: u32,
        double: bool,
        placed: bool,
        pos: Vec2,
        vel: Option<Vec2>,
        bundle: Option<Bundle>,
    ) {
        let rect = Self::rect_at(pos);
        // A doubler is gold, so it doesn't look like a block of some number.
        // A bundle block is a white card with its number's blocks on it.
        let (fill, border) = if double {
            (Color::srgb(1.0, 0.84, 0.2), Color::srgb(0.75, 0.5, 0.05))
        } else if bundle.is_some() {
            (
                Color::WHITE,
                crate::render::darker(crate::render::ray_color(value), 0.8),
            )
        } else {
            block_style(value, 0)
        };
        // Its label sits above it, off the blocks.
        let label_y = if bundle.is_some() {
            PICKUP_SIZE / 2.0 + 9.0
        } else {
            0.0
        };
        let label = if double {
            "x2".to_string()
        } else {
            format!("+{value}")
        };
        // A plain block is drawn like any other; the gold doubler and the
        // white bundle card are a frame with a face on it.
        let plain = !double && bundle.is_none();
        let size = Vec2::splat(PICKUP_SIZE);
        let (body, face, ink) = if plain {
            (block(value, 0, PICKUP_SIZE), Color::NONE, ink_on(fill))
        } else {
            let frame = rounded(border, size, 5.5);
            (frame, fill, INK)
        };
        let mut e = commands.spawn((
            LevelEntity,
            Pickup {
                value,
                delay: if vel.is_some() { 0.8 } else { 0.0 },
                pos: rect.min,
                placed,
                double,
                bundle,
            },
            Transform::from_translation(rect.center().extend(5.0)),
            Visibility::default(),
            children![
                // A soft light behind it: "come and get me".
                (
                    tinted(
                        Paint::Glow,
                        Vec2::splat(PICKUP_SIZE * 2.3),
                        Color::srgba(1.0, 0.97, 0.75, 0.85),
                    ),
                    Transform::from_xyz(0.0, 0.0, -0.02),
                ),
                (body, Transform::default()),
                (
                    rounded(face, size - 5.0, 4.0),
                    Transform::from_xyz(0.0, 0.0, 0.01),
                ),
                (
                    Text2d::new(label),
                    TextFont::from_font_size(if value > 9 { 13.0 } else { 15.5 }),
                    TextColor(ink),
                    Transform::from_xyz(0.0, label_y, 0.03),
                ),
            ],
        ));
        if bundle.is_some() {
            // Its blocks as the flattest near-square shape: 6 is 3 x 2.
            let s = crate::piece::shape::shapes_for(value)
                .into_iter()
                .filter(|s| s.cols >= s.rows)
                .min_by_key(|s| s.cols - s.rows)
                .unwrap_or(crate::piece::shape::Shape::new(value, 1));
            let cell = (PICKUP_SIZE - 8.0) / s.cols.max(s.rows) as f32;
            e.with_children(|c| {
                for r in 0..s.rows {
                    for col in 0..s.cols {
                        let at = Vec2::new(
                            (col as f32 - (s.cols as f32 - 1.0) / 2.0) * cell,
                            (r as f32 - (s.rows as f32 - 1.0) / 2.0) * cell,
                        );
                        c.spawn((
                            block(value, r * s.cols + col, cell - 0.5),
                            Transform::from_translation(at.extend(0.015)),
                        ));
                    }
                }
            });
        }
        if let Some(v) = vel {
            let mut body = Body::new(rect);
            body.vel = v;
            e.insert(body);
        }
    }
}

/// Popped blocks fly, fall and land.
pub fn pickup_physics(
    time: Res<Time>,
    game: Res<Game>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Pickup, &mut Body)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut body) in &mut q {
        p.delay -= dt;
        if game.level.kind == crate::level::LevelKind::Rocket {
            // Space: drift and slow down.
            body.vel *= 1.0 - (1.5 * dt).min(1.0);
        } else {
            body.vel.y = (body.vel.y - GRAVITY * dt).max(-MAX_FALL);
        }
        let delta = body.vel * dt;
        let mut rect = body.rect;
        let res = move_and_collide(&game.level.grid, &mut rect, delta, &game.gate_solids);
        body.rect = rect;
        if res.hit_x {
            body.vel.x = -body.vel.x * 0.5;
        }
        if res.hit_down || res.hit_up {
            body.vel.y = 0.0;
            if res.hit_down {
                body.vel.x *= 0.8;
            }
        }
        p.pos = body.rect.min;
        let in_hazard = game.level.grid.any_hazard(body.rect.shrunk(4.0));
        if body.rect.max.y < -TILE * 2.0 || in_hazard {
            commands.entity(e).despawn();
        }
    }
}

pub fn animate_pickups(time: Res<Time>, mut q: Query<(&Pickup, &mut Transform, Has<Body>)>) {
    let t = time.elapsed_secs();
    for (p, mut tf, moving) in &mut q {
        let bob = if moving {
            0.0
        } else {
            (t * 3.0 + p.pos.x * 0.1).sin() * 3.0
        };
        tf.translation = (p.pos + Vec2::splat(PICKUP_SIZE / 2.0) + Vec2::new(0.0, bob)).extend(5.0);
    }
}

/// What taking a bundle block says, and the run of them kept up to date: a
/// skip count while the piece takes them ("3, 6"), and with the last the
/// times sum and what it adds up to ("3 x 3 = 9, 4 + 9 = 13"). A run starts
/// again if another piece takes one.
fn bundle_sum(game: &mut Game, b: Bundle, who: Entity, value: u32, each: u32) -> String {
    let run = game.bundles.entry(b.id).or_insert((who, 0, value));
    if run.0 != who {
        *run = (who, 0, value);
    }
    run.1 += 1;
    let (taken, before) = (run.1, run.2);
    if taken < b.of {
        crate::numbers::skip_count(each, taken)
    } else {
        let all = each * taken;
        format!(
            "{}, {}",
            crate::numbers::times(taken, each),
            crate::numbers::plus(before, all)
        )
    }
}

/// A piece touching a pickup grows by its value, if the new shape fits.
pub fn collect_pickups(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<kit::fx::Fx>,
    pickups: Query<(Entity, &Pickup)>,
    // A racer only grows at race gates (`race::run_race`).
    mut pieces: Query<
        (Entity, &mut Piece, &mut Body, Has<crate::rocket::Rocket>),
        (Without<Pickup>, Without<crate::race::Racer>),
    >,
) {
    for (pe, pickup) in &pickups {
        if pickup.delay > 0.0 {
            continue;
        }
        let prect = Aabb::new(pickup.pos, Vec2::splat(PICKUP_SIZE));
        for (who, mut piece, mut body, rocket) in &mut pieces {
            if !body.rect.overlaps(&prect) {
                continue;
            }
            let new_value = if pickup.double {
                piece.value * 2
            } else {
                piece.value + pickup.value
            };
            // Rockets carry extra blocks as boosters. Riders keep their ray's
            // rows (or columns), so they only take blocks that keep the number
            // a multiple of them. Everyone else needs a shape that fits.
            let new_shape = if rocket {
                Some((piece.shape, body.rect))
            } else if let Some(riding) = piece.riding {
                riding
                    .shape_for(new_value)
                    .map(|s| (s, rect_at(bottom_center(&body.rect), s)))
            } else {
                refit(&game, piece.shape, body.rect, new_value)
            };
            let Some((s, rect)) = new_shape else {
                continue;
            };
            let sum = if pickup.double {
                crate::numbers::times(piece.value, 2)
            } else if let Some(b) = pickup.bundle {
                bundle_sum(&mut game, b, who, piece.value, pickup.value)
            } else {
                crate::numbers::plus(piece.value, pickup.value)
            };
            fx.say(top_center(&rect), sum);
            piece.value = new_value;
            piece.shape = s;
            body.rect = rect;
            if pickup.placed {
                // A hidden block found: a twinkle of gold as well.
                game.found += pickup.value;
                fx.add(kit::fx::Burst::sparkle(
                    prect.center(),
                    Color::srgb(1.0, 0.8, 0.1),
                ));
            }
            piece.feel(crate::piece::Mood::Happy, 0.8);
            sfx.play(crate::sound::Sound::Collect(new_value));
            fx.add(kit::fx::Burst::sparkle(
                prect.center(),
                crate::render::ray_color(new_value),
            ));
            commands.entity(pe).despawn();
            break;
        }
    }
}
