//! Octonaughty and the Terrible Twos: mischief-makers, not enemies.
//!
//! Octonaughty is a magenta 8 (2 columns of 4) in a green mask, standing in
//! the way. When the leader comes near he splits all at once into four
//! Terrible Twos, 8 = 2 + 2 + 2 + 2 (never into a magenta 6 or 4: colours
//! belong to the number). The Twos line up where he stood and run at you one
//! after another, front one first. Jump over them! A Two that bumps you grabs
//! 2 blocks, which pop out so you can collect them back, then runs on past
//! you giggling and soon goes home.

use bevy::prelude::*;

use crate::fx::{Burst, Fx};
use crate::game::Game;
use crate::level::spawn::LevelEntity;
use crate::physics::{Aabb, Solid, TILE, fits, move_and_collide};
use crate::piece::{Body, GRAVITY, JUMP_SPEED, Leader, MAX_FALL, Piece, top_center};
use crate::render::{INK, MAGENTA, WHITE, block_style, darker};
use crate::say::{Glyph, Pic};
use crate::sound::{Sfx, Sound};

const MASK_GREEN: Color = Color::srgb(0.49, 0.80, 0.56);
pub const MASK_PINK: Color = Color::srgb(0.91, 0.66, 0.88);
pub const TWO_PURPLE: Color = Color::srgb(0.42, 0.16, 0.31);
/// How fast the Twos run, in pixels per second (a piece runs at 7 tiles/s).
const TWO_SPEED: f32 = 4.5 * TILE;
/// Seconds before a Two gets bored and goes home.
const TWO_LIFE: f32 = 9.0;
const TWO_SIZE: Vec2 = Vec2::new(TILE, 2.0 * TILE);

#[derive(Component)]
pub struct Octonaughty {
    /// Bottom-left corner; he is 2 tiles wide and `twos` tiles tall.
    pub base: Vec2,
    /// The Terrible Twos he's made of (always 4: he's 8).
    pub twos: u32,
    pub awake: bool,
    /// Once awake: seconds until he splits.
    pub timer: f32,
    /// How near (in pixels) the leader comes before he splits.
    pub range: f32,
    /// Seconds between one Two setting off and the next.
    pub interval: f32,
    /// Which way he faces: the Twos run this way.
    pub facing: f32,
}

impl Octonaughty {
    pub fn rect(&self) -> Aabb {
        Aabb::new(self.base, Vec2::new(2.0, self.twos as f32) * TILE)
    }
}

#[derive(Component)]
pub struct TerribleTwo {
    pub rect: Aabb,
    pub vel: Vec2,
    pub dir: f32,
    pub life: f32,
    /// Seconds to stand in line, grinning, before running.
    pub wait: f32,
    /// Seconds left of being squashed after someone bounced on its head.
    pub squash: f32,
}

/// Drawing: how many Twos Octonaughty was drawn with.
#[derive(Component)]
pub struct OctoLook(u32);

/// A Two's body, mirrored to face where it runs (its number isn't).
#[derive(Component)]
pub struct TwoFigure;

/// Wiggles.
#[derive(Component)]
pub struct Tentacle {
    phase: f32,
    base: f32,
}

pub fn spawn_octonaughty(commands: &mut Commands, rect: Aabb, range_tiles: f32, interval: f32) {
    commands.spawn((
        LevelEntity,
        Octonaughty {
            base: rect.min,
            twos: 4,
            awake: false,
            timer: 0.0,
            range: range_tiles * TILE,
            interval: interval.max(0.5),
            facing: -1.0,
        },
        OctoLook(0),
        Transform::from_translation(rect.min.extend(9.0)),
        Visibility::default(),
    ));
}

fn spawn_two(commands: &mut Commands, pos: Vec2, dir: f32, wait: f32) {
    let rect = Aabb::new(pos, TWO_SIZE);
    commands
        .spawn((
            LevelEntity,
            TerribleTwo {
                rect,
                vel: Vec2::new(0.0, 260.0),
                dir,
                life: TWO_LIFE + wait,
                wait,
                squash: 0.0,
            },
            Transform::from_translation(rect.center().extend(9.5)),
            Visibility::default(),
        ))
        .with_children(|c| {
            c.spawn((TwoFigure, Transform::default(), Visibility::default()))
                .with_children(build_two);
            c.spawn((
                Text2d::new("2"),
                TextFont::from_font_size(20.0),
                TextColor(INK),
                Transform::from_xyz(0.0, TILE + 14.0, 0.2),
            ));
        });
}

