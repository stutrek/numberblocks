//! Scenery that hurts: lava and spike tiles, and spinning fire bars.
//! Touching one knocks a block off the piece that touched it.

use bevy::prelude::*;

use crate::game::Game;
use crate::physics::TILE;
use crate::pickups::Pickup;
use crate::piece::{Body, INVULNERABLE_TIME, Piece, bottom_center, first_fit, rect_at, shape};
use crate::rocket::{Asteroid, Rocket};

#[derive(Component)]
pub struct FireBar {
    pub center: Vec2,
    pub length: u32,
    /// Degrees per second; negative turns clockwise.
    pub speed: f32,
    pub angle: f32,
}

#[derive(Component)]
pub struct Fireball {
    pub bar: Entity,
    pub index: u32,
}

impl Fireball {
    pub const RADIUS: f32 = 11.0;
    const SPACING: f32 = TILE * 0.85;
}

impl FireBar {
    pub fn ball_pos(&self, index: u32) -> Vec2 {
        let a = self.angle.to_radians();
        self.center + Vec2::new(a.cos(), a.sin()) * (index as f32 * Fireball::SPACING)
    }
}

pub fn spin_fire_bars(time: Res<Time>, mut bars: Query<&mut FireBar>) {
    for mut bar in &mut bars {
        bar.angle = (bar.angle + bar.speed * time.delta_secs()).rem_euclid(360.0);
    }
}

pub fn place_fireballs(bars: Query<&FireBar>, mut balls: Query<(&Fireball, &mut Transform)>) {
    for (ball, mut tf) in &mut balls {
        if let Ok(bar) = bars.get(ball.bar) {
            let p = bar.ball_pos(ball.index);
            tf.translation.x = p.x;
            tf.translation.y = p.y;
        }
    }
}

/// Knock a block off any piece touching a hazard.
pub fn hazard_damage(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<crate::fx::Fx>,
    bars: Query<&FireBar>,
    asteroids: Query<&Asteroid>,
    mut pieces: Query<(Entity, &mut Piece, &mut Body, Has<Rocket>), With<Piece>>,
) {
    let dt = time.delta_secs();
    for (e, mut piece, mut body, rocket) in &mut pieces {
        piece.invulnerable = (piece.invulnerable - dt).max(0.0);
        piece.wobble = (piece.wobble - dt).max(0.0);
        if piece.invulnerable > 0.0 {
            continue;
        }
        let hit_rect = body.rect.shrunk(3.0);
        let in_tiles = game
            .level
            .grid
            .tiles_in(hit_rect)
            .any(|(_, _, t)| t.is_hazard());
        let in_fire = bars.iter().any(|bar| {
            (1..=bar.length)
                .any(|i| hit_rect.overlaps_circle(bar.ball_pos(i), Fireball::RADIUS - 2.0))
        });
        let rock = asteroids
            .iter()
            .find(|a| hit_rect.overlaps_circle(a.pos(), a.radius - 2.0));
        if !(in_tiles || in_fire || rock.is_some()) {
            continue;
        }

        sfx.play(crate::sound::Sound::Hurt);
        fx.add(crate::fx::Burst::puff(
            body.rect.center(),
            crate::render::ray_color(piece.value),
        ));
        if rocket {
            // Rockets bounce off and lose a booster block, but stay a rocket.
            let from = rock
                .map(|a| a.pos())
                .unwrap_or(body.rect.center() - Vec2::Y);
            body.vel = (body.rect.center() - from).normalize_or(Vec2::Y) * 360.0;
            piece.invulnerable = INVULNERABLE_TIME;
            if piece.value > 10 {
                piece.value -= 1;
                let pos = body.rect.center() - Vec2::splat(TILE / 2.0);
                Pickup::spawn(&mut commands, 1, pos, Some(body.vel * -0.6));
            }
            continue;
        }
        piece.riding = None;

        // Pop a block out of the top, flying away from the hazard.
        let away = if body.vel.x.abs() > 1.0 {
            -body.vel.x.signum()
        } else {
            -piece.facing
        };
        let top = Vec2::new(body.rect.center().x - TILE / 2.0, body.rect.max.y);
        Pickup::spawn(&mut commands, 1, top, Some(Vec2::new(away * 160.0, 420.0)));

        if piece.value <= 1 {
            commands.entity(e).despawn();
            continue;
        }
        let new_value = piece.value - 1;
        let anchor = bottom_center(&body.rect);
        let candidates = shape::resize_candidates(piece.shape, new_value);
        let (s, rect) = first_fit(&game.level.grid, anchor, &candidates, &game.gate_solids)
            .unwrap_or((candidates[0], rect_at(anchor, candidates[0])));
        piece.value = new_value;
        piece.shape = s;
        body.rect = rect;
        body.vel = Vec2::new(away * 120.0, 520.0);
        piece.invulnerable = INVULNERABLE_TIME;
    }
}
