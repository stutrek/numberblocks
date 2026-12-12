//! Rocket levels: grow to ten, stand on the launch pad and count down from
//! ten to blast off. Then fly to the numbered planets: each one can only be
//! visited when you are exactly its number. Extra blocks ride along as
//! boosters; asteroids knock them off.

use bevy::prelude::*;

use crate::fx::{Burst, Fx};
use crate::game::{Game, Phase};
use crate::level::spawn::LevelEntity;
use crate::physics::{Aabb, TILE, fits};
use crate::pickups::Pickup;
use crate::piece::{Body, Intent, Leader, Piece, bottom_center};
use crate::render::{Art, INK, ray_color};
use crate::say::{Glyph, Pic, Say};
use crate::sound::{Sfx, Sound};
use crate::util::XorShift;

/// A piece that has become a rocket.
#[derive(Component)]
pub struct Rocket {
    pub thrusting: bool,
    /// Seconds since blast-off.
    pub flown: f32,
}

/// Counting down to blast off: `n` is the number being shown.
#[derive(Component)]
pub struct Countdown {
    pub n: u32,
    pub t: f32,
}

#[derive(Component)]
pub struct LaunchPad(pub Aabb);

#[derive(Component)]
pub struct Planet {
    pub center: Vec2,
    pub radius: f32,
    pub number: u32,
    pub visited: bool,
}

#[derive(Component)]
pub struct Asteroid {
    pub from: Vec2,
    pub to: Vec2,
    /// Tiles per second along the path.
    pub speed: f32,
    pub radius: f32,
    pub t: f32,
}

impl Asteroid {
    pub fn pos(&self) -> Vec2 {
        let len = self.from.distance(self.to);
        if len < 1.0 {
            return self.from;
        }
        // Back and forth along the path.
        let s = (self.t * self.speed * TILE / len).rem_euclid(2.0);
        let f = if s > 1.0 { 2.0 - s } else { s };
        self.from.lerp(self.to, f)
    }
}

pub const ROCKET_SIZE: Vec2 = Vec2::new(2.0 * TILE, 5.0 * TILE);
const COUNTDOWN_STEP: f32 = 0.32;

/// Rocket flight: hold jump to thrust, left and right to steer.
pub fn fly(body: &mut Body, intent: &Intent, dt: f32) {
    const SIDE_ACCEL: f32 = 900.0;
    const MAX_SIDE: f32 = 260.0;
    const GRAVITY: f32 = 380.0;
    const THRUST: f32 = 1050.0;
    body.vel.x += intent.dir * SIDE_ACCEL * dt;
    if intent.dir == 0.0 {
        body.vel.x *= 1.0 - (2.5 * dt).min(1.0);
    }
    body.vel.x = body.vel.x.clamp(-MAX_SIDE, MAX_SIDE);
    body.vel.y -= GRAVITY * dt;
    if intent.jump_held {
        body.vel.y += THRUST * dt;
    }
    body.vel.y = body.vel.y.clamp(-260.0, 270.0);
}

/// Spawn a launch pad, a planet or an asteroid from level data.
pub fn spawn_launch_pad(commands: &mut Commands, rect: Aabb) {
    let w = rect.size().x;
    commands.spawn((
        LevelEntity,
        LaunchPad(rect),
        Sprite::from_color(Color::srgb(0.55, 0.57, 0.62), Vec2::new(w, 10.0)),
        Transform::from_translation(Vec2::new(rect.center().x, rect.min.y + 5.0).extend(1.0)),
        children![
            (
                Sprite::from_color(Color::srgb(1.0, 0.82, 0.12), Vec2::new(w, 3.0)),
                Transform::from_xyz(0.0, 4.0, 0.1)
            ),
            (
                Text2d::new("10"),
                TextFont::from_font_size(14.0),
                TextColor(INK),
                Transform::from_xyz(0.0, -14.0, 0.1),
            ),
        ],
    ));
}

pub fn spawn_planet(
    commands: &mut Commands,
    art: &Art,
    mats: &mut Assets<ColorMaterial>,
    rect: Aabb,
    number: u32,
) {
    let radius = rect.size().min_element() / 2.0;
    let color = ray_color(number % 10).mix(&Color::WHITE, 0.15);
    let ring = if number >= 10 { Color::WHITE } else { color };
    commands.spawn((
        LevelEntity,
        Planet {
            center: rect.center(),
            radius,
            number,
            visited: false,
        },
        Transform::from_translation(rect.center().extend(0.3)),
        Visibility::default(),
        children![
            (
                Mesh2d(art.circle.clone()),
                MeshMaterial2d(mats.add(ring)),
                Transform::from_scale(Vec3::splat(radius + 5.0)),
            ),
            (
                Mesh2d(art.circle.clone()),
                MeshMaterial2d(mats.add(color)),
                Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::splat(radius)),
            ),
            (
                Text2d::new(number.to_string()),
                TextFont::from_font_size(30.0),
                TextColor(INK),
                Transform::from_xyz(0.0, 0.0, 0.2),
            ),
        ],
    ));
}

