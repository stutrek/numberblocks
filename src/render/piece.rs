//! Drawing pieces: a stack of coloured blocks with a face and a number,
//! ray jets, and Rocket Ten.

use bevy::prelude::*;

use super::colors::{INK, RED, WHITE, block_style, ray_color};
use crate::game::Game;
use crate::game::Phase;
use crate::physics::TILE;
use crate::piece::actions::plan_split;
use crate::piece::shape::Shape;
use crate::piece::{Body, Intent, Leader, Mood, Piece};
use crate::rocket::Rocket;

#[derive(Clone, Copy, PartialEq, Debug)]
struct VisualKey {
    value: u32,
    shape: Shape,
    parked: bool,
    facing_right: bool,
    split_k: Option<u32>,
    marker: bool,
    /// The piece you control wears an outline.
    outline: bool,
    rocket: bool,
    preview: Option<SplitPreview>,
    mood: Mood,
}

/// While choosing a split: the two pieces it would make, drawn in place of
/// the leader. Offsets are from the leader's bottom-left corner.
#[derive(Clone, Copy, PartialEq, Debug)]
struct SplitPreview {
    keep: u32,
    keep_shape: Shape,
    keep_offset: Vec2,
    off: u32,
    off_shape: Shape,
    off_offset: Vec2,
}

/// One half of a split preview; it hops to show it's ready to go.
#[derive(Component)]
pub struct SplitGhost {
    base: Vec2,
    width: f32,
    phase: f32,
}

/// A ray jet on a piece: out of the bottom of a column, or the side of a row.
#[derive(Component)]
pub struct Jet {
    down: bool,
}

/// The glow around the piece you control (it pulses).
#[derive(Component)]
pub struct Outline;

const GLOW: Color = Color::srgb(1.0, 0.8, 0.05);

/// Rocket exhaust.
#[derive(Component)]
pub struct Flame;

/// What a piece's children were last built for; rebuilt when it changes.
#[derive(Component, Default)]
pub struct PieceVisual(Option<VisualKey>);

pub fn rebuild_piece_visuals(
    mut commands: Commands,
    game: Res<Game>,
    mut pieces: Query<(
        Entity,
        &Piece,
        &Body,
        &mut PieceVisual,
        Has<Leader>,
        Has<Rocket>,
    )>,
) {
    let count = pieces.iter().count();
    for (e, p, body, mut vis, leader, rocket) in &mut pieces {
        let split_k = if leader { game.split_select } else { None };
        let preview = split_k
            .filter(|_| !rocket)
            .and_then(|k| Some((k, plan_split(&game, p, body.rect, k)?)))
            .map(|(k, plan)| SplitPreview {
                keep: p.value - k,
                keep_shape: plan.leader_shape,
                keep_offset: plan.leader_rect.min - body.rect.min,
                off: k,
                off_shape: plan.new_shape,
                off_offset: plan.new_rect.min - body.rect.min,
            });
        let key = VisualKey {
            value: p.value,
            shape: p.shape,
            parked: p.parked,
            facing_right: p.facing >= 0.0,
            split_k,
            marker: leader && count > 1,
            outline: leader && !rocket,
            rocket,
            preview,
            // Everyone's delighted when the level's done.
            mood: if game.phase == Phase::Complete {
                Mood::Happy
            } else {
                p.mood
            },
        };
        if vis.0 == Some(key) {
            continue;
        }
        vis.0 = Some(key);
        commands.entity(e).despawn_children();
        commands.entity(e).with_children(|c| {
            if key.rocket {
                build_rocket(c, key)
            } else if let Some(pv) = key.preview {
                build_split_preview(c, key, pv)
            } else {
                build_piece(c, key)
            }
        });
    }
}

/// The leader as the two pieces a split would make, side by side, each with
/// its own shape, colours, face and number.
fn build_split_preview(c: &mut ChildSpawnerCommands, k: VisualKey, pv: SplitPreview) {
    let halves = [
        (pv.keep, pv.keep_shape, pv.keep_offset, true, 0.0),
        (
            pv.off,
            pv.off_shape,
            pv.off_offset,
            false,
            std::f32::consts::PI,
        ),
    ];
    for (value, shape, offset, marker, phase) in halves {
        let sub = VisualKey {
            value,
            shape,
            split_k: None,
            marker: marker && k.marker,
            outline: marker && k.outline,
            preview: None,
            ..k
        };
        c.spawn((
            SplitGhost {
                base: offset,
                width: shape.cols as f32 * TILE,
                phase,
            },
            Transform::from_translation(offset.extend(0.0)),
            Visibility::Inherited,
        ))
        .with_children(|c| build_piece(c, sub));
    }
}

