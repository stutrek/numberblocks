//! What's above the ground, just to look at: the sky, hills, a puffing
//! volcano, a dinosaur out for a walk, and plants that go when the sand under
//! them does.

use bevy::prelude::*;
use kit::paint::{Canvas, arc, circle, segment, v};
use kit::rng::XorShift;
use kit::theme::INK;

use crate::game::{Game, Phase};
use crate::level;
use crate::pictures::SKY;
use crate::sand::{Grid, WORLD};
use crate::session::Session;

const HORIZON: Color = Color::srgb(1.0, 0.94, 0.8);
const FAR: Color = Color::srgb(0.72, 0.83, 0.9);
const VOLCANO: Color = Color::srgb(0.73, 0.66, 0.82);
const LAVA: Color = Color::srgb(1.0, 0.66, 0.5);
const NEAR: Color = Color::srgb(0.68, 0.87, 0.66);
const WALKER: Color = Color::srgb(0.42, 0.75, 0.68);
const WALKER_DARK: Color = Color::srgb(0.33, 0.64, 0.6);
const SUN: Color = Color::srgb(1.0, 0.85, 0.3);
const LEAF: Color = Color::srgb(0.3, 0.72, 0.36);
const LEAF_DARK: Color = Color::srgb(0.17, 0.54, 0.3);
const TRUNK: Color = Color::srgb(0.68, 0.45, 0.27);

/// The volcano's mouth.
const CRATER: Vec2 = Vec2::new(300.0, 680.0);
/// The part of the world the sky's picture covers, upwards.
const BOTTOM: f32 = 580.0;
const TOP: f32 = 740.0;
/// Pixels to a world unit.
const FINE: f32 = 2.0;

#[derive(Component)]
pub struct Rays;
#[derive(Component)]
pub struct Cloud {
    speed: f32,
    start: f32,
}
#[derive(Component)]
pub struct Smoke(f32);
#[derive(Component)]
pub struct Walker;
/// A plant, and where it's rooted.
#[derive(Component)]
pub struct Plant {
    root: Vec2,
    size: f32,
}
#[derive(Resource)]
pub struct PlantArt([(Handle<Image>, Vec2); 3]);

/// Fill everything in a strip of the sky's picture below a line.
fn hills(c: &mut Canvas, color: Color, top: impl Fn(f32) -> f32) {
    c.fill(color, |p| (TOP - p.y / FINE - top(p.x / FINE)) * FINE * 0.8);
}

fn strip() -> Canvas {
    Canvas::new((WORLD.x * FINE) as usize, ((TOP - BOTTOM) * FINE) as usize)
}

fn far_picture() -> Image {
    let mut c = strip();
    c.fill(SKY, |_| -1.0);
    // Blends down to the horizon: part way in is part way see-through.
    c.fill(HORIZON, |p| 0.5 - p.y / (130.0 * FINE));
    let mesa = |x: f32, at: f32, half: f32, high: f32| {
        606.0 + ((half - (x - at).abs()) * 2.2).clamp(-20.0, high)
    };
    hills(&mut c, FAR, |x| {
        mesa(x, 560.0, 62.0, 44.0)
            .max(mesa(x, 800.0, 84.0, 34.0))
            .max(mesa(x, 90.0, 70.0, 30.0))
            .max(618.0 + 6.0 * (x / 60.0).sin())
    });
    let slope = |x: f32| {
        let d = (x - CRATER.x).abs();
        if d > 200.0 {
            0.0
        } else {
            CRATER.y + 14.0 - d * 0.62 + d * d * 0.0011
        }
    };
    hills(&mut c, VOLCANO, |x| slope(x).min(CRATER.y));
    // Lava over the lip, in drips.
    c.fill(LAVA, |p| {
        let (x, y) = (p.x / FINE, TOP - p.y / FINE);
        let drip = CRATER.y - 11.0 - 7.0 * ((x - CRATER.x) * 0.28).cos();
        (y - slope(x).min(CRATER.y)).max(drip - y) * FINE
    });
    c.into_image()
}

fn near_picture() -> Image {
    let mut c = strip();
    hills(&mut c, NEAR, |x| {
        622.0 + 9.0 * (x / 70.0 + 1.0).sin() + 4.0 * (x / 31.0).sin()
    });
    c.into_image()
}

fn rays_picture() -> Image {
    let mut c = Canvas::new(256, 256);
    let o = v(128.0, 128.0);
    for i in 0..10 {
        let dir = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 10.0);
        c.fill(SUN.with_alpha(0.75), |p| {
            segment(p, o + dir * 92.0, o + dir * 112.0, 7.0)
        });
    }
    c.into_image()
}

