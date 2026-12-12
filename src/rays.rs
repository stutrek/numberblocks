//! Ray tracks: glowing numbered rays that carry number blocks. A k-ray is k
//! strands side by side, one block apart, and a rider needs one block on each:
//! a vertical k-ray carries pieces with k columns, a horizontal one k rows, so only multiples of k can ride. Jumping onto a ray reshapes
//! you to fit automatically, if your number divides evenly.

use bevy::prelude::*;

use crate::game::Game;
use crate::level::spawn::LevelEntity;
use crate::physics::{Aabb, TILE};
use crate::piece::shape::{Shape, ray_shape};
use crate::piece::{Body, Leader, Piece, Riding, bottom_center, place_near};
use crate::render::{INK, ray_color};
use crate::rocket::Rocket;
use crate::say::{Glyph, Pic, Say};

#[derive(Component)]
pub struct Ray {
    pub rect: Aabb,
    pub k: u32,
    /// Unit direction of travel along one axis.
    pub dir: Vec2,
}

impl Ray {
    pub fn vertical(&self) -> bool {
        self.dir.y != 0.0
    }

    /// More rays, faster ride.
    pub fn speed(&self) -> f32 {
        (2.5 + 0.75 * self.k as f32).min(9.0) * TILE
    }

    /// The shape a piece worth `value` takes to ride this ray, if it can.
    pub fn shape_for(&self, value: u32) -> Option<Shape> {
        ray_shape(self.k, self.vertical(), value)
    }

    /// The point of a piece that has to be inside the ray to keep riding.
    fn holds(&self, r: &Aabb) -> bool {
        let p = bottom_center(r) + Vec2::new(0.0, 2.0);
        if self.vertical() {
            p.x >= self.rect.min.x
                && p.x <= self.rect.max.x
                && p.y >= self.rect.min.y - 4.0
                && p.y <= self.rect.max.y
        } else {
            p.x >= self.rect.min.x
                && p.x <= self.rect.max.x
                && (p.y - self.rect.min.y).abs() < TILE * 0.75
        }
    }
}

#[derive(Component)]
pub struct RayDash {
    ray: Entity,
    phase: f32,
}

pub fn parse_dir(s: &str) -> Vec2 {
    match s.to_ascii_lowercase().as_str() {
        "down" => Vec2::NEG_Y,
        "left" => Vec2::NEG_X,
        "right" => Vec2::X,
        _ => Vec2::Y,
    }
}

pub fn spawn_ray(commands: &mut Commands, rect: Aabb, k: u32, dir: Vec2) {
    let color = ray_color(k);
    let size = rect.size();
    let ray = commands
        .spawn((
            LevelEntity,
            Ray { rect, k, dir },
            Transform::from_translation(rect.center().extend(0.5)),
            Visibility::default(),
        ))
        .id();
    // k glowing strands side by side, one block apart, where a rider's k
    // columns (vertical ray) or rows (horizontal ray) go, and dashes running
    // along them. Riders are centred across a vertical ray and stand on the
    // bottom of a horizontal one.
    let vertical = dir.y != 0.0;
    let strand_w = TILE * 0.45;
    let mut children = Vec::new();
    for i in 0..k {
        let (pos, sz) = if vertical {
            let x = (i as f32 + 0.5 - k as f32 / 2.0) * TILE;
            (Vec2::new(x, 0.0), Vec2::new(strand_w, size.y))
        } else {
            let y = -size.y / 2.0 + (i as f32 + 0.5) * TILE;
            (Vec2::new(0.0, y), Vec2::new(size.x, strand_w))
        };
        children.push(
            commands
                .spawn((
                    Sprite::from_color(color.with_alpha(0.35), sz),
                    Transform::from_translation(pos.extend(0.0)),
                ))
                .id(),
        );
        let length = if vertical { size.y } else { size.x };
        let dashes = (length / (TILE * 1.5)).ceil() as i32;
        for d in 0..dashes {
            let dash_size = if vertical {
                Vec2::new(strand_w, TILE * 0.5)
            } else {
                Vec2::new(TILE * 0.5, strand_w)
            };
            children.push(
                commands
                    .spawn((
                        RayDash {
                            ray,
                            phase: d as f32 * TILE * 1.5,
                        },
                        Sprite::from_color(color.with_alpha(0.9), dash_size),
                        Transform::from_translation(pos.extend(0.1)),
                    ))
                    .id(),
            );
        }
    }
    // The number of rays, at the start of the track, clear of the strands.
    let start = rect.center() - dir * (if vertical { size.y } else { size.x }) / 2.0;
    let strands = k as f32 * TILE;
    let label_pos = start - rect.center()
        + if vertical {
            Vec2::new(size.x.max(strands) / 2.0 + 14.0, 16.0 * dir.y)
        } else {
            Vec2::new(16.0 * dir.x, size.y.max(strands) - size.y / 2.0 + 14.0)
        };
    children.push(
        commands
            .spawn((
                Text2d::new(format!("{k}")),
                TextFont::from_font_size(22.0),
                TextColor(INK),
                Transform::from_translation(label_pos.extend(0.3)),
            ))
            .id(),
    );
    commands.entity(ray).add_children(&children);
}