pub fn spawn_asteroid(commands: &mut Commands, art: &Art, rect: Aabb, offset: Vec2, speed: f32) {
    let radius = rect.size().min_element() / 2.0 * 0.9;
    let from = rect.center();
    commands.spawn((
        LevelEntity,
        Asteroid {
            from,
            to: from + offset * TILE,
            speed,
            radius,
            t: 0.0,
        },
        Mesh2d(art.circle.clone()),
        MeshMaterial2d(art.rock_mat.clone()),
        Transform::from_translation(from.extend(2.5)).with_scale(Vec3::splat(radius)),
        children![
            (
                Mesh2d(art.circle.clone()),
                MeshMaterial2d(art.crater_mat.clone()),
                Transform::from_xyz(-0.3, 0.25, 0.1).with_scale(Vec3::splat(0.28)),
            ),
            (
                Mesh2d(art.circle.clone()),
                MeshMaterial2d(art.crater_mat.clone()),
                Transform::from_xyz(0.35, -0.2, 0.1).with_scale(Vec3::splat(0.18)),
            ),
        ],
    ));
}

/// Standing on a launch pad as ten or more, jump starts the countdown.
/// Returns true if it used the jump.
pub fn try_launch(
    commands: &mut Commands,
    game: &mut Game,
    sfx: &mut Sfx,
    leader: Entity,
    piece: &mut Piece,
    body: &Body,
    pads: &Query<&LaunchPad>,
) -> bool {
    let on_pad = body.grounded
        && pads.iter().any(|p| {
            (body.rect.min.y - p.0.min.y).abs() < 4.0
                && body.rect.min.x < p.0.max.x
                && body.rect.max.x > p.0.min.x
        });
    if !on_pad {
        return false;
    }
    if piece.value < 10 {
        let why = crate::say::wants(
            Glyph::tagged(Pic::LaunchPad, 10),
            10,
            piece.value,
            format!("You're {}. Grow to 10 to become a rocket!", piece.value),
        );
        game.refuse_once(sfx, piece, why);
        return false;
    }
    commands.entity(leader).insert(Countdown {
        n: 10,
        t: COUNTDOWN_STEP,
    });
    true
}

pub fn countdown(
    mut commands: Commands,
    time: Res<Time>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    game: Res<Game>,
    mut q: Query<(Entity, &mut Countdown, &mut Body, &mut Piece)>,
) {
    for (e, mut c, mut body, mut piece) in &mut q {
        body.vel = Vec2::ZERO;
        // Stand up like a rocket (10 is 2 x 5) for the countdown.
        let upright = crate::piece::shape::default_shape(piece.value);
        if piece.shape != upright
            && let Some(rect) = crate::piece::place_near(
                &game.level.grid,
                bottom_center(&body.rect),
                upright,
                &game.gate_solids,
            )
        {
            piece.shape = upright;
            body.rect = rect;
            sfx.play(Sound::Reshape);
            fx.say(
                crate::piece::top_center(&rect),
                crate::numbers::times(upright.cols, upright.rows),
            );
        }
        c.t -= time.delta_secs();
        if c.t > 0.0 {
            continue;
        }
        c.t = COUNTDOWN_STEP;
        if c.n > 1 {
            c.n -= 1;
            sfx.play(Sound::Beep);
            continue;
        }
        sfx.play(Sound::BlastOff);
        piece.feel(crate::piece::Mood::Wow, 2.0);
        fx.add(Burst::smoke(bottom_center(&body.rect)));
        // Blast off!
        let anchor = bottom_center(&body.rect);
        body.rect = Aabb::new(
            Vec2::new(anchor.x - ROCKET_SIZE.x / 2.0, anchor.y),
            ROCKET_SIZE,
        );
        body.vel = Vec2::new(0.0, 360.0);
        commands.entity(e).remove::<Countdown>().insert(Rocket {
            thrusting: true,
            flown: 0.0,
        });
    }
}

pub fn move_asteroids(time: Res<Time>, mut q: Query<(&mut Asteroid, &mut Transform)>) {
    for (mut a, mut tf) in &mut q {
        a.t += time.delta_secs();
        let p = a.pos();
        tf.translation.x = p.x;
        tf.translation.y = p.y;
        tf.rotate_z(time.delta_secs() * 0.6);
    }
}