fn sun_picture() -> Image {
    let mut c = Canvas::new(256, 256);
    let o = v(128.0, 128.0);
    c.fill(SUN, |p| circle(p, o, 78.0));
    c.fill(Color::srgb(1.0, 0.92, 0.5), |p| {
        circle(p, o - v(6.0, 8.0), 62.0)
    });
    for x in [-1.0, 1.0] {
        c.fill(INK, |p| circle(p, o + v(x * 26.0, -6.0), 8.0));
        c.fill(Color::WHITE, |p| {
            circle(p, o + v(x * 26.0 + 3.0, -9.0), 2.8)
        });
        c.fill(Color::srgb(1.0, 0.68, 0.42), |p| {
            circle(p, o + v(x * 44.0, 14.0), 10.0)
        });
    }
    c.fill(INK, |p| arc(p, o + v(0.0, 8.0), 20.0, 0.4, 2.74, 4.0));
    c.into_image()
}

fn cloud_picture() -> Image {
    let mut c = Canvas::new(240, 110);
    for (x, y, r) in [
        (60.0, 74.0, 30.0),
        (104.0, 52.0, 42.0),
        (152.0, 62.0, 36.0),
        (186.0, 80.0, 24.0),
    ] {
        c.fill(Color::WHITE, |p| circle(p, v(x, y), r).max(p.y - 98.0));
    }
    c.fill(Color::WHITE, |p| {
        segment(p, v(44.0, 88.0), v(194.0, 88.0), 10.0)
    });
    c.into_image()
}

fn puff_picture() -> Image {
    let mut c = Canvas::new(64, 64);
    c.fill(Color::WHITE, |p| circle(p, v(32.0, 32.0), 30.0));
    c.into_image()
}

/// A living long-neck, walking to the right.
fn walker_picture() -> Image {
    let mut c = Canvas::new(320, 230);
    // The legs on its far side.
    for x in [126.0, 190.0] {
        c.fill(WALKER_DARK, |p| {
            segment(p, v(x, 150.0), v(x + 3.0, 212.0), 11.0)
        });
    }
    let body = |p: Vec2| {
        let tail = (0..16)
            .map(|i| {
                let t = i as f32 / 16.0;
                let at = |t: f32| v(108.0 - 98.0 * t, 138.0 + 44.0 * t * t);
                segment(p, at(t), at(t + 0.0625), 22.0 * (1.0 - t) + 2.5)
            })
            .fold(f32::MAX, f32::min);
        segment(p, v(122.0, 138.0), v(190.0, 136.0), 34.0)
            .min(tail)
            .min(segment(p, v(200.0, 124.0), v(238.0, 78.0), 17.0))
            .min(segment(p, v(238.0, 78.0), v(254.0, 42.0), 13.0))
            .min(segment(p, v(256.0, 36.0), v(282.0, 42.0), 15.0))
            .min(segment(p, v(108.0, 150.0), v(106.0, 214.0), 12.0))
            .min(segment(p, v(208.0, 150.0), v(208.0, 214.0), 12.0))
    };
    c.fill(WALKER, body);
    for (x, y, r) in [
        (128.0, 122.0, 8.0),
        (156.0, 114.0, 10.0),
        (184.0, 122.0, 7.0),
        (214.0, 104.0, 6.0),
    ] {
        c.fill(WALKER_DARK, |p| circle(p, v(x, y), r));
    }
    c.fill(INK, |p| circle(p, v(266.0, 32.0), 4.5));
    c.fill(WALKER_DARK, |p| arc(p, v(276.0, 40.0), 10.0, 0.4, 2.0, 2.0));
    c.into_image()
}

/// A palm, its root at the bottom middle.
fn palm_picture() -> Image {
    let mut c = Canvas::new(200, 220);
    let trunk = |t: f32| v(100.0 - 14.0 * (t * 2.6).sin(), 220.0 - 140.0 * t);
    for i in 0..7 {
        let t = i as f32 / 7.0;
        let color = if i % 2 == 0 {
            TRUNK
        } else {
            TRUNK.darker(0.05)
        };
        c.fill(color, |p| {
            segment(p, trunk(t), trunk(t + 0.143), 10.0 - 4.0 * t)
        });
    }
    let top = trunk(1.0);
    for (color, high, reach) in [(LEAF_DARK, 8.0, 74.0), (LEAF, 0.0, 66.0)] {
        for (dx, dy) in [
            (-1.0, 0.45),
            (1.0, 0.45),
            (-0.8, -0.35),
            (0.8, -0.35),
            (-0.15, -0.8),
        ] {
            // A leaf that bends down, thinner to its tip.
            let at = |t: f32| {
                top + v(
                    dx * reach * t,
                    dy * reach * t - 34.0 * t * (1.0 - t) * 2.0 + 24.0 * t * t + high,
                )
            };
            for i in 0..14 {
                let t = i as f32 / 14.0;
                c.fill(color, |p| {
                    segment(p, at(t), at(t + 0.0715), 11.0 * (1.0 - t) + 2.0)
                });
            }
        }
    }
    for (x, y) in [(-7.0, 9.0), (8.0, 11.0)] {
        c.fill(TRUNK.darker(0.12), |p| circle(p, top + v(x, y), 7.0));
    }
    c.into_image()
}

