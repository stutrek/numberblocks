//! Race levels: your number runs along by itself on one of two lanes, and
//! math gates ("+4", "-3", "x2") come at you in pairs, one per lane. Jump
//! switches lanes, so you pick which gate to run through.
//!
//! Two kinds of race:
//! - **High:** cross the finish line as big as you can (a gold star for
//!   reaching the `Star` number).
//! - **Exact:** an endless track that finishes the moment you are exactly
//!   the level's goal. It's easy: one gate of every pair always takes you a
//!   step nearer (see `numbers::race_gates`).
//!
//! Gates are made as you go from a random seed: the `Race` entity's `Seed`
//! field, or a fresh one each play when that's 0. `NB_SEED` overrides it,
//! so scripted runs see the same gates every time.
//!
//! In the level file, a `Race` entity marks the track: its bottom is the low
//! lane's floor, its top the high lane's floor, and (in a High race) its
//! right edge the finish line. The racer starts at `Start`.
//!
//! The racer is moved here, not by `move_pieces`: it glides along its lane
//! and hops between lanes, and never collides with anything.

use bevy::prelude::*;

use crate::fx::{Burst, Fx};
use crate::game::{Game, Phase};
use crate::level::LevelData;
use crate::level::spawn::LevelEntity;
use crate::numbers::{RaceOp, race_gates};
use crate::physics::{Aabb, TILE};
use crate::piece::shape::race_shape;
use crate::piece::{Body, Intent, Leader, Piece, shape_size, top_center};
use crate::render::{INK, ray_color};
use crate::sound::{Sfx, Sound};
use crate::util::XorShift;

/// Seconds to hop from one lane to the other.
const HOP_TIME: f32 = 0.35;
/// Seconds to wait at the start before running.
const READY_TIME: f32 = 1.2;
/// How far ahead of the racer's front a new pair of gates appears, in tiles.
/// A pair is only made once the last one is passed, so it suits the number
/// you are now.
const GATES_AHEAD: f32 = 18.0;
/// The first pair of gates, in tiles past the start.
const FIRST_GATES: f32 = 12.0;
/// An endless track loops back by a whole number of tile pairs (so the
/// chequered ground lines up) once the front is this many tiles from its end.
const LOOP_MARGIN: f32 = 24.0;
/// Where the front lands after looping back, in tiles.
const LOOP_TO: f32 = 20.0;

#[derive(Component)]
pub struct Race {
    /// The floor of each lane, low then high, in pixels.
    lanes: [f32; 2],
    /// Tiles between the two lane floors.
    gap: u32,
    /// The finish line's x in pixels; `None` for an endless (exact) race.
    finish: Option<f32>,
    /// Finish the moment you are exactly this (an exact race).
    goal: Option<u32>,
    /// Where the racer's front starts, in pixels.
    start_front: f32,
    start_value: u32,
    /// Running speed, pixels per second.
    speed: f32,
    /// For a High race: finish as this or more for a gold star (0: none).
    star: u32,
    /// The level's seed (0: a fresh one each play).
    seed: u32,
    rng: XorShift,
    /// Counting down before running (seconds left).
    ready: f32,
    /// Where the next pair of gates goes at the earliest, in pixels.
    next_gates: f32,
}

impl Race {
    /// The tallest a racer can be and still fit under the high lane.
    fn max_rows(&self) -> u32 {
        self.gap - 1
    }
}

/// The racing piece: which lane it's in and how far through a hop.
#[derive(Component)]
pub struct Racer {
    lane: usize,
    hop_from: f32,
    /// 0 to 1 through a hop; 1 when on the lane.
    hop: f32,
}

/// A math gate across one lane.
#[derive(Component)]
pub struct RaceGate {
    op: RaceOp,
    x: f32,
    lane: usize,
    passed: bool,
}

/// Make the race from the level's `Race` entity, with its finish line.
pub fn spawn_race(commands: &mut Commands, level: &LevelData, rect: Aabb) {
    let race_e = level
        .first("Race")
        .expect("spawn_race is called for a Race entity");
    let lanes = [rect.min.y, rect.max.y];
    let gap = ((rect.max.y - rect.min.y) / TILE).round().max(2.0) as u32;
    let start = level.first("Start");
    let start_front = start.map_or(rect.min.x, |s| s.rect().max.x);
    let start_value = start.map_or(1, |s| s.int("Value", 1).max(1) as u32);
    let exact = race_e.string("Mode").eq_ignore_ascii_case("exact");
    let finish = (!exact).then_some(rect.max.x);

    if let Some(finish) = finish {
        spawn_finish_line(commands, finish, lanes[0], lanes[1] + gap as f32 * TILE);
    }
    commands.spawn((
        LevelEntity,
        Race {
            lanes,
            gap,
            finish,
            goal: exact.then_some(level.goal.max(1)),
            start_front,
            start_value,
            speed: race_e.float("Speed", 5.0) as f32 * TILE,
            star: race_e.int("Star", 0).max(0) as u32,
            seed: race_e.int("Seed", 0).max(0) as u32,
            rng: XorShift::default(),
            ready: READY_TIME,
            next_gates: start_front + FIRST_GATES * TILE,
        },
    ));
}