/// Visit planets by arriving with exactly their number. Visiting every
/// planet finishes a rocket level. A level with no planets (a land level
/// ending at a launch pad) finishes a moment after blast-off.
pub fn visit_planets(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    pics: Option<Res<crate::ui::pics::Pics>>,
    mut planets: Query<(Entity, &mut Planet)>,
    mut rockets: Query<(&mut Piece, &mut Body, &Rocket), With<Leader>>,
) {
    if game.phase != Phase::Playing {
        return;
    }
    let Ok((mut piece, mut body, rocket)) = rockets.single_mut() else {
        return;
    };
    if planets.is_empty() {
        if rocket.flown > 1.6 {
            game.phase = Phase::Complete;
            sfx.play(Sound::Complete);
            fx.add(Burst::confetti(body.rect.center()));
        }
        return;
    }
    for (pe, mut planet) in &mut planets {
        if planet.visited || !body.rect.overlaps_circle(planet.center, planet.radius) {
            continue;
        }
        if piece.value == planet.number {
            planet.visited = true;
            piece.feel(crate::piece::Mood::Happy, 1.5);
            sfx.play(Sound::Planet);
            fx.add(Burst::confetti(planet.center));
            fx.add(Burst::firework(
                planet.center,
                ray_color(planet.number % 10),
            ));
            game.toast(Say::new(
                vec![
                    Glyph::tagged(Pic::Planet, planet.number),
                    Glyph::icon(Pic::Star),
                ],
                format!("You visited planet {}!", planet.number),
            ));
            // A gold star stays over a planet you've visited.
            if let Some(pics) = &pics {
                let radius = planet.radius;
                commands.entity(pe).with_children(|c| {
                    c.spawn((
                        Sprite {
                            image: pics.get(Pic::Star).0,
                            custom_size: Some(Vec2::splat(40.0)),
                            ..default()
                        },
                        Transform::from_xyz(0.0, radius + 26.0, 0.3),
                    ));
                });
            }
        } else {
            let (more, verb) = if piece.value < planet.number {
                (planet.number - piece.value, "Collect")
            } else {
                (piece.value - planet.number, "Drop (Split)")
            };
            let why = crate::say::wants(
                Glyph::tagged(Pic::Planet, planet.number),
                planet.number,
                piece.value,
                format!(
                    "Planet {} needs exactly {}. You're {}: {verb} {more}!",
                    planet.number, planet.number, piece.value
                ),
            );
            game.refuse(&mut sfx, &mut piece, why);
            // Bounce off.
            let away = (body.rect.center() - planet.center).normalize_or(Vec2::Y);
            body.vel = away * 320.0;
        }
    }
    if !planets.is_empty() && planets.iter().all(|(_, p)| p.visited) {
        game.phase = Phase::Complete;
        sfx.play(Sound::Complete);
    }
}

/// While flying, Split drops one booster block out of a side.
pub fn jettison(
    commands: &mut Commands,
    game: &mut Game,
    sfx: &mut Sfx,
    fx: &mut crate::fx::Fx,
    rng: &mut XorShift,
    piece: &mut Piece,
    body: &Body,
) {
    if !lose_booster(commands, game, fx, rng, piece, body) {
        let why = Say::new(
            vec![
                Glyph::tagged(Pic::Rocket, 10),
                Glyph::icon(Pic::Split),
                Glyph::Not,
            ],
            "A rocket needs 10 blocks to fly. Keep them all!",
        );
        game.refuse(sfx, piece, why);
    }
}

/// A rocket above 10 loses one booster block, which flies out of a side.
/// False at 10, since a rocket never drops below 10.
pub fn lose_booster(
    commands: &mut Commands,
    game: &Game,
    fx: &mut crate::fx::Fx,
    rng: &mut XorShift,
    piece: &mut Piece,
    body: &Body,
) -> bool {
    if piece.value <= 10 {
        return false;
    }
    fx.say(
        crate::piece::top_center(&body.rect),
        crate::numbers::minus(piece.value, 1),
    );
    piece.value -= 1;
    pop_booster(commands, game, rng, body);
    true
}

/// Throw one booster block out of a random side of the rocket, at a random
/// height. It starts somewhere clear of the scenery, so it can't get stuck
/// in the ground or a wall.
pub fn pop_booster(commands: &mut Commands, game: &Game, rng: &mut XorShift, body: &Body) {
    let r = body.rect;
    let first = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
    let span = (r.max.y - r.min.y - TILE).max(0.0);
    let y = r.min.y + rng.unit() * span;
    let speed = 220.0 + rng.unit() * 120.0;
    let lift = rng.signed() * 120.0;
    for side in [first, -first] {
        let x = if side < 0.0 { r.min.x - TILE } else { r.max.x };
        let pos = Vec2::new(x, y);
        if fits(&game.level.grid, Pickup::rect_at(pos), &game.gate_solids) {
            let vel = Vec2::new(side * speed + body.vel.x * 0.3, lift);
            Pickup::spawn(commands, 1, pos, Some(vel));
            return;
        }
    }
    // Hemmed in on both sides: pop it out of the top instead.
    let pos = Vec2::new(r.center().x - TILE / 2.0, r.max.y);
    Pickup::spawn(commands, 1, pos, Some(Vec2::new(first * 80.0, 220.0)));
}

pub fn rocket_flags(time: Res<Time>, mut q: Query<(&mut Rocket, &Intent)>) {
    for (mut r, intent) in &mut q {
        r.flown += time.delta_secs();
        r.thrusting = intent.jump_held;
    }
}
