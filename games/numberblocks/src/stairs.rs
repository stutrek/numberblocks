//! Staircase levels: build a staircase of numbers, 1 then 2 then 3...
//!
//! Walk into the next step as exactly its number and you become that step.
//! Then you start again as 1, and the room changes for the next round: new
//! scenery and new blocks to grow with. The level is done when the staircase
//! is. Losing every piece starts the round again with its blocks back out.
//!
//! In the level file, a `Stairs` entity marks where step 1 goes (its width
//! is the number of steps; they climb to the right). `Scenery` rectangles
//! and `Block`s with a `Round` field only appear in that round, where round
//! `k` is the one for building step `k`.

use bevy::prelude::*;
use bevy::text::TextLayoutInfo;

use crate::game::{Game, Phase};
use crate::level::LevelData;
use crate::level::spawn::LevelEntity;
use crate::physics::{Aabb, TILE, Tile, TileGrid};
use crate::pickups::Pickup;
use crate::piece::{Body, Leader, Piece, top_center};
use crate::render::{INK, WHITE, badge, block, ray_color, rounded, spawn_tiles};
use crate::sound::{Sfx, Sound};
use kit::fx::{Burst, Fx};

/// Tiles that are only there in one round.
struct RoundTiles {
    round: u32,
    min: IVec2,
    size: IVec2,
    tile: Tile,
}

/// A block that is only out in one round.
struct RoundBlock {
    round: u32,
    value: u32,
    double: bool,
    pos: Vec2,
}

#[derive(Component)]
pub struct Staircase {
    /// Bottom-left corner of step 1, in pixels.
    origin: Vec2,
    steps: u32,
    built: u32,
    /// The round whose scenery and blocks are out (0: none yet).
    shown: u32,
    /// The level's own tiles plus the steps built so far.
    base: TileGrid,
    scenery: Vec<RoundTiles>,
    blocks: Vec<RoundBlock>,
}

impl Staircase {
    /// Where step `k` stands: one tile wide and `k` tall.
    fn step_rect(&self, k: u32) -> Aabb {
        Aabb::new(
            self.origin + Vec2::new((k - 1) as f32 * TILE, 0.0),
            Vec2::new(TILE, k as f32 * TILE),
        )
    }

    /// The round being played: the step being built.
    fn round(&self) -> u32 {
        (self.built + 1).min(self.steps)
    }
}

/// The level's tile sprites, rebuilt when the scenery changes.
#[derive(Component)]
pub struct TileLayer;

/// The faint outline of the next step, with its number.
#[derive(Component)]
pub struct StairGhost;

/// The running total over the staircase, "1 + 2 + 3 = 6": the sum as
/// text, and the total (a triangle number) big, in a span after it.
#[derive(Component)]
pub struct StairTotal;
#[derive(Component)]
pub struct StairTotalNumber;
/// The white plate behind the total, and its dark edge: how much bigger
/// than the plate it is all round.
#[derive(Component)]
pub struct StairTotalPlate(f32);
const PLATE: Vec2 = Vec2::new(16.0, 62.0);

fn parse_tile(s: &str) -> Tile {
    match s.to_ascii_lowercase().as_str() {
        "lava" => Tile::Lava,
        "spikes" => Tile::Spikes,
        "platform" => Tile::OneWay,
        "empty" => Tile::Empty,
        _ => Tile::Solid,
    }
}