/// A chequered post up through both lanes, with FINISH over it.
fn spawn_finish_line(commands: &mut Commands, x: f32, bottom: f32, top: f32) {
    let square = TILE / 2.0;
    let rows = ((top - bottom) / square).round() as i32;
    commands
        .spawn((
            LevelEntity,
            Transform::from_xyz(x, bottom, 0.3),
            Visibility::default(),
        ))
        .with_children(|c| {
            for row in 0..rows {
                for col in 0..2 {
                    let dark = (row + col) % 2 == 0;
                    c.spawn((
                        Sprite::from_color(
                            if dark { INK } else { Color::WHITE },
                            Vec2::splat(square),
                        ),
                        Transform::from_xyz(
                            (col as f32 - 0.5) * square,
                            (row as f32 + 0.5) * square,
                            0.0,
                        ),
                    ));
                }
            }
            c.spawn((
                Text2d::new("FINISH"),
                TextFont::from_font_size(30.0),
                TextColor(INK),
                Transform::from_xyz(0.0, top - bottom + 22.0, 0.1),
            ));
        });
}

/// A gate: a see-through panel in the colour of its number, with its sign.
fn spawn_gate(commands: &mut Commands, race: &Race, op: RaceOp, x: f32, lane: usize) {
    let color = ray_color(op.number().max(1));
    // Up to the underside of the high lane's road.
    let h = (race.gap as f32 - 1.0) * TILE - 4.0;
    let w = TILE * 1.4;
    commands
        .spawn((
            LevelEntity,
            RaceGate {
                op,
                x,
                lane,
                passed: false,
            },
            Transform::from_xyz(x, race.lanes[lane], 5.0),
            Visibility::default(),
        ))
        .with_children(|c| {
            c.spawn((
                Sprite::from_color(color.with_alpha(0.35), Vec2::new(w, h)),
                Transform::from_xyz(0.0, h / 2.0, 0.0),
            ));
            for side in [-1.0, 1.0] {
                c.spawn((
                    Sprite::from_color(color, Vec2::new(5.0, h)),
                    Transform::from_xyz(side * w / 2.0, h / 2.0, 0.01),
                ));
            }
            c.spawn((
                Sprite::from_color(color, Vec2::new(w + 5.0, 5.0)),
                Transform::from_xyz(0.0, h, 0.01),
            ));
            c.spawn((
                Text2d::new(op.label()),
                TextFont::from_font_size(34.0),
                TextColor(INK),
                Transform::from_xyz(0.0, h / 2.0, 0.02),
            ));
        });
}

/// Where a racer of `piece`'s shape stands with its front at `front`.
fn racer_rect(front: f32, floor: f32, piece: &Piece) -> Aabb {
    let size = shape_size(piece.shape);
    Aabb::new(Vec2::new(front - size.x, floor), size)
}

/// The seed for this play: `NB_SEED` if set, then the level's, then a fresh one.
fn pick_seed(level_seed: u32, real: &Time<Real>) -> u32 {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(s) = std::env::var("NB_SEED")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
    {
        return s;
    }
    if level_seed != 0 {
        return level_seed;
    }
    (real.elapsed().as_nanos() as u32) | 1
}