/// Octonaughty stands in the way until the leader comes near, then splits
/// into four Terrible Twos all at once. Runs before pieces move, so he's
/// solid to them while he's there.
pub fn octonaughty(
    time: Res<Time>,
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    mut octos: Query<(Entity, &mut Octonaughty)>,
    leader: Query<&Body, With<Leader>>,
) {
    let dt = time.delta_secs();
    let lead = leader.single().ok().map(|b| b.rect.center());
    for (e, mut o) in &mut octos {
        let rect = o.rect();
        if let Some(p) = lead {
            o.facing = if p.x < rect.center().x { -1.0 } else { 1.0 };
        }
        if !o.awake {
            let near = lead.is_some_and(|p| {
                (p.x - rect.center().x).abs() < o.range
                    && (p.y - rect.center().y).abs() < 8.0 * TILE
            });
            if near {
                o.awake = true;
                o.timer = 1.0;
                sfx.play(Sound::Giggle);
            }
        } else {
            o.timer -= dt;
            if o.timer <= 0.0 {
                // Split! Four Twos in a row where he stood (shifted to fit
                // between walls); the one nearest you runs first.
                let row_x = |shift: f32| {
                    (0..4)
                        .map(|i| {
                            Vec2::new(rect.min.x + (i as f32 - 1.0 + shift) * TILE, rect.min.y)
                        })
                        .collect::<Vec<_>>()
                };
                let fits_row = |row: &Vec<Vec2>| {
                    row.iter()
                        .all(|p| fits(&game.level.grid, Aabb::new(*p, TWO_SIZE), &[]))
                };
                let row = [0.0, 1.0, -1.0, 0.5]
                    .into_iter()
                    .map(row_x)
                    .find(fits_row)
                    .unwrap_or_else(|| {
                        (0..4)
                            .map(|i| Vec2::new(rect.min.x + (i % 2) as f32 * TILE, rect.min.y))
                            .collect()
                    });
                for (i, pos) in row.into_iter().enumerate() {
                    let place = if o.facing < 0.0 { i } else { 3 - i };
                    spawn_two(
                        &mut commands,
                        pos,
                        o.facing,
                        0.6 + place as f32 * o.interval,
                    );
                }
                fx.say(top_center(&rect), crate::numbers::parts(2, o.twos));
                fx.add(Burst::sparkle(rect.center(), crate::render::ray_color(2)));
                sfx.play(Sound::Split);
                sfx.play(Sound::Giggle);
                commands.entity(e).despawn();
                continue;
            }
        }
        game.gate_solids.push(Solid {
            rect,
            one_way: false,
        });
    }
}

/// Twos run, turn at walls, bounce people off their heads and grab 2 blocks
/// from anyone they bump into (who is then briefly safe, so the Two runs
/// through and on).
pub fn run_twos(
    time: Res<Time>,
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    mut twos: Query<(Entity, &mut TerribleTwo)>,
    mut pieces: Query<
        (Entity, &mut Piece, &mut Body, Has<crate::rocket::Rocket>),
        Without<crate::race::Racer>,
    >,
    mut told: Local<bool>,
) {
    let dt = time.delta_secs();
    if game.pending_load.is_some() {
        *told = false;
    }
    for (e, mut two) in &mut twos {
        two.life -= dt;
        two.squash = (two.squash - dt).max(0.0);
        two.wait -= dt;
        two.vel.x = if two.wait > 0.0 {
            0.0
        } else {
            two.dir * TWO_SPEED
        };
        two.vel.y = (two.vel.y - GRAVITY * dt).max(-MAX_FALL);
        let mut rect = two.rect;
        let res = move_and_collide(&game.level.grid, &mut rect, two.vel * dt, &game.gate_solids);
        two.rect = rect;
        if res.hit_x {
            two.dir = -two.dir;
        }
        if res.hit_down || res.hit_up {
            two.vel.y = 0.0;
        }
        let in_hazard = game.level.grid.any_hazard(rect.shrunk(4.0));
        if two.life <= 0.0 || in_hazard || rect.max.y < -TILE * 2.0 {
            fx.add(Burst::puff(rect.center(), crate::render::ray_color(2)));
            commands.entity(e).despawn();
            continue;
        }

        for (pe, mut piece, mut body, rocket) in &mut pieces {
            if rocket || !body.rect.shrunk(3.0).overlaps(&rect.shrunk(3.0)) {
                continue;
            }
            // Landing on its head: boing!
            if body.vel.y < 0.0 && body.rect.min.y > rect.center().y {
                body.vel.y = JUMP_SPEED * 0.8;
                two.squash = 0.25;
                sfx.play(Sound::Jump);
                continue;
            }
            if piece.invulnerable > 0.0 {
                continue;
            }
            let away = (body.rect.center().x - rect.center().x).signum();
            let away = if away == 0.0 { -two.dir } else { away };
            crate::hazards::knock_off(
                &mut commands,
                &game,
                &mut fx,
                pe,
                &mut piece,
                &mut body,
                2,
                away,
            );
            // It runs on past you, giggling, and soon goes home.
            two.life = two.life.min(3.0);
            sfx.play(Sound::Hurt);
            sfx.play(Sound::Giggle);
            if !*told {
                *told = true;
                game.toast(crate::say::Say::new(
                    vec![
                        Glyph::icon(Pic::Two),
                        Glyph::Op('-'),
                        Glyph::Num(2),
                        Glyph::Then,
                        Glyph::icon(Pic::Collect),
                    ],
                    "A Terrible Two took 2 blocks! Grab them back!",
                ));
            }
            break;
        }
    }
}

