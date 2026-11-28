//! Drawing pieces: a stack of coloured blocks with a face and a number,
//! ray jets, and Rocket Ten.

use bevy::prelude::*;

use super::colors::{INK, RED, WHITE, block_style, ray_color};
use crate::game::Game;
use crate::physics::TILE;
use crate::piece::shape::Shape;
use crate::piece::{Body, Leader, Piece};
use crate::rocket::Rocket;

#[derive(Clone, Copy, PartialEq, Debug)]
struct VisualKey {
    value: u32,
    shape: Shape,
    parked: bool,
    facing_right: bool,
    split_k: Option<u32>,
    marker: bool,
    rocket: bool,
}

/// A ray jet on a piece: out of the bottom of a column, or the side of a row.
#[derive(Component)]
pub struct Jet {
    down: bool,
}

/// Rocket exhaust.
#[derive(Component)]
pub struct Flame;

/// What a piece's children were last built for; rebuilt when it changes.
#[derive(Component, Default)]
pub struct PieceVisual(Option<VisualKey>);

pub fn rebuild_piece_visuals(
    mut commands: Commands,
    game: Res<Game>,
    mut pieces: Query<(Entity, &Piece, &mut PieceVisual, Has<Leader>, Has<Rocket>)>,
) {
    let count = pieces.iter().count();
    for (e, p, mut vis, leader, rocket) in &mut pieces {
        let key = VisualKey {
            value: p.value,
            shape: p.shape,
            parked: p.parked,
            facing_right: p.facing >= 0.0,
            split_k: if leader { game.split_select } else { None },
            marker: leader && count > 1,
            rocket,
        };
        if vis.0 == Some(key) {
            continue;
        }
        vis.0 = Some(key);
        commands.entity(e).despawn_children();
        commands.entity(e).with_children(|c| {
            if key.rocket {
                build_rocket(c, key)
            } else {
                build_piece(c, key)
            }
        });
    }
}

fn build_piece(c: &mut ChildSpawnerCommands, k: VisualKey) {
    let (cols, rows) = (k.shape.cols, k.shape.rows);
    let size = Vec2::new(cols as f32, rows as f32) * TILE;
    // Ray jets, hidden until used: one per column below, one per row each side.
    let down = ray_color(cols).with_alpha(0.85);
    for col in 0..cols {
        c.spawn((
            Jet { down: true },
            Sprite::from_color(down, Vec2::new(TILE * 0.45, TILE * 0.9)),
            Transform::from_xyz((col as f32 + 0.5) * TILE, -TILE * 0.45, -0.1),
            Visibility::Hidden,
        ));
    }
    let side = ray_color(rows).with_alpha(0.85);
    for r in 0..rows {
        for x in [-TILE * 0.45, size.x + TILE * 0.45] {
            c.spawn((
                Jet { down: false },
                Sprite::from_color(side, Vec2::new(TILE * 0.9, TILE * 0.45)),
                Transform::from_xyz(x, (r as f32 + 0.5) * TILE, -0.1),
                Visibility::Hidden,
            ));
        }
    }
    for r in 0..rows {
        for col in 0..cols {
            let i = r * cols + col;
            let (fill, border) = block_style(k.value, i);
            let center = Vec2::new(col as f32 + 0.5, r as f32 + 0.5) * TILE;
            c.spawn((
                Sprite::from_color(border, Vec2::splat(TILE)),
                Transform::from_translation(center.extend(0.0)),
            ));
            c.spawn((
                Sprite::from_color(fill, Vec2::splat(TILE - 6.0)),
                Transform::from_translation(center.extend(0.01)),
            ));
            if let Some(split) = k.split_k
                && i >= k.value - split
            {
                c.spawn((
                    Sprite::from_color(Color::srgba(1.0, 1.0, 1.0, 0.55), Vec2::splat(TILE - 6.0)),
                    Transform::from_translation(center.extend(0.02)),
                ));
            }
        }
    }

    // Face, centred on the top row.
    let face_y = size.y - TILE * 0.42;
    let look = if k.facing_right { 2.0 } else { -2.0 };
    for side in [-1.0, 1.0] {
        let eye = Vec2::new(size.x / 2.0 + side * 7.0, face_y);
        if k.parked {
            c.spawn((
                Sprite::from_color(INK, Vec2::new(9.0, 2.5)),
                Transform::from_translation(eye.extend(0.1)),
            ));
        } else {
            c.spawn((
                Sprite::from_color(WHITE, Vec2::new(9.0, 11.0)),
                Transform::from_translation(eye.extend(0.1)),
            ));
            c.spawn((
                Sprite::from_color(INK, Vec2::new(4.5, 6.0)),
                Transform::from_translation((eye + Vec2::new(look, -1.0)).extend(0.11)),
            ));
        }
    }
    c.spawn((
        Sprite::from_color(INK, Vec2::new(10.0, 3.0)),
        Transform::from_translation(Vec2::new(size.x / 2.0, size.y - TILE * 0.75).extend(0.1)),
    ));

    // Number label above the piece.
    c.spawn((
        Text2d::new(k.value.to_string()),
        TextFont::from_font_size(20.0),
        TextColor(INK),
        Transform::from_translation(Vec2::new(size.x / 2.0, size.y + 14.0).extend(0.2)),
    ));
    if k.marker {
        c.spawn((
            Sprite::from_color(WHITE, Vec2::splat(10.0)),
            Transform::from_translation(Vec2::new(size.x / 2.0, size.y + 34.0).extend(0.2))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
        ));
    }
}