/// Run the race: count down, run along, hop lanes on Jump, put out gates,
/// go through them, and finish.
pub fn run_race(
    mut commands: Commands,
    time: Res<Time>,
    real: Res<Time<Real>>,
    mut game: ResMut<Game>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    mut races: Query<&mut Race>,
    mut gates: Query<(Entity, &mut RaceGate, &mut Transform, &mut Visibility)>,
    mut leader: Query<
        (
            Entity,
            &mut Piece,
            &mut Body,
            &mut Intent,
            Option<&mut Racer>,
        ),
        With<Leader>,
    >,
) {
    let Ok(mut race) = races.single_mut() else {
        return;
    };
    let Ok((entity, mut piece, mut body, mut intent, racer)) = leader.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let jump = std::mem::take(&mut intent.jump_pressed);

    // A new racer (the level just started): line it up at the start.
    let Some(mut racer) = racer else {
        let seed = pick_seed(race.seed, &real);
        info!("race seed {seed}");
        race.rng = XorShift::new(seed);
        piece.value = race.start_value;
        piece.shape = race_shape(race.start_value, race.max_rows());
        body.rect = racer_rect(race.start_front, race.lanes[0], &piece);
        body.vel = Vec2::ZERO;
        body.grounded = true;
        commands.entity(entity).insert(Racer {
            lane: 0,
            hop_from: race.lanes[0],
            hop: 1.0,
        });
        return;
    };

    let playing = game.phase == Phase::Playing;
    if jump && playing {
        racer.hop_from = body.rect.min.y;
        racer.lane = 1 - racer.lane;
        racer.hop = 0.0;
        sfx.play(Sound::Jump);
    }

    let mut front = body.rect.max.x;
    if race.ready > 0.0 {
        race.ready -= dt;
        if race.ready <= 0.0 {
            fx.say(top_center(&body.rect), "Go!");
        }
    } else {
        front += race.speed * dt;
    }

    let level_w = game.level.size_px().x;
    match race.finish {
        // After the finish, run on to the end of the level.
        Some(finish) => front = front.min((level_w - TILE).max(finish)),
        // An endless track loops back (by an even number of tiles, so the
        // chequered ground looks the same) before reaching the end.
        None if front > level_w - LOOP_MARGIN * TILE => {
            let tiles = ((front / TILE - LOOP_TO) / 2.0).floor() * 2.0;
            let shift = tiles * TILE;
            front -= shift;
            race.next_gates -= shift;
            for (e, mut g, mut tf, _) in &mut gates {
                g.x -= shift;
                tf.translation.x -= shift;
                if g.x < 0.0 {
                    commands.entity(e).despawn();
                }
            }
        }
        None => {}
    }

    racer.hop = (racer.hop + dt / HOP_TIME).min(1.0);
    let h = racer.hop;
    let ease = h * h * (3.0 - 2.0 * h);
    let floor = race.lanes[racer.lane];
    let y = racer.hop_from
        + (floor - racer.hop_from) * ease
        + (h * std::f32::consts::PI).sin() * TILE;

    body.rect = racer_rect(front, y, &piece);
    body.vel = Vec2::new(race.speed, 0.0);
    body.grounded = h >= 1.0;
    if !playing {
        return;
    }

    // Gates the front has reached: the one in your lane counts.
    let mut waiting = false;
    for (_, mut gate, _, mut vis) in &mut gates {
        if gate.passed {
            continue;
        }
        if gate.x > front {
            waiting = true;
            continue;
        }
        gate.passed = true;
        if gate.lane != racer.lane {
            continue;
        }
        match gate.op.apply(piece.value) {
            Ok((value, sum)) => {
                let grew = value > piece.value;
                piece.value = value;
                piece.shape = race_shape(value, race.max_rows());
                body.rect = racer_rect(front, y, &piece);
                fx.say(top_center(&body.rect), sum);
                fx.add(Burst::sparkle(body.rect.center(), ray_color(value)));
                sfx.play(if grew {
                    Sound::Collect(value)
                } else {
                    Sound::Split
                });
                *vis = Visibility::Hidden;
            }
            Err(why) => {
                game.toast(why);
                piece.wobble = 0.3;
                sfx.play(Sound::Nope);
            }
        }
    }

    // An exact race ends the moment you're the goal.
    if let Some(goal) = race.goal
        && piece.value == goal
    {
        finish_race(&mut game, &mut sfx, &mut fx, &body, goal, piece.value);
        return;
    }
    if let Some(finish) = race.finish
        && front >= finish
    {
        let star = race.star;
        finish_race(&mut game, &mut sfx, &mut fx, &body, star, piece.value);
        return;
    }

    // Once the last pair is passed, put the next pair out ahead, made for
    // the number you are now.
    let x = race.next_gates.max(front + GATES_AHEAD * TILE);
    let room = race.finish.is_none_or(|f| x < f - 4.0 * TILE);
    if !waiting && room {
        let value = piece.value;
        let goal = race.goal;
        let pair = race_gates(&mut race.rng, value, goal);
        info!(
            "race gates at x {:.1}: low {}, high {}",
            x / TILE,
            pair[0].label(),
            pair[1].label()
        );
        for (lane, op) in pair.into_iter().enumerate() {
            spawn_gate(&mut commands, &race, op, x, lane);
        }
        race.next_gates = x;
    }
}

/// Done. The gold star is for finishing as `star` or more (see `ui::hud`).
fn finish_race(game: &mut Game, sfx: &mut Sfx, fx: &mut Fx, body: &Body, star: u32, value: u32) {
    game.hidden = star;
    game.found = value;
    game.phase = Phase::Complete;
    game.close_choosers();
    sfx.play(Sound::Complete);
    fx.add(Burst::confetti(body.rect.center()));
    fx.say(top_center(&body.rect), format!("You made {value}!"));
}
