//! The sum that floats over a piece when its number changes, "2 + 1 = 3",
//! in a bubble with each number in its own colour. It stays above the piece
//! as it moves, so it never covers its face.

use bevy::prelude::*;
use bevy::text::TextLayoutInfo;
use kit::fx::{Fx, Particle};

use crate::physics::TILE;
use crate::piece::Piece;
use crate::race::Racer;
use crate::render::{INK, Paint, WHITE, darker, number_color, pic, rgb, rounded};
use crate::rocket::Rocket;

/// The bubble: one entity, reused for every sum and hidden between them
/// (spawning and despawning one per sum raced Bevy's own setup of the
/// sprite when sums came quickly).
#[derive(Component, Default)]
pub struct Sum {
    life: f32,
    /// The piece it belongs to, and where the bubble is from its corner.
    over: Option<Entity>,
    offset: Vec2,
}

/// The white of the bubble, inside its dark edge.
#[derive(Component)]
pub struct SumFace;
#[derive(Component)]
pub struct SumText;

const LIFE: f32 = 2.2;
/// The bubble's middle, over the top of the piece: clear of its badge.
const LIFT: f32 = 62.0;
const H: f32 = 36.0;

pub fn spawn_sum(mut commands: Commands) {
    commands.spawn((
        Sum::default(),
        rounded(INK, Vec2::new(60.0, H), H / 2.0),
        Transform::from_xyz(0.0, 0.0, 30.0),
        Visibility::Hidden,
        children![
            (
                SumFace,
                rounded(WHITE, Vec2::new(55.0, H - 5.0), H / 2.0 - 2.5),
                Transform::from_xyz(0.0, 0.0, 0.05),
            ),
            (
                SumText,
                Text2d::new(""),
                TextFont::from_font_size(25.0),
                TextColor(INK),
                Transform::from_xyz(0.0, 0.0, 0.1),
            ),
        ],
    ));
}

/// The colour a number is written in on white: its own, dark enough to read.
fn sum_ink(n: u32) -> Color {
    match n {
        3 => rgb(214, 160, 0),
        // Seven is a rainbow: violet, so it isn't mistaken for One.
        7 => rgb(142, 68, 173),
        9 => rgb(94, 96, 100),
        _ => darker(number_color(n), 0.9),
    }
}

/// Split a sum into numbers and what's between them, each with its colour.
fn coloured(text: &str) -> Vec<(String, Color)> {
    let mut parts: Vec<(String, bool)> = Vec::new();
    for ch in text.chars() {
        let digit = ch.is_ascii_digit();
        match parts.last_mut() {
            Some((s, d)) if *d == digit => s.push(ch),
            _ => parts.push((ch.to_string(), digit)),
        }
    }
    parts
        .into_iter()
        .map(|(s, _)| {
            let color = s.parse().map_or(INK, sum_ink);
            (s, color)
        })
        .collect()
}

/// Show the newest sum (replacing any still on screen), keep it over its
/// piece, and fade it out.
pub fn show_sums(
    mut commands: Commands,
    time: Res<Time>,
    mut fx: ResMut<Fx>,
    pieces: Query<(Entity, &Piece, &Transform, Has<Rocket>, Has<Racer>), Without<Sum>>,
    sum: Single<(&mut Sum, &mut Transform, &mut Sprite, &mut Visibility)>,
    face: Single<&mut Sprite, (With<SumFace>, Without<Sum>)>,
    text: Single<(Entity, &TextLayoutInfo), With<SumText>>,
    mut spans: Query<&mut TextColor, With<TextSpan>>,
    children: Query<&Children>,
) {
    let (mut s, mut tf, mut edge, mut vis) = sum.into_inner();
    let mut face = face.into_inner();
    let (words, layout) = text.into_inner();
    let mut fresh = false;
    if let Some((pos, new)) = fx.take_say() {
        fresh = true;
        s.life = LIFE;
        tf.translation = (pos + Vec2::new(0.0, LIFT)).extend(30.0);
        // Whoever's top it was said at, if they're still there.
        s.over = None;
        for (e, p, at, _, racer) in &pieces {
            let corner = at.translation.truncate();
            let top = corner + Vec2::new(p.shape.cols as f32 / 2.0, p.shape.rows as f32) * TILE;
            if top.distance(pos) < TILE * 1.5 {
                s.over = Some(e);
                // A racer's goal sign is ahead of it, so its sums keep back.
                let back = if racer { 62.0 } else { 0.0 };
                s.offset = top - corner + Vec2::new(-back, LIFT);
            }
        }
        commands.entity(words).despawn_children();
        commands.entity(words).with_children(|c| {
            for (part, color) in coloured(&new) {
                c.spawn((
                    TextSpan::new(part),
                    TextFont::from_font_size(25.0),
                    TextColor(color),
                ));
            }
        });
    }
    if s.life <= 0.0 {
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    s.life -= time.delta_secs();
    // The text is laid out after this, so a new bubble waits a frame to
    // learn how wide it is.
    vis.set_if_neq(if fresh {
        Visibility::Hidden
    } else {
        Visibility::Visible
    });
    match s.over.and_then(|e| pieces.get(e).ok()) {
        Some((_, p, at, rocket, _)) => {
            // It may have grown taller since; a rocket has a nose as well.
            let nose = if rocket { 16.0 } else { 0.0 };
            let tall = p.shape.rows as f32 * TILE + LIFT + nose;
            let to = at.translation.truncate() + Vec2::new(s.offset.x, s.offset.y.max(tall));
            tf.translation = to.extend(30.0);
        }
        None => tf.translation.y += 12.0 * time.delta_secs(),
    }
    let w = layout.size.x / layout.scale_factor.max(0.01) + 32.0;
    edge.custom_size = Some(Vec2::new(w, H));
    face.custom_size = Some(Vec2::new(w - 5.0, H - 5.0));
    // Pop in, hold, then fade over the last half second.
    let age = LIFE - s.life;
    let pop = (age / 0.18).min(1.0);
    tf.scale = Vec3::splat(0.5 + 0.5 * pop + 0.18 * (pop * std::f32::consts::PI).sin());
    let a = (s.life / 0.5).clamp(0.0, 1.0);
    edge.color.set_alpha(a);
    face.color.set_alpha(a);
    for e in children.iter_descendants(words) {
        if let Ok(mut c) = spans.get_mut(e) {
            c.0.set_alpha(a);
        }
    }
}

/// Sparks, smoke and confetti are dots here, not squares.
pub fn round_particles(mut new: Query<&mut Sprite, Added<Particle>>) {
    for mut s in &mut new {
        s.image = pic(Paint::Dot, Vec2::ONE).image;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_are_split_into_coloured_numbers() {
        let parts = coloured("10 + 4 = 14");
        let words: Vec<&str> = parts.iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(words, ["10", " + ", "4", " = ", "14"]);
        assert_eq!(parts[2].1, sum_ink(4));
        assert_eq!(parts[1].1, INK);
    }
}
