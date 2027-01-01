//! Race levels: your number runs along by itself on one of two lanes, and
//! math gates ("+4", "-3", "x2") come at you in pairs, one per lane. Jump
//! switches lanes, so you pick which gate to run through.
//!
//! Two kinds of race:
//! - **High:** cross the finish line as big as you can (a gold star for
//!   reaching the `Star` number).
//! - **Exact:** an endless track that finishes the moment you are exactly
//!   the goal, a random number between the `Race` entity's `GoalMin` and
//!   `GoalMax`. Kids like to grow, so below the goal both gates make you
//!   bigger, one of them never past the goal (see `numbers::race_gates`).
//!   Get to double the goal and you start again from 1. A big sign at the
//!   top shows the goal, with a bar that fills as you grow.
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

use crate::game::{Game, Phase};
use crate::level::LevelData;
use crate::level::spawn::LevelEntity;
use crate::numbers::{RaceOp, race_gates};
use crate::physics::{Aabb, TILE};
use crate::piece::shape::race_shape;
use crate::piece::{Body, Intent, Leader, Piece, shape_size, top_center};
use crate::render::{INK, ray_color, rounded};
use crate::say::{Glyph, Pic, Say};
use crate::sound::{Sfx, Sound};
use kit::fx::{Burst, Fx};
use kit::rng::XorShift;

/// Races run this much faster than the level's `Speed` says (they felt
/// slow; scaling here leaves the level data, and its golden hashes, alone).
const SPEED_UP: f32 = 1.25;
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
    /// For an exact race: the range the goal is picked from.
    goal_range: Option<(u32, u32)>,
    /// Finish the moment you are exactly this (an exact race, once picked).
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
    let start_value = start.map_or(1, |s| s.value());
    let exact = race_e.string("Mode").eq_ignore_ascii_case("exact");
    let finish = (!exact).then_some(rect.max.x);

    if let Some(finish) = finish {
        spawn_finish_line(commands, finish, lanes[0], lanes[1] + gap as f32 * TILE);
    }
    if exact {
        spawn_goal_sign(commands);
    }
    commands.spawn((
        LevelEntity,
        Race {
            lanes,
            gap,
            finish,
            goal_range: exact.then(|| {
                let lo = race_e.int("GoalMin", 5).clamp(2, 50) as u32;
                (lo, (race_e.int("GoalMax", 20).clamp(2, 50) as u32).max(lo))
            }),
            goal: None,
            start_front,
            start_value,
            speed: race_e.float("Speed", 5.0) as f32 * TILE * SPEED_UP,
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
        });
}