/// Make the staircase from the level's `Stairs` entity, collecting the
/// round-by-round scenery and blocks.
pub fn spawn_staircase(commands: &mut Commands, level: &LevelData, rect: Aabb, steps: u32) {
    let mut scenery = Vec::new();
    let mut blocks = Vec::new();
    for e in &level.entities {
        let round = e.round();
        match e.kind.as_str() {
            "Scenery" => scenery.push(RoundTiles {
                round,
                min: e.tile,
                size: e.size,
                tile: parse_tile(&e.string("Tile")),
            }),
            "Block" if round > 0 => blocks.push(RoundBlock {
                round,
                value: e.value(),
                double: e.is_doubler(),
                pos: e.rect().min,
            }),
            _ => {}
        }
    }
    // Over the finished staircase, with room for the step numbers below.
    let top = rect.min + Vec2::new(0.0, (steps as f32 + 2.4) * TILE);
    commands.spawn((
        LevelEntity,
        StairTotal,
        Text2d::new(""),
        TextFont::from_font_size(26.0),
        TextColor(INK),
        bevy::sprite::Anchor::CENTER_LEFT,
        Transform::from_translation((top + Vec2::new(PLATE.x + 8.0, 0.0)).extend(3.0)),
        children![
            (
                StairTotalNumber,
                TextSpan::new(""),
                TextFont::from_font_size(56.0),
                TextColor(INK),
            ),
            (
                StairTotalPlate(0.0),
                rounded(WHITE, PLATE, 20.0),
                Transform::from_xyz(0.0, 0.0, -0.1),
            ),
            (
                StairTotalPlate(3.0),
                rounded(INK, PLATE, 23.0),
                Transform::from_xyz(0.0, 0.0, -0.2),
            ),
        ],
    ));
    commands.spawn((
        LevelEntity,
        Staircase {
            origin: rect.min,
            steps: steps.max(1),
            built: 0,
            shown: 0,
            base: level.grid.clone(),
            scenery,
            blocks,
        },
    ));
}

/// A column of `k` blocks in `k`'s colours, with its number on top.
fn spawn_column(commands: &mut Commands, rect: Aabb, k: u32, alpha: f32, ghost: bool) {
    let mut e = commands.spawn((
        LevelEntity,
        Transform::from_translation(rect.min.extend(if ghost { 0.4 } else { 0.6 })),
        Visibility::default(),
    ));
    if ghost {
        e.insert(StairGhost);
    }
    e.with_children(|c| {
        for i in 0..k {
            let center = Vec2::new(TILE / 2.0, (i as f32 + 0.5) * TILE);
            let mut sprite = block(k, i, TILE);
            sprite.color = Color::WHITE.with_alpha(alpha);
            c.spawn((sprite, Transform::from_translation(center.extend(0.0))));
        }
        badge(c, k, Vec2::new(TILE / 2.0, k as f32 * TILE + 15.0), 0.02);
    });
}