fn build_piece(c: &mut ChildSpawnerCommands, k: VisualKey) {
    let (cols, rows) = (k.shape.cols, k.shape.rows);
    let size = Vec2::new(cols as f32, rows as f32) * TILE;
    // A racer's top row can be part-filled (see `shape::race_shape`): the
    // blocks fill from the bottom-left, and the top row is `top_w` wide.
    let top_w = k.value.saturating_sub((rows - 1) * cols).clamp(1, cols);
    // The piece you control: a dark ring and a bright glow around it, so it
    // stands out from its team against any background.
    if k.outline {
        // The full rows, then the top row (the same rectangle when it's full).
        let lower = Vec2::new(size.x, (rows - 1) as f32 * TILE);
        let top = Vec2::new(top_w as f32 * TILE, TILE);
        let parts = [
            (lower, lower / 2.0),
            (top, Vec2::new(top.x / 2.0, size.y - TILE / 2.0)),
        ];
        for (grow, z, glow) in [(16.0, -0.06, true), (6.0, -0.05, false)] {
            for (part, center) in parts {
                if part.y <= 0.0 {
                    continue;
                }
                let sprite =
                    Sprite::from_color(if glow { GLOW } else { INK }, part + Vec2::splat(grow));
                let tf = Transform::from_translation(center.extend(z));
                if glow {
                    c.spawn((Outline, sprite, tf));
                } else {
                    c.spawn((sprite, tf));
                }
            }
        }
    }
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
            if i >= k.value {
                continue;
            }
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
    let face_x = top_w as f32 * TILE / 2.0;
    let look = if k.facing_right { 2.0 } else { -2.0 };
    let mood = if k.parked { None } else { Some(k.mood) };
    face(
        c,
        Vec2::new(face_x, size.y - TILE * 0.42),
        7.0,
        size.y - TILE * 0.75,
        look,
        mood,
    );

    // Number label above the piece.
    c.spawn((
        Text2d::new(k.value.to_string()),
        TextFont::from_font_size(20.0),
        TextColor(INK),
        Transform::from_translation(Vec2::new(face_x, size.y + 14.0).extend(0.2)),
    ));
    if k.marker {
        c.spawn((
            Sprite::from_color(WHITE, Vec2::splat(10.0)),
            Transform::from_translation(Vec2::new(face_x, size.y + 34.0).extend(0.2))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
        ));
    }
}

