//! Blocks lying around the level, and blocks knocked off by hazards.

use bevy::prelude::*;

use crate::game::Game;
use crate::level::spawn::LevelEntity;
use crate::physics::{Aabb, TILE, move_and_collide};
use crate::piece::{Body, GRAVITY, MAX_FALL, Piece, bottom_center, first_fit, rect_at, shape};
use crate::render::{INK, block_style};

#[derive(Component)]
pub struct Pickup {
    pub value: u32,
    /// Seconds before it can be collected (popped blocks).
    pub delay: f32,
    pub home: Vec2,
}

const PICKUP_SIZE: f32 = TILE * 0.8;

impl Pickup {
    /// Spawn a pickup with its tile's bottom-left at `pos`. With `vel`, it's
    /// a popped block that flies out and falls.
    pub fn spawn(commands: &mut Commands, value: u32, pos: Vec2, vel: Option<Vec2>) {
        let inset = (TILE - PICKUP_SIZE) / 2.0;
        let rect = Aabb::new(pos + Vec2::splat(inset), Vec2::splat(PICKUP_SIZE));
        let (fill, border) = block_style(value, 0);
        let mut e = commands.spawn((
            LevelEntity,
            Pickup {
                value,
                delay: if vel.is_some() { 0.8 } else { 0.0 },
                home: rect.min,
            },
            Transform::from_translation(rect.center().extend(5.0)),
            Visibility::default(),
            children![
                Sprite::from_color(border, Vec2::splat(PICKUP_SIZE)),
                (
                    Sprite::from_color(fill, Vec2::splat(PICKUP_SIZE - 6.0)),
                    Transform::from_xyz(0.0, 0.0, 0.01)
                ),
                (
                    Text2d::new(if value > 1 {
                        format!("+{value}")
                    } else {
                        "+1".into()
                    }),
                    TextFont::from_font_size(14.0),
                    TextColor(INK),
                    Transform::from_xyz(0.0, 0.0, 0.02),
                ),
            ],
        ));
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
        p.home = body.rect.min;
        let in_hazard = game
            .level
            .grid
            .tiles_in(body.rect.shrunk(4.0))
            .any(|(_, _, t)| t.is_hazard());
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
            (t * 3.0 + p.home.x * 0.1).sin() * 3.0
        };
        tf.translation =
            (p.home + Vec2::splat(PICKUP_SIZE / 2.0) + Vec2::new(0.0, bob)).extend(5.0);
    }
}

/// A piece touching a pickup grows by its value, if the new shape fits.
pub fn collect_pickups(
    mut commands: Commands,
    game: Res<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<crate::fx::Fx>,
    pickups: Query<(Entity, &Pickup)>,
    mut pieces: Query<(&mut Piece, &mut Body, Has<crate::rocket::Rocket>), Without<Pickup>>,
) {
    for (pe, pickup) in &pickups {
        if pickup.delay > 0.0 {
            continue;
        }
        let prect = Aabb::new(pickup.home, Vec2::splat(PICKUP_SIZE));
        for (mut piece, mut body, rocket) in &mut pieces {
            if !body.rect.overlaps(&prect) {
                continue;
            }
            let new_value = piece.value + pickup.value;
            if rocket {
                // Rockets carry extra blocks as boosters.
                piece.value = new_value;
                sfx.play(crate::sound::Sound::Collect(new_value));
                fx.add(crate::fx::Burst::sparkle(
                    prect.center(),
                    crate::render::ray_color(new_value),
                ));
                commands.entity(pe).despawn();
                break;
            }
            if let Some((_, ride)) = piece.riding {
                // Riders keep their ray's rows (or columns), so they can only
                // take blocks that keep the number a multiple of them.
                let fixed_rows = ride.y != 0.0;
                let k = if fixed_rows {
                    piece.shape.rows
                } else {
                    piece.shape.cols
                };
                if !new_value.is_multiple_of(k) {
                    continue;
                }
                piece.shape = if fixed_rows {
                    shape::Shape::new(new_value / k, k)
                } else {
                    shape::Shape::new(k, new_value / k)
                };
                body.rect = rect_at(bottom_center(&body.rect), piece.shape);
                piece.value = new_value;
                sfx.play(crate::sound::Sound::Collect(new_value));
                fx.add(crate::fx::Burst::sparkle(
                    prect.center(),
                    crate::render::ray_color(new_value),
                ));
                commands.entity(pe).despawn();
                break;
            }
            let candidates = shape::resize_candidates(piece.shape, new_value);
            let Some((s, rect)) = first_fit(
                &game.level.grid,
                bottom_center(&body.rect),
                &candidates,
                &game.gate_solids,
            ) else {
                continue;
            };
            piece.value = new_value;
            piece.shape = s;
            body.rect = rect;
            sfx.play(crate::sound::Sound::Collect(new_value));
            fx.add(crate::fx::Burst::sparkle(
                prect.center(),
                crate::render::ray_color(new_value),
            ));
            commands.entity(pe).despawn();
            break;
        }
    }
}
