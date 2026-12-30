//! Copy pads: stand on an "x3" pad and copies of you stamp out beside you,
//! one at a time, counting "4, 8, 12", until you are 3 x 4 = 12. A pad
//! works once.

use bevy::prelude::*;

use crate::game::Game;
use crate::level::spawn::LevelEntity;
use crate::physics::{Aabb, TILE, fits};
use crate::piece::shape::{Shape, copy_candidates};
use crate::piece::{Body, Leader, Piece, bottom_center, place_near, top_center};
use crate::render::{INK, ray_color};

/// The biggest number a copy pad makes: past this there's no room.
const MOST: u32 = 100;
/// Seconds between copies.
const STEP: f32 = 0.3;
const GOLD: Color = Color::srgb(1.0, 0.84, 0.2);
const USED: Color = Color::srgb(0.72, 0.7, 0.66);

#[derive(Component)]
pub struct CopyPad {
    pub rect: Aabb,
    pub times: u32,
    pub used: bool,
}

/// The pad's top strip, which goes grey once it's used.
#[derive(Component)]
pub struct PadTop;

/// A piece being copied: `done` copies made so far, and the shape and place
/// it ends up in.
#[derive(Component)]
pub struct Copying {
    times: u32,
    done: u32,
    timer: f32,
    before: u32,
    to: (Shape, Aabb),
}

/// A faint copy shown while the copies are being made.
#[derive(Component)]
pub struct CopyGhost;

impl CopyPad {
    /// A pad on the ground across `rect` (its tiles), making `times` copies.
    pub fn spawn(commands: &mut Commands, rect: Aabb, times: u32) {
        let w = rect.size().x;
        let h = TILE * 0.3;
        commands
            .spawn((
                LevelEntity,
                CopyPad {
                    rect,
                    times,
                    used: false,
                },
                Transform::from_translation(
                    Vec2::new(rect.center().x, rect.min.y + h / 2.0).extend(1.6),
                ),
                Visibility::default(),
            ))
            .with_children(|c| {
                c.spawn((
                    Sprite::from_color(crate::render::darker(GOLD, 0.65), Vec2::new(w, h)),
                    Transform::default(),
                ));
                c.spawn((
                    PadTop,
                    Sprite::from_color(GOLD, Vec2::new(w - 4.0, h - 4.0)),
                    Transform::from_xyz(0.0, 0.0, 0.01),
                ));
                c.spawn((
                    Text2d::new(format!("x{times}")),
                    TextFont::from_font_size(16.0),
                    TextColor(INK),
                    Transform::from_xyz(0.0, 0.0, 0.02),
                ));
            });
    }
}

/// Where a piece copied on a pad goes: the first shape that fits with its
/// bottom-left where it is (copies to the right), or else near where it
/// stands.
fn copy_fit(game: &Game, shape: Shape, rect: Aabb, k: u32) -> Option<(Shape, Aabb)> {
    let cands = copy_candidates(shape, k);
    let grid = &game.level.grid;
    let solids = &game.gate_solids;
    cands
        .iter()
        .map(|s| {
            let size = Vec2::new(s.cols as f32, s.rows as f32) * TILE;
            (*s, Aabb::new(rect.min, size))
        })
        .find(|(_, r)| fits(grid, *r, solids))
        .or_else(|| {
            cands
                .iter()
                .find_map(|s| place_near(grid, bottom_center(&rect), *s, solids).map(|r| (*s, r)))
        })
}

/// The leader standing on an unused pad starts being copied, or hears why
/// it can't be.
#[allow(clippy::type_complexity)]
pub fn copy_pads(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut pads: Query<(&mut CopyPad, &Children)>,
    mut tops: Query<&mut Sprite, With<PadTop>>,
    mut leader: Query<
        (Entity, &mut Piece, &Body),
        (
            With<Leader>,
            Without<Copying>,
            Without<crate::rocket::Rocket>,
            Without<crate::race::Racer>,
        ),
    >,
) {
    let Ok((who, mut piece, body)) = leader.single_mut() else {
        return;
    };
    if !body.grounded || piece.riding.is_some() {
        return;
    }
    for (mut pad, children) in &mut pads {
        let on = pad.used
            || !body.rect.overlaps(&pad.rect)
            || body.rect.min.x.max(pad.rect.min.x) + TILE * 0.5
                > body.rect.max.x.min(pad.rect.max.x);
        if on {
            continue;
        }
        let k = pad.times;
        let after = piece.value * k;
        if after > MOST {
            let why = format!(
                "{} x {k} = {after}. That's too many! {MOST} is the most.",
                piece.value
            );
            game.refuse_once(&mut sfx, &mut piece, why);
            return;
        }
        let Some(to) = copy_fit(&game, piece.shape, body.rect, k) else {
            game.refuse_once(
                &mut sfx,
                &mut piece,
                format!("No room for {k} of you here! Find more space."),
            );
            return;
        };
        pad.used = true;
        for c in children.iter() {
            if let Ok(mut s) = tops.get_mut(c) {
                s.color = USED;
            }
        }
        commands.entity(who).insert(Copying {
            times: k,
            done: 1,
            timer: 0.0,
            before: piece.value,
            to,
        });
        return;
    }
}

/// Make the copies one at a time, then become all of them.
pub fn run_copying(
    time: Res<Time>,
    mut commands: Commands,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<kit::fx::Fx>,
    mut copying: Query<(Entity, &mut Copying, &mut Piece, &mut Body)>,
    ghosts: Query<Entity, With<CopyGhost>>,
) {
    for (e, mut c, mut piece, mut body) in &mut copying {
        c.timer -= time.delta_secs();
        if c.timer > 0.0 {
            continue;
        }
        c.timer = STEP;
        let v = c.before;
        if c.done < c.times {
            // The next copy, beside the last.
            let size = body.rect.size();
            let at = body.rect.min + Vec2::new(size.x * c.done as f32, 0.0);
            commands.spawn((
                LevelEntity,
                CopyGhost,
                Sprite::from_color(ray_color(v).with_alpha(0.45), size - 2.0),
                Transform::from_translation((at + size / 2.0).extend(9.0)),
            ));
            c.done += 1;
            fx.say(
                top_center(&body.rect),
                crate::numbers::skip_count(v, c.done),
            );
            sfx.play(crate::sound::Sound::Collect(v * c.done));
            continue;
        }
        for g in &ghosts {
            commands.entity(g).despawn();
        }
        let (shape, rect) = c.to;
        piece.value = v * c.times;
        piece.shape = shape;
        body.rect = rect;
        body.vel = Vec2::ZERO;
        piece.feel(crate::piece::Mood::Happy, 1.0);
        fx.say(top_center(&rect), crate::numbers::times(v, c.times));
        fx.add(kit::fx::Burst::sparkle(
            rect.center(),
            ray_color(piece.value),
        ));
        sfx.play(crate::sound::Sound::Reshape);
        commands.entity(e).remove::<Copying>();
    }
}