/// A face: two eyes `gap` either side of `eyes`, a mouth at height
/// `mouth_y`, pupils looking `look` px sideways. `None` is asleep: eyes
/// shut. The mood shows as the shape of the eyes, brows and mouth.
fn face(
    c: &mut ChildSpawnerCommands,
    eyes: Vec2,
    gap: f32,
    mouth_y: f32,
    look: f32,
    mood: Option<Mood>,
) {
    // Each part a little in front of the last, so pupils always sit on top
    // of the whites (sprites at the same depth flicker in front of each
    // other).
    let mut z = 0.1;
    let mut bar = |at: Vec2, size: Vec2, turn: f32, color: Color| {
        z += 0.002;
        c.spawn((
            Sprite::from_color(color, size),
            Transform::from_translation(at.extend(z)).with_rotation(Quat::from_rotation_z(turn)),
        ));
    };
    let mouth = Vec2::new(eyes.x, mouth_y);
    for side in [-1.0, 1.0] {
        let eye = eyes + Vec2::new(side * gap, 0.0);
        match mood {
            None => bar(eye, Vec2::new(9.0, 2.5), 0.0, INK),
            Some(Mood::Happy) => {
                // Eyes squeezed shut with joy: little arches.
                bar(eye + Vec2::new(-2.2, 0.0), Vec2::new(6.0, 2.5), 0.7, INK);
                bar(eye + Vec2::new(2.2, 0.0), Vec2::new(6.0, 2.5), -0.7, INK);
                // Rosy cheeks.
                bar(
                    eye + Vec2::new(side * 3.0, -7.0),
                    Vec2::new(6.0, 3.5),
                    0.0,
                    CHEEK,
                );
            }
            Some(m) => {
                let (w, h, pupil) = if m == Mood::Wow {
                    (10.0, 13.0, Vec2::ZERO)
                } else {
                    (9.0, 11.0, Vec2::new(look, -1.0))
                };
                bar(eye, Vec2::new(w, h), 0.0, WHITE);
                bar(eye + pupil, Vec2::new(4.5, 6.0), 0.0, INK);
                if m == Mood::Oops {
                    // Worried brows, raised in the middle.
                    bar(
                        eye + Vec2::new(0.0, 8.5),
                        Vec2::new(9.0, 2.5),
                        -side * 0.4,
                        INK,
                    );
                }
            }
        }
    }
    match mood {
        Some(Mood::Happy) => {
            bar(mouth + Vec2::new(0.0, -1.0), Vec2::new(10.0, 3.0), 0.0, INK);
            bar(mouth + Vec2::new(-5.5, 0.5), Vec2::new(3.0, 5.0), 0.0, INK);
            bar(mouth + Vec2::new(5.5, 0.5), Vec2::new(3.0, 5.0), 0.0, INK);
        }
        Some(Mood::Oops) => {
            bar(mouth + Vec2::new(0.0, 1.0), Vec2::new(10.0, 3.0), 0.0, INK);
            bar(mouth + Vec2::new(-5.5, -0.5), Vec2::new(3.0, 5.0), 0.0, INK);
            bar(mouth + Vec2::new(5.5, -0.5), Vec2::new(3.0, 5.0), 0.0, INK);
        }
        Some(Mood::Wow) => bar(mouth, Vec2::new(7.0, 8.0), 0.0, INK),
        // Rocket Ten has no mouth when calm, as before.
        _ if gap > 8.0 => {}
        _ => bar(mouth, Vec2::new(10.0, 3.0), 0.0, INK),
    }
}

const CHEEK: Color = Color::srgba(1.0, 0.45, 0.55, 0.7);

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
    face(
        c,
        Vec2::new(size.x / 2.0, size.y - TILE * 0.6),
        9.0,
        size.y - TILE * 0.95,
        0.0,
        Some(k.mood),
    );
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

/// Split previews take turns hopping, like they can't wait to go.
pub fn animate_split_preview(time: Res<Time>, mut ghosts: Query<(&SplitGhost, &mut Transform)>) {
    let t = time.elapsed_secs() * 7.0;
    for (g, mut tf) in &mut ghosts {
        let hop = (t + g.phase).sin().max(0.0) * 5.0;
        let squash = 1.0 + 0.04 * (t + g.phase).cos();
        // Squash about the bottom centre, not the corner.
        let dx = (1.0 - squash) * g.width / 2.0;
        tf.translation = (g.base + Vec2::new(dx, hop)).extend(0.0);
        tf.scale = Vec3::new(squash, 2.0 - squash, 1.0);
    }
}

/// The outline glow breathes, so the piece you control catches the eye.
pub fn animate_outline(time: Res<Time>, mut glows: Query<&mut Sprite, With<Outline>>) {
    let a = 0.8 + 0.2 * (time.elapsed_secs() * 4.0).sin();
    for mut s in &mut glows {
        s.color.set_alpha(a);
    }
}

pub fn sync_piece_transforms(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut q: Query<(
        &Body,
        &Piece,
        &Intent,
        &mut Transform,
        &mut Visibility,
        Has<Leader>,
    )>,
) {
    let t = time.elapsed_secs();
    for (body, p, intent, mut tf, mut vis, leader) in &mut q {
        let wobble = if p.wobble > 0.0 {
            (t * 60.0).sin() * 3.0
        } else {
            0.0
        };
        // Followers standing still bob gently, each a little out of step.
        let bob = if !leader && body.grounded && intent.dir == 0.0 && p.riding.is_none() {
            (1.0 - (t * 2.5 + p.order as f32 * 1.3).cos()) * 1.5
        } else {
            0.0
        };
        // A level done: everyone dances, hopping one after another.
        let dance = if game.phase == Phase::Complete && p.riding.is_none() {
            (t * 7.0 - p.order as f32 * 0.9).sin().max(0.0) * 14.0
        } else {
            0.0
        };
        let at = body.drawn_min(fixed.overstep_fraction());
        tf.translation = (at + Vec2::new(wobble, bob + dance)).extend(10.0);
        let blink = p.invulnerable > 0.0 && (t * 12.0).sin() < 0.0;
        *vis = if blink {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}