// ------------------------------------------------------------------ drawing

pub fn draw_naughty(
    time: Res<Time>,
    mut commands: Commands,
    mut octos: Query<(Entity, &Octonaughty, &mut OctoLook, &mut Transform), Without<TerribleTwo>>,
    mut twos: Query<(&TerribleTwo, &mut Transform, &Children), Without<Octonaughty>>,
    mut figures: Query<
        &mut Transform,
        (
            With<TwoFigure>,
            Without<TerribleTwo>,
            Without<Octonaughty>,
            Without<Tentacle>,
        ),
    >,
    mut tentacles: Query<
        (&Tentacle, &mut Transform),
        (
            Without<TwoFigure>,
            Without<TerribleTwo>,
            Without<Octonaughty>,
        ),
    >,
) {
    let t = time.elapsed_secs();
    for (e, o, mut look, mut tf) in &mut octos {
        tf.translation = o.base.extend(9.0);
        if look.0 != o.twos {
            look.0 = o.twos;
            commands.entity(e).despawn_children();
            let twos = o.twos;
            commands
                .entity(e)
                .with_children(|c| build_octonaughty(c, twos));
        }
    }
    for (two, mut tf, children) in &mut twos {
        let running = two.vel.y == 0.0 && two.vel.x != 0.0;
        let bob = if running {
            (t * 18.0).sin().abs() * 3.0
        } else {
            0.0
        };
        tf.translation = (two.rect.center() + Vec2::new(0.0, bob)).extend(9.5);
        for c in children.iter() {
            if let Ok(mut f) = figures.get_mut(c) {
                let squash = if two.squash > 0.0 { 0.6 } else { 1.0 };
                f.scale = Vec3::new(two.dir, squash, 1.0);
                f.translation.y = -TILE * (1.0 - squash);
            }
        }
    }
    for (tc, mut tf) in &mut tentacles {
        tf.rotation = Quat::from_rotation_z(tc.base + (t * 4.0 + tc.phase).sin() * 0.25);
    }
}

/// A Terrible Two, centred, facing right: two orange blocks, a pink mask,
/// purple arms and legs, and pink shoes.
fn build_two(c: &mut ChildSpawnerCommands) {
    for (i, y) in [-TILE / 2.0, TILE / 2.0].into_iter().enumerate() {
        let (fill, border) = block_style(2, i as u32);
        c.spawn((
            Sprite::from_color(border, Vec2::splat(TILE)),
            Transform::from_xyz(0.0, y, 0.0),
        ));
        c.spawn((
            Sprite::from_color(fill, Vec2::splat(TILE - 6.0)),
            Transform::from_xyz(0.0, y, 0.01),
        ));
    }
    // Mask with eyes looking ahead, and a cheeky grin.
    c.spawn((
        Sprite::from_color(MASK_PINK, Vec2::new(TILE + 4.0, 15.0)),
        Transform::from_xyz(0.0, TILE * 0.62, 0.05),
    ));
    for side in [-1.0, 1.0] {
        c.spawn((
            Sprite::from_color(WHITE, Vec2::new(9.0, 10.0)),
            Transform::from_xyz(side * 7.0, TILE * 0.62, 0.06),
        ));
        c.spawn((
            Sprite::from_color(INK, Vec2::new(4.0, 6.0)),
            Transform::from_xyz(side * 7.0 + 2.5, TILE * 0.6, 0.07),
        ));
    }
    c.spawn((
        Sprite::from_color(Color::srgb(0.9, 0.45, 0.45), Vec2::new(11.0, 4.0)),
        Transform::from_xyz(2.0, TILE * 0.22, 0.05),
    ));
    // Arms, legs and shoes.
    for side in [-1.0, 1.0] {
        c.spawn((
            Sprite::from_color(TWO_PURPLE, Vec2::new(5.0, 20.0)),
            Transform::from_xyz(side * (TILE / 2.0 + 2.0), -6.0, -0.01)
                .with_rotation(Quat::from_rotation_z(side * 0.35)),
        ));
        c.spawn((
            Sprite::from_color(TWO_PURPLE, Vec2::new(5.0, 8.0)),
            Transform::from_xyz(side * 7.0, -TILE - 3.0, -0.01),
        ));
        c.spawn((
            Sprite::from_color(MASK_PINK, Vec2::new(11.0, 6.0)),
            Transform::from_xyz(side * 7.0 + 2.0, -TILE - 7.0, 0.0),
        ));
    }
}

