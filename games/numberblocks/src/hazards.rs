//! Scenery that hurts: lava and spike tiles, and spinning fire bars.
//! Touching one knocks a block off the piece that touched it.

use bevy::prelude::*;

use crate::game::Game;
use crate::level::spawn::LevelEntity;
use crate::physics::TILE;
use crate::pickups::Pickup;
use crate::piece::{
    Body, INVULNERABLE_TIME, Piece, bottom_center, rect_at, refit, shape, top_center,
};
use crate::render::{Paint, rgb, tinted};
use crate::rocket::{Asteroid, Rocket, lose_booster};
use kit::rng::XorShift;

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
    /// A bar of `length` fireballs turning round `center` at `speed`
    /// degrees per second.
    pub fn spawn(commands: &mut Commands, center: Vec2, length: u32, speed: f32) {
        let bar = commands
            .spawn((
                LevelEntity,
                FireBar {
                    center,
                    length,
                    speed,
                    angle: 0.0,
                },
                tinted(Paint::Dot, Vec2::splat(17.0), rgb(52, 46, 66)),
                Transform::from_translation(center.extend(2.0)),
                children![(
                    tinted(Paint::Dot, Vec2::splat(5.5), rgb(150, 142, 168)),
                    Transform::from_xyz(-2.5, 2.5, 0.1),
                )],
            ))
            .id();
        for i in 1..=length {
            commands.spawn((
                LevelEntity,
                Fireball { bar, index: i },
                tinted(
                    Paint::Dot,
                    Vec2::splat(Fireball::RADIUS * 2.0),
                    rgb(255, 110, 20),
                ),
                Transform::from_translation(center.extend(3.0)),
                children![
                    (
                        tinted(Paint::Glow, Vec2::splat(46.0), rgb(255, 150, 40)),
                        Transform::from_xyz(0.0, 0.0, -0.1),
                    ),
                    (
                        tinted(Paint::Dot, Vec2::splat(15.0), rgb(255, 181, 46)),
                        Transform::from_xyz(0.0, -0.8, 0.1),
                    ),
                    (
                        tinted(Paint::Dot, Vec2::splat(8.0), rgb(255, 241, 160)),
                        Transform::from_xyz(0.0, -1.5, 0.2),
                    ),
                ],
            ));
        }
    }

    pub fn ball_pos(&self, index: u32) -> Vec2 {
        let a = self.angle.to_radians();
        self.center + Vec2::new(a.cos(), a.sin()) * (index as f32 * Fireball::SPACING)
    }
}

/// Where every fireball is now, as (centre, radius).
pub fn fireballs(bars: &Query<&FireBar>) -> Vec<(Vec2, f32)> {
    bars.iter()
        .flat_map(|bar| (1..=bar.length).map(move |i| (bar.ball_pos(i), Fireball::RADIUS)))
        .collect()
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
    game: Res<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<kit::fx::Fx>,
    bars: Query<&FireBar>,
    asteroids: Query<&Asteroid>,
    // A racer is never hurt: races have no hazards on the track.
    mut pieces: Query<(Entity, &mut Piece, &mut Body, Has<Rocket>), Without<crate::race::Racer>>,
    mut rng: Local<XorShift>,
) {
    for (e, mut piece, mut body, rocket) in &mut pieces {
        if piece.invulnerable > 0.0 {
            continue;
        }
        let hit_rect = body.rect.shrunk(3.0);
        let in_tiles = game.level.grid.any_hazard(hit_rect);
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
        fx.add(kit::fx::Burst::puff(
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
            lose_booster(&mut commands, &game, &mut fx, &mut rng, &mut piece, &body);
            continue;
        }
        let away = if body.vel.x.abs() > 1.0 {
            -body.vel.x.signum()
        } else {
            -piece.facing
        };
        knock_off(
            &mut commands,
            &game,
            &mut fx,
            e,
            &mut piece,
            &mut body,
            1,
            away,
        );
    }
}

/// Knock `n` blocks off a piece. They pop out of its top, flying towards
/// `away` (-1 left, 1 right), so they can be collected again. A piece worth
/// 1 is removed instead; one worth `n` or less keeps a single block.
pub fn knock_off(
    commands: &mut Commands,
    game: &Game,
    fx: &mut kit::fx::Fx,
    e: Entity,
    piece: &mut Piece,
    body: &mut Body,
    n: u32,
    away: f32,
) {
    piece.riding = None;
    let lost = if piece.value <= 1 {
        1
    } else {
        n.min(piece.value - 1)
    };
    for i in 0..lost {
        let top = Vec2::new(body.rect.center().x - TILE / 2.0, body.rect.max.y);
        let spread = 1.0 + i as f32 * 0.5;
        Pickup::spawn(
            commands,
            1,
            top,
            Some(Vec2::new(away * 160.0 * spread, 420.0 + 60.0 * i as f32)),
        );
    }
    if piece.value <= 1 {
        // Safe from anything else this tick, so it's only despawned once.
        piece.invulnerable = INVULNERABLE_TIME;
        commands.entity(e).despawn();
        return;
    }
    fx.say(
        top_center(&body.rect),
        crate::numbers::minus(piece.value, lost),
    );
    let new_value = piece.value - lost;
    // Nothing fits (wedged in a gap): shrink in place anyway.
    let (s, rect) = refit(game, piece.shape, body.rect, new_value).unwrap_or_else(|| {
        let s = shape::resize_candidates(piece.shape, new_value)[0];
        (s, rect_at(bottom_center(&body.rect), s))
    });
    piece.value = new_value;
    piece.shape = s;
    body.rect = rect;
    body.vel = Vec2::new(away * 120.0, 520.0);
    piece.invulnerable = INVULNERABLE_TIME;
    piece.feel(crate::piece::Mood::Oops, 1.2);
}