/// A gate: a see-through panel in the colour of its number, with its sign
/// and what you'd be after it ("= 9"). In an exact race, the gate that
/// makes you exactly the goal wears the goal's flag.
fn spawn_gate(
    commands: &mut Commands,
    race: &Race,
    op: RaceOp,
    x: f32,
    lane: usize,
    result: Option<u32>,
    flag: Option<Handle<Image>>,
) {
    let hits_goal = result.is_some() && result == race.goal;
    let too_big = matches!((result, race.goal), (Some(r), Some(g)) if r > g);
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
                rounded(color.with_alpha(0.35), Vec2::new(w, h), 9.0),
                Transform::from_xyz(0.0, h / 2.0, 0.0),
            ));
            for side in [-1.0, 1.0] {
                c.spawn((
                    rounded(color, Vec2::new(7.0, h), 3.5),
                    Transform::from_xyz(side * w / 2.0, h / 2.0, 0.01),
                ));
            }
            c.spawn((
                rounded(color, Vec2::new(w + 7.0, 7.0), 3.5),
                Transform::from_xyz(0.0, h, 0.01),
            ));
            c.spawn((
                Text2d::new(op.label()),
                TextFont::from_font_size(34.0),
                TextColor(INK),
                Transform::from_xyz(0.0, h / 2.0 + 12.0, 0.02),
            ));
            if let Some(r) = result {
                // Past the goal shows in red: too big.
                let ink = if too_big {
                    Color::srgb(0.85, 0.1, 0.1)
                } else {
                    INK
                };
                c.spawn((
                    Text2d::new(format!("= {r}")),
                    TextFont::from_font_size(24.0),
                    TextColor(ink),
                    Transform::from_xyz(0.0, h / 2.0 - 20.0, 0.02),
                ));
            }
            if hits_goal && let Some(flag) = flag {
                c.spawn((
                    Sprite {
                        image: flag,
                        custom_size: Some(Vec2::splat(44.0)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, h + 26.0, 0.03),
                ));
            }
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
    pics: Option<Res<crate::ui::pics::Pics>>,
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
        if let Some((lo, hi)) = race.goal_range {
            let goal = race.rng.range(lo, hi);
            race.goal = Some(goal);
            game.level.goal = goal;
        }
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
        // Say what an exact race wants: from where you start to exactly
        // the goal.
        if let Some(goal) = race.goal {
            game.toast(Say::new(
                vec![
                    Glyph::piece(race.start_value),
                    Glyph::Then,
                    Glyph::tagged(Pic::Flag, goal),
                ],
                format!(
                    "Make exactly {goal}! Too big? Look for a take-away gate. \
                     At {} you start again.",
                    goal * 2
                ),
            ));
        }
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
            // Off we go: a green burst and a beep, no words.
            fx.add(Burst::sparkle(
                body.rect.center(),
                Color::srgb(0.24, 0.71, 0.29),
            ));
            sfx.play(Sound::Beep);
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
    let y =
        racer.hop_from + (floor - racer.hop_from) * ease + (h * std::f32::consts::PI).sin() * TILE;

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
            Err(why) => game.refuse(&mut sfx, &mut piece, why),
        }
    }

    // An exact race ends the moment you're the goal, and starts again
    // from the beginning number at double the goal.
    if let Some(goal) = race.goal {
        if piece.value == goal {
            finish_race(&mut game, &mut sfx, &mut fx, &body, goal, piece.value);
            return;
        }
        if piece.value >= goal * 2 {
            info!(
                "race: {} is too big for {goal}, starting again",
                piece.value
            );
            game.toast(crate::numbers::race_too_big(piece.value, goal));
            fx.add(Burst::puff(body.rect.center(), ray_color(piece.value)));
            sfx.play(Sound::Hurt);
            piece.value = race.start_value;
            piece.shape = race_shape(race.start_value, race.max_rows());
            piece.wobble = 0.3;
            body.rect = racer_rect(front, y, &piece);
        }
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
        let flag = pics.as_ref().map(|p| p.get(Pic::Flag).0);
        for (lane, op) in pair.into_iter().enumerate() {
            let result = op.apply(value).ok().map(|r| r.0);
            spawn_gate(&mut commands, &race, op, x, lane, result, flag.clone());
        }
        race.next_gates = x;
    }
}

/// Done. The gold star is for finishing as `star` or more (see `ui::hud`).
fn finish_race(game: &mut Game, sfx: &mut Sfx, fx: &mut Fx, body: &Body, star: u32, value: u32) {
    game.race = Some(crate::game::RaceResult { made: value, star });
    game.phase = Phase::Complete;
    game.close_choosers();
    sfx.play(Sound::Complete);
    fx.add(Burst::confetti(body.rect.center()));
}

/// The big goal sign at the top of an exact race: a flag and the goal
/// number, and a bar that fills as you grow. The goal is the middle of the bar and its end is
/// double the goal, where you start again.
#[derive(Component)]
pub struct GoalSign;
#[derive(Component)]
pub struct GoalNumber;
/// The flag on the goal sign (its picture is set once `Pics` is ready).
#[derive(Component)]
pub struct GoalFlag;
#[derive(Component)]
pub struct GoalFill;
/// Your number on the goal sign, and how far it is from the goal ("+5"
/// more to find, "-2" too many, or "=" when you're there).
#[derive(Component)]
pub struct GoalYou;
#[derive(Component)]
pub struct GoalNeed;

const SIGN_INK: Color = Color::srgb(0.12, 0.12, 0.2);
const BAR_W: f32 = 360.0;

