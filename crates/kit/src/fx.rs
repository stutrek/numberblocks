//! Little particle bursts: sparkles when collecting, puffs when hurt,
//! smoke at blast-off, confetti and fireworks when a level is done.

use bevy::prelude::*;

use crate::level::LevelEntity;
use crate::rng::XorShift;

/// Requests for bursts and floating sums, filled by game systems and
/// spawned each frame.
#[derive(Resource, Default)]
pub struct Fx {
    bursts: Vec<Burst>,
    says: Vec<(Vec2, String)>,
}

#[derive(Clone, Copy)]
pub struct Burst {
    pub pos: Vec2,
    pub color: Color,
    pub count: u32,
    pub speed: f32,
    /// Bias added to every particle's velocity (smoke goes down, etc.).
    pub drift: Vec2,
    pub life: f32,
    pub size: f32,
    /// Every particle at full speed, so the burst opens as a ring.
    pub ring: bool,
}

impl Burst {
    pub fn sparkle(pos: Vec2, color: Color) -> Self {
        Self {
            pos,
            color,
            count: 14,
            speed: 160.0,
            drift: Vec2::ZERO,
            life: 0.5,
            size: 7.0,
            ring: false,
        }
    }

    pub fn puff(pos: Vec2, color: Color) -> Self {
        Self {
            pos,
            color,
            count: 10,
            speed: 120.0,
            drift: Vec2::new(0.0, 60.0),
            life: 0.45,
            size: 9.0,
            ring: false,
        }
    }

    pub fn smoke(pos: Vec2) -> Self {
        Self {
            pos,
            color: Color::srgba(0.85, 0.85, 0.9, 0.8),
            count: 30,
            speed: 220.0,
            drift: Vec2::new(0.0, -120.0),
            life: 1.0,
            size: 14.0,
            ring: false,
        }
    }

    pub fn confetti(pos: Vec2) -> Self {
        Self {
            pos,
            color: Color::WHITE,
            count: 40,
            speed: 320.0,
            drift: Vec2::new(0.0, 100.0),
            life: 1.2,
            size: 8.0,
            ring: false,
        }
    }

    /// Confetti shot out of a cannon, towards `dir`.
    pub fn cannon(pos: Vec2, dir: Vec2) -> Self {
        Self {
            pos,
            color: Color::WHITE,
            count: 60,
            speed: 260.0,
            drift: dir * 560.0,
            life: 2.0,
            size: 10.0,
            ring: false,
        }
    }

    /// A firework bursting: a ring of sparks.
    pub fn firework(pos: Vec2, color: Color) -> Self {
        Self {
            pos,
            color,
            count: 36,
            speed: 420.0,
            drift: Vec2::ZERO,
            life: 1.1,
            size: 8.0,
            ring: true,
        }
    }
}

impl Fx {
    pub fn add(&mut self, b: Burst) {
        self.bursts.push(b);
    }

    /// Float a sum like "4 + 3 = 7" up from `pos` (usually a piece's top).
    pub fn say(&mut self, pos: Vec2, text: impl Into<String>) {
        self.says.push((pos, text.into()));
    }
}

/// The floating sum: one entity, reused for every sum and hidden between
/// them (spawning and despawning one per sum raced Bevy's own setup of the
/// sprite when sums came quickly).
#[derive(Component)]
pub struct Saying {
    life: f32,
}

#[derive(Component)]
pub struct SayingText;

const SAY_LIFE: f32 = 2.2;

/// A startup system that makes the floating sum, with text of this colour.
pub fn spawn_saying(ink: Color) -> impl Fn(Commands) {
    move |mut commands| {
        commands.spawn((
            Saying { life: 0.0 },
            Sprite::from_color(Color::srgba(1.0, 1.0, 1.0, 0.9), Vec2::new(10.0, 34.0)),
            Transform::from_xyz(0.0, 0.0, 30.0),
            Visibility::Hidden,
            children![(
                SayingText,
                Text2d::new(""),
                TextFont::from_font_size(24.0),
                TextColor(ink),
                Transform::from_xyz(0.0, 0.0, 0.1),
            )],
        ));
    }
}

/// Show the newest sum (replacing any still on screen), float it up, and
/// fade it out.
pub fn show_says(
    time: Res<Time>,
    mut fx: ResMut<Fx>,
    mut saying: Query<(&mut Saying, &mut Transform, &mut Sprite, &mut Visibility)>,
    mut text: Query<(&mut Text2d, &mut TextColor), With<SayingText>>,
) {
    let Ok((mut s, mut tf, mut sprite, mut vis)) = saying.single_mut() else {
        return;
    };
    let Ok((mut t, mut color)) = text.single_mut() else {
        return;
    };
    if let Some((pos, new)) = fx.says.pop() {
        fx.says.clear();
        s.life = SAY_LIFE;
        tf.translation = (pos + Vec2::new(0.0, 46.0)).extend(30.0);
        sprite.custom_size = Some(Vec2::new(new.len() as f32 * 13.0 + 24.0, 34.0));
        t.0 = new;
    }
    if s.life <= 0.0 {
        *vis = Visibility::Hidden;
        return;
    }
    let dt = time.delta_secs();
    s.life -= dt;
    *vis = Visibility::Visible;
    tf.translation.y += 22.0 * dt;
    // Hold, then fade over the last half second.
    let a = (s.life / 0.5).clamp(0.0, 1.0);
    sprite.color.set_alpha(0.9 * a);
    color.0.set_alpha(a);
}

#[derive(Component)]
pub struct Particle {
    vel: Vec2,
    life: f32,
    max: f32,
    size: f32,
}

const CONFETTI: [Color; 6] = [
    Color::srgb(0.91, 0.15, 0.17),
    Color::srgb(0.97, 0.58, 0.12),
    Color::srgb(1.0, 0.82, 0.12),
    Color::srgb(0.24, 0.71, 0.29),
    Color::srgb(0.18, 0.72, 0.91),
    Color::srgb(0.9, 0.0, 0.49),
];

pub fn spawn_bursts(mut commands: Commands, mut fx: ResMut<Fx>, mut rng: Local<XorShift>) {
    let mut rand = || rng.unit();
    for b in fx.bursts.drain(..) {
        let confetti = b.color == Color::WHITE && b.count >= 40;
        for i in 0..b.count {
            let angle = rand() * std::f32::consts::TAU;
            let speed = if b.ring {
                b.speed * (0.92 + 0.08 * rand())
            } else {
                b.speed * (0.4 + 0.6 * rand())
            };
            let vel = Vec2::from_angle(angle) * speed + b.drift;
            let color = if confetti {
                CONFETTI[(i as usize) % CONFETTI.len()]
            } else {
                b.color
            };
            let life = b.life * (0.7 + 0.3 * rand());
            commands.spawn((
                LevelEntity,
                Particle {
                    vel,
                    life,
                    max: life,
                    size: b.size,
                },
                Sprite::from_color(color, Vec2::splat(b.size)),
                Transform::from_translation(b.pos.extend(20.0)),
            ));
        }
    }
}

pub fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Particle, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut tf, mut sprite) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        p.vel *= 1.0 - (2.0 * dt).min(1.0);
        tf.translation += (p.vel * dt).extend(0.0);
        let k = p.life / p.max;
        sprite.custom_size = Some(Vec2::splat(p.size * (0.3 + 0.7 * k)));
        tf.rotate_z(dt * 4.0);
    }
}