/// A tuft of fronds, its root at the bottom middle.
fn fern_picture() -> Image {
    let mut c = Canvas::new(160, 100);
    let root = v(80.0, 104.0);
    for (i, lean) in [-1.0, 1.0, -0.6, 0.6, 0.0_f32].into_iter().enumerate() {
        let high = 90.0 - 32.0 * lean.abs();
        let at = |t: f32| root + v(lean * 64.0 * t, -high * (1.9 * t - 0.95 * t * t));
        let color = if i < 2 { LEAF_DARK } else { LEAF };
        for k in 0..14 {
            let t = k as f32 / 14.0;
            c.fill(color, |p| {
                segment(p, at(t), at(t + 0.0715), 9.0 * (1.0 - t) + 2.0)
            });
        }
    }
    c.into_image()
}

/// A round cactus with a flower.
fn cactus_picture() -> Image {
    let mut c = Canvas::new(120, 130);
    let body = |p: Vec2| {
        segment(p, v(60.0, 42.0), v(60.0, 140.0), 19.0)
            .min(segment(p, v(60.0, 96.0), v(26.0, 90.0), 9.0))
            .min(segment(p, v(26.0, 90.0), v(26.0, 66.0), 9.0))
            .min(segment(p, v(60.0, 82.0), v(94.0, 76.0), 9.0))
            .min(segment(p, v(94.0, 76.0), v(94.0, 52.0), 9.0))
    };
    c.fill(LEAF_DARK, body);
    c.fill(LEAF, |p| body(p) + 3.5);
    for x in [-7.0, 7.0] {
        c.fill(LEAF_DARK, |p| {
            segment(p, v(60.0 + x, 40.0), v(60.0 + x, 130.0), 1.2)
        });
    }
    for i in 0..5 {
        let at = v(60.0, 20.0) + Vec2::from_angle(i as f32 * 1.2566 - 1.57) * 9.0;
        c.fill(Color::srgb(1.0, 0.5, 0.65), |p| circle(p, at, 7.0));
    }
    c.fill(SUN, |p| circle(p, v(60.0, 20.0), 5.5));
    c.into_image()
}

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut picture = |image: Image, size: Vec2| Sprite {
        image: images.add(image),
        custom_size: Some(size),
        ..default()
    };
    let wide = Vec2::new(WORLD.x, TOP - BOTTOM);
    let middle = Vec2::new(WORLD.x / 2.0, (TOP + BOTTOM) / 2.0);
    commands.spawn((
        picture(far_picture(), wide),
        Transform::from_translation(middle.extend(-5.0)),
    ));
    commands.spawn((
        picture(near_picture(), wide),
        Transform::from_translation(middle.extend(-2.0)),
    ));
    let sun = Vec2::new(690.0, 680.0);
    commands.spawn((
        Rays,
        picture(rays_picture(), Vec2::splat(84.0)),
        Transform::from_translation(sun.extend(-4.6)),
    ));
    commands.spawn((
        picture(sun_picture(), Vec2::splat(84.0)),
        Transform::from_translation(sun.extend(-4.5)),
    ));
    let cloud = picture(cloud_picture(), Vec2::new(96.0, 44.0));
    for (y, size, speed, start) in [
        (694.0, 1.0, 5.0, 420.0),
        (668.0, 0.7, 3.2, 850.0),
        (700.0, 0.8, 4.0, 130.0),
    ] {
        commands.spawn((
            Cloud { speed, start },
            cloud.clone(),
            Transform::from_xyz(start, y, -4.0).with_scale(Vec3::splat(size)),
        ));
    }
    let puff = picture(puff_picture(), Vec2::splat(20.0));
    for i in 0..4 {
        commands.spawn((
            Smoke(i as f32 / 4.0),
            puff.clone(),
            Transform::from_translation(CRATER.extend(-4.8)),
        ));
    }
    commands.spawn((
        Walker,
        picture(walker_picture(), Vec2::new(96.0, 69.0)),
        Transform::from_xyz(480.0, 644.0, -3.0),
    ));
    let plants = [
        (palm_picture(), Vec2::new(80.0, 88.0)),
        (fern_picture(), Vec2::new(54.0, 34.0)),
        (cactus_picture(), Vec2::new(42.0, 45.0)),
    ]
    .map(|(image, size)| (images.add(image), size));
    commands.insert_resource(PlantArt(plants));
}