fn spawn_goal_sign(commands: &mut Commands) {
    commands.spawn((
        LevelEntity,
        GoalSign,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(10),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6),
                padding: UiRect::axes(px(22), px(8)),
                border_radius: BorderRadius::all(px(18)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            children![
                (
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(10),
                        ..default()
                    },
                    children![
                        (
                            GoalYou,
                            Text::new(""),
                            TextFont::from_font_size(56.0),
                            TextColor(SIGN_INK),
                        ),
                        (
                            GoalNeed,
                            Text::new(""),
                            TextFont::from_font_size(40.0),
                            TextColor(SIGN_INK),
                        ),
                        (
                            GoalFlag,
                            ImageNode::default(),
                            Node {
                                width: px(60),
                                height: px(60),
                                ..default()
                            },
                        ),
                        (
                            GoalNumber,
                            Text::new(""),
                            TextFont::from_font_size(72.0),
                            TextColor(SIGN_INK),
                        ),
                    ],
                ),
                (
                    // The bar: up to the goal is fine, past it is too big.
                    Node {
                        width: px(BAR_W),
                        height: px(28),
                        border: UiRect::all(px(3)),
                        border_radius: BorderRadius::all(px(14)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BorderColor::all(SIGN_INK),
                    BackgroundColor(Color::srgb(0.86, 0.95, 0.84)),
                    children![
                        (
                            Node {
                                position_type: PositionType::Absolute,
                                left: percent(50),
                                width: percent(50),
                                height: percent(100),
                                border_radius: BorderRadius::right(px(11)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.78, 0.76)),
                        ),
                        (
                            GoalFill,
                            Node {
                                position_type: PositionType::Absolute,
                                width: percent(0),
                                height: percent(100),
                                border_radius: BorderRadius::left(px(11)),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                        ),
                        (
                            Node {
                                position_type: PositionType::Absolute,
                                left: percent(50),
                                margin: UiRect::left(px(-2)),
                                width: px(4),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(SIGN_INK),
                        ),
                    ],
                ),
            ],
        )],
    ));
}

/// Keep the goal sign showing the goal and how far you've grown towards it.
pub fn show_goal_sign(
    races: Query<&Race>,
    leader: Query<&Piece, With<Leader>>,
    pics: Option<Res<crate::ui::pics::Pics>>,
    mut flag: Query<&mut ImageNode, With<GoalFlag>>,
    mut number: Query<&mut Text, (With<GoalNumber>, Without<GoalYou>, Without<GoalNeed>)>,
    mut you: Query<&mut Text, (With<GoalYou>, Without<GoalNumber>, Without<GoalNeed>)>,
    mut need: Query<
        (&mut Text, &mut TextColor),
        (With<GoalNeed>, Without<GoalNumber>, Without<GoalYou>),
    >,
    mut fill: Query<(&mut Node, &mut BackgroundColor), With<GoalFill>>,
) {
    let Ok(race) = races.single() else { return };
    let Some(goal) = race.goal else { return };
    if let (Ok(mut img), Some(pics)) = (flag.single_mut(), pics) {
        let want = pics.get(Pic::Flag).0;
        if img.image != want {
            img.image = want;
        }
    }
    if let Ok(mut n) = number.single_mut() {
        let text = goal.to_string();
        if n.0 != text {
            n.0 = text;
        }
    }
    let value = leader.single().map_or(0, |p| p.value);
    if let Ok(mut t) = you.single_mut() {
        let text = value.to_string();
        if t.0 != text {
            t.0 = text;
        }
    }
    if let Ok((mut t, mut color)) = need.single_mut() {
        // Green: find this many more. Red: this many too many.
        let (text, ink) = match value.cmp(&goal) {
            std::cmp::Ordering::Less => (format!("+{}", goal - value), Color::srgb(0.15, 0.6, 0.2)),
            std::cmp::Ordering::Greater => {
                (format!("-{}", value - goal), Color::srgb(0.85, 0.1, 0.1))
            }
            std::cmp::Ordering::Equal => ("=".to_string(), SIGN_INK),
        };
        if t.0 != text {
            t.0 = text;
        }
        color.0 = ink;
    }
    if let Ok((mut node, mut bg)) = fill.single_mut() {
        let part = (value as f32 / (goal * 2) as f32).clamp(0.0, 1.0);
        node.width = percent(part * 100.0);
        bg.0 = ray_color(value.max(1));
    }
}