/// Rocket Ten: ten white blocks with red borders in a 2×5 body, a nose cone,
/// fins, and any extra blocks strapped on as boosters.
fn build_rocket(c: &mut ChildSpawnerCommands, k: VisualKey) {
    let size = crate::rocket::ROCKET_SIZE;
    for i in 0..10u32 {
        let (col, row) = (i % 2, i / 2);
        let center = Vec2::new(col as f32 + 0.5, row as f32 + 0.5) * TILE;
        let (fill, border) = block_style(10, i);
        c.spawn((
            Sprite::from_color(border, Vec2::splat(TILE)),
            Transform::from_translation(center.extend(0.0)),
        ));
        c.spawn((
            Sprite::from_color(fill, Vec2::splat(TILE - 6.0)),
            Transform::from_translation(center.extend(0.01)),
        ));
    }
    let diamond = |c: &mut ChildSpawnerCommands, pos: Vec2, s: f32, color: Color, z: f32| {
        c.spawn((
            Sprite::from_color(color, Vec2::splat(s)),
            Transform::from_translation(pos.extend(z))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
        ));
    };
    // Nose cone and fins.
    diamond(c, Vec2::new(size.x / 2.0, size.y), size.x * 0.7, RED, -0.05);
    diamond(c, Vec2::new(0.0, TILE * 0.3), TILE * 0.8, RED, -0.05);
    diamond(c, Vec2::new(size.x, TILE * 0.3), TILE * 0.8, RED, -0.05);
    // Boosters: extra blocks in small columns on each side.
    let extra = k.value.saturating_sub(10);
    let small = TILE * 0.5;
    for i in 0..extra {
        let left = i % 2 == 0;
        let row = i / 2;
        let x = if left {
            -small * 0.5 - 2.0
        } else {
            size.x + small * 0.5 + 2.0
        };
        let y = small * 0.5 + row as f32 * small;
        let (fill, border) = block_style(extra, i);
        c.spawn((
            Sprite::from_color(border, Vec2::splat(small)),
            Transform::from_xyz(x, y, 0.02),
        ));
        c.spawn((
            Sprite::from_color(fill, Vec2::splat(small - 4.0)),
            Transform::from_xyz(x, y, 0.03),
        ));
    }
    // Exhaust.
    c.spawn((
        Flame,
        Sprite::from_color(
            Color::srgb(1.0, 0.55, 0.1),
            Vec2::new(TILE * 1.2, TILE * 1.4),
        ),
        Transform::from_xyz(size.x / 2.0, -TILE * 0.7, -0.1),
        Visibility::Hidden,
        children![(
            Sprite::from_color(
                Color::srgb(1.0, 0.9, 0.3),
                Vec2::new(TILE * 0.6, TILE * 0.9)
            ),
            Transform::from_xyz(0.0, 4.0, 0.01)
        )],
    ));
    // Face and number.
    for side in [-1.0, 1.0] {
        let eye = Vec2::new(size.x / 2.0 + side * 9.0, size.y - TILE * 0.6);
        c.spawn((
            Sprite::from_color(WHITE, Vec2::new(10.0, 12.0)),
            Transform::from_translation(eye.extend(0.1)),
        ));
        c.spawn((
            Sprite::from_color(INK, Vec2::new(5.0, 6.0)),
            Transform::from_translation((eye + Vec2::new(0.0, 1.0)).extend(0.11)),
        ));
    }
    c.spawn((
        Text2d::new(k.value.to_string()),
        TextFont::from_font_size(20.0),
        TextColor(INK),
        Transform::from_translation(Vec2::new(size.x / 2.0, size.y / 2.0).extend(0.2)),
    ));
}

/// Show jets and rocket flames while they're in use, with a flicker.
pub fn animate_jets(
    time: Res<Time>,
    pieces: Query<(&Piece, Option<&Rocket>)>,
    mut jets: Query<(&Jet, &ChildOf, &mut Visibility, &mut Transform), Without<Flame>>,
    mut flames: Query<(&ChildOf, &mut Visibility, &mut Transform), With<Flame>>,
) {
    let t = time.elapsed_secs();
    let flicker = 1.0 + 0.15 * (t * 40.0).sin();
    for (jet, parent, mut vis, mut tf) in &mut jets {
        let Ok((p, _)) = pieces.get(parent.parent()) else {
            continue;
        };
        let on = if jet.down { p.jets.down } else { p.jets.side };
        *vis = if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        tf.scale = if jet.down {
            Vec3::new(1.0, flicker, 1.0)
        } else {
            Vec3::new(flicker, 1.0, 1.0)
        };
    }
    for (parent, mut vis, mut tf) in &mut flames {
        let thrusting = pieces
            .get(parent.parent())
            .ok()
            .and_then(|(_, r)| r)
            .is_some_and(|r| r.thrusting);
        *vis = if thrusting {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        tf.scale = Vec3::new(1.0, flicker, 1.0);
    }
}

pub fn sync_piece_transforms(
    time: Res<Time>,
    mut q: Query<(&Body, &Piece, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    for (body, p, mut tf, mut vis) in &mut q {
        let wobble = if p.wobble > 0.0 {
            (t * 60.0).sin() * 3.0
        } else {
            0.0
        };
        tf.translation = (body.rect.min + Vec2::new(wobble, 0.0)).extend(10.0);
        let blink = p.invulnerable > 0.0 && (t * 12.0).sin() < 0.0;
        *vis = if blink {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}