/// Put out a round: its scenery (on top of the level and the steps so
/// far), its blocks, the next step's outline and the goal number.
fn show_round(
    commands: &mut Commands,
    game: &mut Game,
    s: &mut Staircase,
    tiles: &Query<Entity, With<TileLayer>>,
    pickups: &Query<Entity, With<Pickup>>,
    ghosts: &Query<Entity, With<StairGhost>>,
) {
    let r = s.round();
    let mut grid = s.base.clone();
    for t in s.scenery.iter().filter(|t| t.round == r) {
        for y in t.min.y..t.min.y + t.size.y {
            for x in t.min.x..t.min.x + t.size.x {
                grid.set(x, y, t.tile);
            }
        }
    }
    game.level.grid = grid;
    for e in tiles {
        commands.entity(e).despawn();
    }
    let kind = game.level.kind;
    commands
        .spawn((
            LevelEntity,
            TileLayer,
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|c| {
            // The steps built so far are blocks (see `spawn_column`), so no
            // earth or grass there.
            let at = (s.origin / TILE).round().as_ivec2();
            let steps = IRect::from_corners(at, at + IVec2::splat(s.built as i32));
            spawn_tiles(c, &game.level.grid, kind, steps)
        });

    for e in pickups {
        commands.entity(e).despawn();
    }
    for b in s.blocks.iter().filter(|b| b.round == r) {
        Pickup::spawn_uncounted(commands, b.value, b.double, b.pos);
    }
    for e in ghosts {
        commands.entity(e).despawn();
    }
    if s.built < s.steps {
        spawn_column(commands, s.step_rect(r), r, 0.3, true);
    }
    game.level.goal = r;
    s.shown = r;
}

/// Walking into the next step as its number makes you that step; then the
/// next round begins. Also puts each round out, and puts it out again
/// when every piece is lost.
pub fn build_stairs(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    mut stairs: Query<&mut Staircase>,
    mut pieces: Query<(Entity, &mut Piece, &Body, Has<Leader>)>,
    pickups: Query<Entity, With<Pickup>>,
    tiles: Query<Entity, With<TileLayer>>,
    ghosts: Query<Entity, With<StairGhost>>,
) {
    let Ok(mut s) = stairs.single_mut() else {
        return;
    };
    if game.phase != Phase::Playing {
        return;
    }
    // Everyone was lost (or this is the start): put the round out afresh.
    if pieces.is_empty() || s.shown != s.round() {
        show_round(&mut commands, &mut game, &mut s, &tiles, &pickups, &ghosts);
    }

    let k = s.built + 1;
    let slot = s.step_rect(k);
    let Some((_, mut piece, body, _)) = pieces.iter_mut().find(|p| p.3) else {
        return;
    };
    let at_slot = body.grounded
        && (body.rect.min.x - slot.min.x).abs() < TILE * 0.3
        && (body.rect.min.y - slot.min.y).abs() < TILE * 0.2;
    if !at_slot {
        return;
    }
    if piece.value != k {
        let why = crate::numbers::step_refusal(k, piece.value);
        game.refuse_once(&mut sfx, &mut piece, why);
        return;
    }

    // Become the step: it's solid ground from now on.
    s.built = k;
    let tx = (slot.min.x / TILE).round() as i32;
    let ty = (slot.min.y / TILE).round() as i32;
    for y in ty..ty + k as i32 {
        s.base.set(tx, y, Tile::Solid);
        game.level.grid.set(tx, y, Tile::Solid);
    }
    for e in &ghosts {
        commands.entity(e).despawn();
    }
    spawn_column(&mut commands, slot, k, 1.0, false);
    // The total over the stairs shows the whole sum; this shows it growing:
    // the old total plus the new step ("15 + 6 = 21").
    let before = crate::numbers::triangle(k - 1);
    fx.say(
        top_center(&slot),
        if k == 1 {
            "1".to_string()
        } else {
            crate::numbers::plus(before, k)
        },
    );
    fx.add(Burst::sparkle(slot.center(), ray_color(k)));
    for (e, ..) in &pieces {
        commands.entity(e).despawn();
    }
    game.close_choosers();
    if k == s.steps {
        game.phase = Phase::Complete;
        sfx.play(Sound::Complete);
        fx.add(Burst::confetti(slot.center()));
    } else {
        sfx.play(Sound::Collect(k));
    }
}

/// Keep the running total up to date, and make it pop when it grows.
pub fn show_stair_total(
    time: Res<Time>,
    stairs: Query<&Staircase>,
    mut total: Query<(&mut Text2d, &mut Transform, &TextLayoutInfo), With<StairTotal>>,
    mut plates: Query<
        (
            &StairTotalPlate,
            &mut Sprite,
            &mut Transform,
            &mut Visibility,
        ),
        Without<StairTotal>,
    >,
    mut number: Query<&mut TextSpan, With<StairTotalNumber>>,
    mut shown: Local<Option<u32>>,
    mut pop: Local<f32>,
) {
    let Ok(s) = stairs.single() else {
        *shown = None;
        return;
    };
    let Ok((mut text, mut tf, layout)) = total.single_mut() else {
        return;
    };
    if *shown != Some(s.built) {
        // Only pop for a new step, not when the level loads.
        if shown.is_some() {
            *pop = 1.0;
        }
        *shown = Some(s.built);
        let k = s.built;
        let (sum, big) = match k {
            0 => (String::new(), String::new()),
            1 => (String::new(), "1".to_string()),
            _ => (
                format!("{} = ", crate::numbers::staircase_terms(k)),
                crate::numbers::triangle(k).to_string(),
            ),
        };
        text.0 = sum;
        if let Ok(mut n) = number.single_mut() {
            n.0 = big;
        }
    }
    *pop = (*pop - time.delta_secs() * 2.5).max(0.0);
    tf.scale = Vec3::splat(1.0 + 0.3 * *pop * *pop);
    let w = layout.size.x / layout.scale_factor.max(0.01);
    for (plate, mut sprite, mut at, mut vis) in &mut plates {
        let size = Vec2::new(w + 2.0 * PLATE.x, PLATE.y) + 2.0 * plate.0;
        if sprite.custom_size != Some(size) {
            *sprite = rounded(sprite.color, size, 20.0 + plate.0);
        }
        at.translation.x = w / 2.0;
        vis.set_if_neq(if s.built == 0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