pub fn animate(
    time: Res<Time>,
    game: Res<Game>,
    mut rays: Single<&mut Transform, With<Rays>>,
    mut clouds: Query<(&Cloud, &mut Transform), (Without<Rays>, Without<Smoke>)>,
    mut smoke: Query<(&Smoke, &mut Transform, &mut Sprite), (Without<Rays>, Without<Walker>)>,
    mut walker: Single<
        (&mut Transform, &mut Sprite),
        (With<Walker>, Without<Rays>, Without<Cloud>),
    >,
) {
    let t = time.elapsed_secs();
    rays.rotation = Quat::from_rotation_z(t * 0.12);
    for (c, mut at) in &mut clouds {
        at.translation.x = (c.start + t * c.speed).rem_euclid(WORLD.x + 120.0) - 60.0;
    }
    for (s, mut at, mut sprite) in &mut smoke {
        // Each puff grows, drifts off and fades.
        let age = (t * 0.11 + s.0).fract();
        at.translation.x = CRATER.x + 16.0 * age + 5.0 * (age * 7.0 + s.0 * 9.0).sin();
        at.translation.y = CRATER.y + 52.0 * age;
        at.scale = Vec3::splat(0.5 + 1.1 * age);
        sprite.color = Color::WHITE.with_alpha(0.85 * (age * 8.0).min(1.0) * (1.0 - age));
    }
    // To and fro behind the near hills, a turn every minute or so.
    let (at, sprite) = &mut *walker;
    let lap = (t / 90.0 + 0.3).fract() * 2.0;
    let back = lap > 1.0;
    let x = if back { 2.0 - lap } else { lap };
    at.translation.x = 120.0 + 720.0 * x;
    // It jumps for joy when the level is won.
    let hop = if game.phase == Phase::Complete {
        11.0 * (t * 6.0).sin().abs()
    } else {
        1.5 * (t * 3.0).sin().abs()
    };
    at.translation.y = 642.0 + hop;
    at.rotation = Quat::from_rotation_z(0.025 * (t * 3.0).sin());
    sprite.flip_x = back;
}

/// How high the sand's top is at `x`.
fn surface(top: &Grid, x: f32) -> f32 {
    (580..660)
        .rev()
        .map(|y| y as f32)
        .find(|&y| top.sample(Vec2::new(x, y)) > 0.5)
        .unwrap_or(600.0)
}

/// Plants for the level, the same every time.
pub fn plant(
    mut commands: Commands,
    session: Res<Session>,
    art: Res<PlantArt>,
    old: Query<Entity, With<Plant>>,
    mut shown: Local<Option<usize>>,
) {
    if *shown == Some(session.index) {
        return;
    }
    *shown = Some(session.index);
    for e in &old {
        commands.entity(e).despawn();
    }
    let mut rng = XorShift::new(0x9A17 + session.index as u32 * 7919);
    let top = level::backdrop();
    const COUNT: usize = 6;
    for i in 0..COUNT {
        // Spread out, each somewhere in its own part, clear of the buttons.
        let x = 130.0 + 700.0 * (i as f32 + 0.15 + 0.7 * rng.unit()) / COUNT as f32;
        let kind = [0, 1, 2, 1][(rng.next_u32() >> 8) as usize % 4];
        let (image, size) = &art.0[kind];
        let root = Vec2::new(x, surface(&top, x));
        commands.spawn((
            Plant {
                root,
                size: 0.8 + 0.35 * rng.unit(),
            },
            Sprite {
                image: image.clone(),
                custom_size: Some(*size),
                flip_x: rng.unit() < 0.5,
                ..default()
            },
            bevy::sprite::Anchor::BOTTOM_CENTER,
            // Behind the sand, which covers its foot.
            Transform::from_translation((root - Vec2::Y * 5.0).extend(-1.0)),
        ));
    }
}

/// Plants sway, and shrink away when the sand they're rooted in goes.
pub fn sway(time: Res<Time>, game: Res<Game>, mut plants: Query<(&Plant, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (plant, mut at) in &mut plants {
        let rooted = game.ground.sand.sample(plant.root - Vec2::Y * 9.0) > 0.5;
        let to = if rooted { plant.size } else { 0.0 };
        let size = at.scale.x + (to - at.scale.x) * (time.delta_secs() * 9.0).min(1.0);
        at.scale = Vec3::new(size, size, 1.0);
        at.rotation = Quat::from_rotation_z(0.05 * (t * 1.3 + plant.root.x).sin());
    }
}