/// Octonaughty with `twos` rows of 2 magenta blocks, drawn from his
/// bottom-left corner: a green mask with sleepy eyes, a sly smile, and two
/// wiggly green tentacles per row.
fn build_octonaughty(c: &mut ChildSpawnerCommands, twos: u32) {
    if twos == 0 {
        return;
    }
    let size = Vec2::new(2.0, twos as f32) * TILE;
    for r in 0..twos {
        for col in 0..2 {
            let i = r * 2 + col;
            let (fill, border) = block_style(8, i);
            let center = Vec2::new(col as f32 + 0.5, r as f32 + 0.5) * TILE;
            c.spawn((
                Sprite::from_color(border, Vec2::splat(TILE)),
                Transform::from_translation(center.extend(0.0)),
            ));
            c.spawn((
                Sprite::from_color(fill, Vec2::splat(TILE - 6.0)),
                Transform::from_translation(center.extend(0.01)),
            ));
        }
        // Tentacles out of each side of every row.
        for side in [-1.0f32, 1.0] {
            let x = if side < 0.0 { -6.0 } else { size.x + 6.0 };
            c.spawn((
                Tentacle {
                    phase: r as f32 * 1.3 + side,
                    base: -side * 0.5,
                },
                Sprite::from_color(MASK_GREEN, Vec2::new(22.0, 8.0)),
                Transform::from_xyz(x, (r as f32 + 0.4) * TILE, -0.02),
            ));
        }
    }
    // Stubby tentacle legs.
    for side in [-1.0, 1.0] {
        c.spawn((
            Sprite::from_color(MASK_GREEN, Vec2::new(9.0, 10.0)),
            Transform::from_xyz(size.x / 2.0 + side * 16.0, -4.0, -0.02),
        ));
    }
    // The mask, across the top row.
    let eye_y = size.y - TILE * 0.42;
    c.spawn((
        Sprite::from_color(MASK_GREEN, Vec2::new(size.x + 6.0, 16.0)),
        Transform::from_xyz(size.x / 2.0, eye_y, 0.05),
    ));
    for side in [-1.0, 1.0] {
        let x = size.x / 2.0 + side * 12.0;
        c.spawn((
            Sprite::from_color(WHITE, Vec2::new(12.0, 10.0)),
            Transform::from_xyz(x, eye_y, 0.06),
        ));
        c.spawn((
            Sprite::from_color(INK, Vec2::new(5.0, 4.0)),
            Transform::from_xyz(x - 3.0, eye_y - 2.0, 0.07),
        ));
        // Heavy lids: a sly, sleepy look.
        let lid = 5.0;
        c.spawn((
            Sprite::from_color(darker(MAGENTA, 0.75), Vec2::new(13.0, lid)),
            Transform::from_xyz(x, eye_y + 5.0 - lid / 2.0, 0.08),
        ));
    }
    if twos >= 2 {
        c.spawn((
            Sprite::from_color(darker(MAGENTA, 0.5), Vec2::new(16.0, 4.0)),
            Transform::from_xyz(size.x / 2.0 + 3.0, size.y - TILE * 1.05, 0.05),
        ));
    }
    c.spawn((
        Text2d::new((twos * 2).to_string()),
        TextFont::from_font_size(20.0),
        TextColor(INK),
        Transform::from_xyz(size.x / 2.0, size.y + 14.0, 0.2),
    ));
}