pub fn animate_rays(
    time: Res<Time>,
    rays: Query<&Ray>,
    mut dashes: Query<(&RayDash, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (dash, mut tf) in &mut dashes {
        let Ok(ray) = rays.get(dash.ray) else {
            continue;
        };
        let length = if ray.vertical() {
            ray.rect.size().y
        } else {
            ray.rect.size().x
        };
        let along = (dash.phase + t * ray.speed()).rem_euclid(length) - length / 2.0;
        if ray.vertical() {
            tf.translation.y = along * ray.dir.y;
        } else {
            tf.translation.x = along * ray.dir.x;
        }
    }
}

/// Get on and off ray tracks. Only the leader gets on rays by itself. When
/// it does, followers that fit that ray may follow it on, and the rest wait
/// where they are.
pub fn ride_rays(
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<crate::fx::Fx>,
    rays: Query<(Entity, &Ray)>,
    mut pieces: Query<(Entity, &mut Piece, &mut Body, Has<Leader>), Without<Rocket>>,
) {
    // The leader first, so followers learn this tick which ray it took.
    let mut order: Vec<(Entity, bool)> = pieces.iter().map(|(e, .., l)| (e, l)).collect();
    order.sort_by_key(|o| !o.1);
    let mut leader_took: Option<Entity> = None;
    for (e, leader) in order {
        let Ok((_, mut piece, mut body, _)) = pieces.get_mut(e) else {
            continue;
        };
        if let Some(Riding { ray: re, .. }) = piece.riding {
            let still_on = rays
                .get(re)
                .map(|(_, r)| r.holds(&body.rect))
                .unwrap_or(false);
            if !still_on {
                let up = rays.get(re).map(|(_, r)| r.dir.y > 0.0).unwrap_or(false);
                piece.riding = None;
                piece.ray_cooldown = 0.5;
                if up {
                    // Pop out of the top with a little hop.
                    body.vel.y = crate::piece::JUMP_SPEED * 0.75;
                }
            }
            continue;
        }
        if piece.ray_cooldown > 0.0 {
            continue;
        }
        // Skip rays that would only push you into a wall, like the bottom
        // of a down-ray you've just ridden to the floor.
        let blocked = |ray: &Ray| {
            let mut probe = body.rect;
            let res = crate::physics::move_and_collide(
                &game.level.grid,
                &mut probe,
                ray.dir * 2.0,
                &game.gate_solids,
            );
            res.hit_x || res.hit_up || res.hit_down
        };
        let Some((re, ray)) = rays.iter().find(|(re, r)| {
            (leader || piece.ray_pass == Some(*re)) && r.holds(&body.rect) && !blocked(r)
        }) else {
            continue;
        };
        let Some(shape) = ray.shape_for(piece.value) else {
            if !leader {
                // Changed number since the leader got on: wait here instead.
                piece.ray_pass = None;
                piece.parked = true;
                continue;
            }
            let (way, part) = if ray.vertical() {
                ("columns", "wide")
            } else {
                ("rows", "tall")
            };
            let why = Say::new(
                vec![
                    ray_glyph(ray.k, ray.vertical()),
                    Glyph::piece(piece.value),
                    Glyph::Not,
                ],
                format!(
                    "A {k}-ray needs {k} {way}: {v} can't be {k} {part}.",
                    k = ray.k,
                    v = piece.value
                ),
            );
            game.refuse(&mut sfx, &mut piece, why);
            piece.ray_cooldown = 1.0;
            continue;
        };
        let mut anchor = bottom_center(&body.rect);
        if ray.vertical() {
            anchor.x = ray.rect.center().x;
        } else {
            anchor.y = ray.rect.min.y;
        }
        let Some(rect) = place_near(&game.level.grid, anchor, shape, &game.gate_solids) else {
            piece.ray_cooldown = 0.5;
            continue;
        };
        piece.shape = shape;
        body.rect = rect;
        piece.riding = Some(Riding {
            ray: re,
            vel: ray.dir * ray.speed(),
            k: ray.k,
            vertical: ray.vertical(),
        });
        piece.ray_pass = None;
        if leader {
            leader_took = Some(re);
        }
        sfx.play(crate::sound::Sound::RayOn);
        fx.add(crate::fx::Burst::sparkle(rect.center(), ray_color(ray.k)));
    }

    // The leader got on a ray: followers that fit it come along, and the
    // ones that don't wait where they are, so they don't walk off after it.
    let Some((re, ray)) = leader_took.and_then(|re| rays.get(re).ok()) else {
        return;
    };
    let mut waiting = Vec::new();
    for (_, mut piece, _, leader) in &mut pieces {
        if leader || piece.parked || piece.riding.is_some_and(|r| r.ray == re) {
            continue;
        }
        if ray.shape_for(piece.value).is_some() {
            piece.ray_pass = Some(re);
        } else {
            piece.ray_pass = None;
            piece.parked = true;
            piece.wobble = 0.3;
            waiting.push(piece.value);
        }
    }
    if !waiting.is_empty() {
        waiting.sort_unstable();
        game.toast(wait_message(&waiting, ray.k, ray.vertical()));
    }
}

/// A k-ray in a picture sentence.
fn ray_glyph(k: u32, vertical: bool) -> Glyph {
    Glyph::tagged(if vertical { Pic::RayUp } else { Pic::RayAcross }, k)
}

/// Why some followers stay behind when the leader gets on a k-ray: who
/// waits, asleep, and the ray they can't ride.
fn wait_message(values: &[u32], k: u32, vertical: bool) -> Say {
    let mut glyphs: Vec<Glyph> = values.iter().map(|&v| Glyph::piece(v)).collect();
    glyphs.extend([Glyph::icon(Pic::Zzz), ray_glyph(k, vertical), Glyph::Not]);
    Say::new(glyphs, wait_words(values, k, vertical))
}

fn wait_words(values: &[u32], k: u32, vertical: bool) -> String {
    let (way, part) = if vertical {
        ("columns", "wide")
    } else {
        ("rows", "tall")
    };
    let who = match values {
        [v] => format!("{v} waits here"),
        [rest @ .., last] => {
            let rest: Vec<String> = rest.iter().map(u32::to_string).collect();
            format!("{} and {last} wait here", rest.join(", "))
        }
        [] => String::new(),
    };
    let cant = match values {
        [v] => format!("{v} can't be {k} {part}"),
        _ => format!("they can't be {k} {part}"),
    };
    format!("{who}: a {k}-ray needs {k} {way}, and {cant}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ray(k: u32, dir: Vec2) -> Ray {
        Ray {
            rect: Aabb::new(Vec2::ZERO, Vec2::splat(TILE)),
            k,
            dir,
        }
    }

    #[test]
    fn vertical_rays_need_k_columns() {
        let r = ray(2, Vec2::Y);
        assert_eq!(r.shape_for(2), Some(Shape::new(2, 1)));
        assert_eq!(r.shape_for(4), Some(Shape::new(2, 2)));
        assert_eq!(r.shape_for(3), None);
        assert_eq!(ray(6, Vec2::Y).shape_for(12), Some(Shape::new(6, 2)));
    }

    #[test]
    fn horizontal_rays_need_k_rows() {
        let r = ray(3, Vec2::X);
        assert_eq!(r.shape_for(6), Some(Shape::new(2, 3)));
        assert_eq!(r.shape_for(4), None);
    }

    #[test]
    fn wait_message_names_who_waits() {
        assert_eq!(
            wait_message(&[3], 2, true).caption,
            "3 waits here: a 2-ray needs 2 columns, and 3 can't be 2 wide."
        );
        assert_eq!(
            wait_message(&[1, 3, 5], 2, false).caption,
            "1, 3 and 5 wait here: a 2-ray needs 2 rows, and they can't be 2 tall."
        );
        assert_eq!(
            wait_message(&[3], 2, true).glyphs,
            vec![
                Glyph::piece(3),
                Glyph::icon(Pic::Zzz),
                Glyph::tagged(Pic::RayUp, 2),
                Glyph::Not
            ]
        );
    }

    #[test]
    fn more_rays_ride_faster() {
        assert!(ray(5, Vec2::Y).speed() > ray(2, Vec2::Y).speed());
    }
}
