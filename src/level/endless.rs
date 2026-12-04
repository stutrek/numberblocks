//! The Number Trail: levels made by code, one after another for ever.
//!
//! Trail level `n` is built from a seed worked out from `n` alone, so it is
//! the same level on every play and for every player, and saved progress
//! ("Trail 12" is done) keeps meaning the same thing. Finishing the newest
//! level makes the next one (see `Levels::extend_endless`).
//!
//! A level is planned first, as a list of beats with the number you are
//! after each one, then laid out left to right on flat ground. Every beat
//! is a copy of a piece of a hand-made level that is known to work, and it
//! is only chosen when the number you'll have there can get past it. The
//! level number sets which ideas can turn up, how many beats there are and
//! how big the numbers get. Every fifth level is an exact race instead, and
//! every fifth from Trail 3 is a staircase: triangle numbers.

use std::collections::HashMap;

use bevy::math::IVec2;
use serde_json::{Value, json};

use super::{EntityData, LevelData, LevelKind};
use crate::numbers::DoorRule;
use crate::physics::{Tile, TileGrid};
use crate::util::XorShift;

/// The Number Trail's world number. It sits after every hand-made world.
pub const WORLD: u32 = 100;
/// Changing this changes every Trail level, so leave it alone once shipped.
const BASE_SEED: u32 = 0x5EED_0001;

/// A Trail level's name, which is also its key in saved progress.
pub fn name(n: u32) -> String {
    format!("Trail {n}")
}

/// The first Trail level not yet finished: the one to play next.
pub fn frontier(is_done: impl Fn(&str) -> bool) -> u32 {
    let mut n = 1;
    while is_done(&name(n)) {
        n += 1;
    }
    n
}

/// The seed for Trail level `n`.
pub fn seed(n: u32) -> u32 {
    // A 32-bit finaliser (from MurmurHash3), so neighbouring levels differ.
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ BASE_SEED;
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    x.max(1)
}

/// The biggest number a land level can ask you to be.
pub fn cap(n: u32) -> u32 {
    (5 + n / 2).min(24)
}

fn is_race(n: u32) -> bool {
    n.is_multiple_of(5)
}

/// Staircase levels (triangle numbers): Trail 3, 8, 13...
fn is_stairs(n: u32) -> bool {
    n % 5 == 3
}

/// A plain land level, made of beats.
#[cfg(test)]
fn is_land(n: u32) -> bool {
    !is_race(n) && !is_stairs(n)
}

/// Build Trail level `n` (counting from 1).
pub fn generate(n: u32) -> LevelData {
    let n = n.max(1);
    let mut rng = XorShift::new(seed(n));
    if is_race(n) {
        return race(n, &mut rng);
    }
    if is_stairs(n) {
        return stairs(n, &mut rng);
    }
    let plan = plan(n, &mut rng);
    build(n, &plan, &mut rng)
}

// ------------------------------------------------------------------ plans

/// The ideas a land level is made of, in the order they unlock. A level's
/// hint is about the latest idea in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Idea {
    Collect,
    Hop,
    CountDoor,
    Tunnel,
    TakeAway,
    Fire,
    LongBridge,
    Club,
    Double,
    StepWall,
    Naughty,
}

/// Each idea and the first Trail level it can appear in.
const UNLOCKS: [(Idea, u32); 11] = [
    (Idea::Collect, 1),
    (Idea::Hop, 1),
    (Idea::CountDoor, 2),
    (Idea::Tunnel, 4),
    (Idea::TakeAway, 6),
    (Idea::Fire, 8),
    (Idea::LongBridge, 11),
    (Idea::Club, 13),
    (Idea::Double, 16),
    (Idea::StepWall, 18),
    (Idea::Naughty, 21),
];

impl Idea {
    fn tip(self) -> &'static str {
        match self {
            Idea::Collect | Idea::Hop => {
                "Collect blocks to grow. The flag wants EXACTLY its number!"
            }
            Idea::CountDoor => "Doors want EXACTLY their number. Too many? SPLIT (S)!",
            Idea::Tunnel => "Low roof? Go flat with SHAPE (R) and crawl under!",
            Idea::TakeAway => "Too big for a door? SPLIT (S) and leave some blocks behind.",
            Idea::Fire => "Watch out for the fire! Go flat with SHAPE (R) to slip under it.",
            Idea::LongBridge => "Lava lake! Go long with SHAPE (R) to stretch across it.",
            Idea::Club => "Club doors let in a times table: the 2s club is 2, 4, 6, 8...",
            Idea::Double => "The x2 block doubles you!",
            Idea::StepWall => "Wall too high? SPLIT off 2 by the wall to make a step.",
            Idea::Naughty => "Octonaughty! JUMP over the Terrible Twos.",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Beat {
    /// Pickups worth these, one after another.
    Blocks(Vec<u32>),
    /// A lump of ground to jump.
    Hill {
        w: i32,
        h: i32,
    },
    /// A small dip of spikes or lava to jump.
    Pit {
        w: i32,
        lava: bool,
    },
    Door(DoorRule),
    /// A roof `gap` tiles over the ground.
    Tunnel {
        len: i32,
        gap: i32,
    },
    /// Lava too wide to jump easily: go long and walk over it.
    LavaLake {
        w: i32,
    },
    FireBar {
        speed: f32,
    },
    Double,
    /// A wall too high to jump, with a weight-2 pad by it to leave 2 on.
    StepWall,
    Naughty,
}

#[derive(Debug)]
struct Plan {
    start: u32,
    /// Each beat, with the number you are after it.
    beats: Vec<(Beat, u32)>,
    /// The biggest number on the way.
    max: u32,
    /// The latest idea used, for the hint.
    newest: Idea,
}

fn coin(rng: &mut XorShift) -> bool {
    rng.next_u32() & 1 == 0
}

fn range_i(rng: &mut XorShift, lo: i32, hi: i32) -> i32 {
    rng.range(lo as u32, hi.max(lo) as u32) as i32
}

/// Split `total` into one or two pickups.
fn pickups(rng: &mut XorShift, total: u32) -> Vec<u32> {
    if total >= 2 && coin(rng) {
        let a = rng.range(1, total - 1);
        vec![a, total - a]
    } else {
        vec![total]
    }
}

/// Whether an idea can be used when you are `v` (with `cap` the most).
fn feasible(idea: Idea, v: u32, cap: u32) -> bool {
    match idea {
        Idea::Collect | Idea::CountDoor => v < cap,
        Idea::Hop | Idea::Fire => true,
        Idea::Tunnel => v >= 2,
        Idea::TakeAway | Idea::StepWall => v >= 3,
        Idea::LongBridge => v >= 5,
        Idea::Club => v >= 2 && club_for(v, cap).is_some(),
        Idea::Double => v >= 2 && v * 2 <= cap,
        Idea::Naughty => v >= 4,
    }
}

/// A club door for `v`: its times table, and how many blocks to collect
/// first (0 if `v` is in it already).
fn club_for(v: u32, cap: u32) -> Option<(u32, u32)> {
    (0..=3).filter(|a| v + a <= cap).find_map(|a| {
        [5, 3, 2]
            .into_iter()
            .find(|k| (v + a).is_multiple_of(*k) && v + a > *k)
            .map(|k| (k, a))
    })
}

fn plan(n: u32, rng: &mut XorShift) -> Plan {
    let cap = cap(n);
    let unlocked: Vec<Idea> = UNLOCKS
        .iter()
        .filter(|(_, from)| n >= *from)
        .map(|(i, _)| *i)
        .collect();
    let newest_unlock = *unlocked.last().expect("Collect is always unlocked");
    let count = (3 + n / 6).min(7) as usize;
    // A newly unlocked idea is sure to turn up for a few levels.
    let fresh = UNLOCKS
        .iter()
        .any(|(i, from)| *i == newest_unlock && n < from + 4);
    let fresh_slot = fresh.then(|| rng.range(1, count as u32 - 1) as usize);

    let start = if n < 4 {
        1
    } else {
        rng.range(1, (cap / 3).max(1))
    };
    let mut v = start;
    let mut max = v;
    let mut newest = Idea::Collect;
    let mut beats = Vec::new();
    let push = |beats: &mut Vec<(Beat, u32)>, b: Beat, v: u32| beats.push((b, v));

    for i in 0..count {
        let wanted = if i == 0 {
            Idea::Collect
        } else if Some(i) == fresh_slot {
            newest_unlock
        } else {
            unlocked[rng.range(0, unlocked.len() as u32 - 1) as usize]
        };
        let idea = if feasible(wanted, v, cap) {
            wanted
        } else if v < cap {
            Idea::Collect
        } else {
            Idea::Hop
        };
        newest = newest.max(idea);
        match idea {
            Idea::Collect => {
                let total = rng.range(1, (cap - v).min(3 + n / 8));
                v += total;
                push(&mut beats, Beat::Blocks(pickups(rng, total)), v);
            }
            Idea::Hop => {
                let b = if coin(rng) {
                    Beat::Hill {
                        w: range_i(rng, 2, 5),
                        h: range_i(rng, 1, 3),
                    }
                } else {
                    Beat::Pit {
                        w: range_i(rng, 2, 3),
                        lava: coin(rng),
                    }
                };
                push(&mut beats, b, v);
            }
            Idea::CountDoor => {
                let room = cap - v;
                if room >= 2 && n >= 5 && coin(rng) {
                    // Two pickups but a door for only one of them: jump
                    // over the other, or SPLIT it off.
                    let a = rng.range(1, (room - 1).min(4));
                    let b = rng.range(1, (room - a).min(3));
                    let keep = if coin(rng) { a } else { b };
                    push(&mut beats, Beat::Blocks(vec![a, b]), v + a + b);
                    v += keep;
                } else {
                    let total = rng.range(1, room.min(4));
                    push(&mut beats, Beat::Blocks(pickups(rng, total)), v + total);
                    v += total;
                }
                push(&mut beats, Beat::Door(DoorRule::Equal(v)), v);
            }
            Idea::Tunnel => {
                let gap = if coin(rng) { 1 } else { 2 };
                let len = range_i(rng, 6, 12);
                push(&mut beats, Beat::Tunnel { len, gap }, v);
            }
            Idea::TakeAway => {
                v -= rng.range(1, (v - 1).min(4));
                push(&mut beats, Beat::Door(DoorRule::Equal(v)), v);
            }
            Idea::Fire => {
                let speed = rng.range(55, 95) as f32 * if coin(rng) { 1.0 } else { -1.0 };
                push(&mut beats, Beat::FireBar { speed }, v);
            }
            Idea::LongBridge => {
                let w = range_i(rng, 4, (v as i32 - 1).min(8));
                push(&mut beats, Beat::LavaLake { w }, v);
            }
            Idea::Club => {
                let (k, a) = club_for(v, cap).expect("checked by feasible");
                if a > 0 {
                    v += a;
                    push(&mut beats, Beat::Blocks(vec![a]), v);
                }
                push(&mut beats, Beat::Door(DoorRule::Club(k)), v);
            }
            Idea::Double => {
                v *= 2;
                push(&mut beats, Beat::Double, v);
            }
            Idea::StepWall => {
                v -= 2;
                push(&mut beats, Beat::StepWall, v);
            }
            Idea::Naughty => push(&mut beats, Beat::Naughty, v),
        }
        max = max.max(beats.iter().map(|(_, after)| *after).max().unwrap_or(v));
    }
    Plan {
        start,
        beats,
        max,
        newest,
    }
}

// ----------------------------------------------------------------- layout

/// Tiles and entities, in y-up tile coordinates like `tools/make_levels.py`.
struct Builder {
    height: i32,
    fills: Vec<(i32, i32, i32, i32, Tile)>,
    entities: Vec<EntityData>,
}

impl Builder {
    /// Fill a rectangle, corners included.
    fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: Tile) {
        self.fills.push((x0, y0, x1, y1, t));
    }

    fn ent(&mut self, kind: &str, x: i32, y: i32, w: i32, h: i32, fields: &[(&str, Value)]) {
        self.entities.push(EntityData {
            kind: kind.into(),
            tile: IVec2::new(x, y),
            size: IVec2::new(w, h),
            fields: fields
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect::<HashMap<_, _>>(),
        });
    }

    fn grid(&self, width: i32) -> TileGrid {
        let mut g = TileGrid::new(width, self.height);
        for &(x0, y0, x1, y1, t) in &self.fills {
            for y in y0.min(y1)..=y0.max(y1) {
                for x in x0.min(x1)..=x0.max(x1) {
                    g.set(x, y, t);
                }
            }
        }
        g
    }

    /// Lay out one beat from `x`, as `v`; returns where the next one starts.
    /// The ground's top is at y = 2. Beats that need a reshape or a split
    /// start with a flat run as long as the widest shape of `v`.
    fn beat(&mut self, beat: &Beat, x: i32, v: u32, rng: &mut XorShift) -> i32 {
        let top = self.height - 1;
        let lead = v as i32 + 2;
        match beat {
            Beat::Blocks(values) => {
                let mut x = x;
                for &value in values {
                    let block = [("Value", json!(value))];
                    match rng.range(0, 2) {
                        0 => {
                            self.ent("Block", x + 2, 2, 1, 1, &block);
                            x += 5;
                        }
                        1 => {
                            let h = range_i(rng, 1, 2);
                            self.fill(x + 1, 2, x + 3, 1 + h, Tile::Solid);
                            self.ent("Block", x + 2, 2 + h, 1, 1, &block);
                            x += 6;
                        }
                        _ => {
                            self.fill(x + 1, 3, x + 4, 3, Tile::OneWay);
                            self.ent("Block", x + 2, 4, 1, 1, &block);
                            x += 7;
                        }
                    }
                }
                x
            }
            Beat::Hill { w, h } => {
                self.fill(x + 2, 2, x + 1 + w, 1 + h, Tile::Solid);
                x + w + 4
            }
            Beat::Pit { w, lava } => {
                let t = if *lava { Tile::Lava } else { Tile::Spikes };
                self.fill(x + 2, 1, x + 1 + w, 1, t);
                x + w + 4
            }
            Beat::Door(rule) => {
                let (number, kind) = match rule {
                    DoorRule::Equal(k) => (*k, "Equal"),
                    DoorRule::Club(k) => (*k, "Club"),
                };
                self.ent(
                    "NumberDoor",
                    x + lead,
                    2,
                    1,
                    top - 1,
                    &[("Number", json!(number)), ("Rule", json!(kind))],
                );
                x + lead + 3
            }
            Beat::Tunnel { len, gap } => {
                let x0 = x + lead;
                self.fill(x0, 2 + gap, x0 + len - 1, top, Tile::Solid);
                if *gap == 1 && v >= 3 {
                    // A spiky dip only a flat piece wider than it can cross.
                    let w = (v as i32 - 1).min(3);
                    let mid = x0 + len / 2 - 1;
                    self.fill(mid, 1, mid + w - 1, 1, Tile::Spikes);
                }
                x0 + len + lead
            }
            Beat::LavaLake { w } => {
                self.fill(x + lead, 1, x + lead + w - 1, 1, Tile::Lava);
                x + lead + w + 2
            }
            Beat::FireBar { speed } => {
                let ax = x + lead + 3;
                self.fill(ax, 8, ax, 8, Tile::Solid);
                self.ent(
                    "FireBar",
                    ax,
                    8,
                    1,
                    1,
                    &[("Length", json!(3)), ("Speed", json!(speed))],
                );
                ax + 6
            }
            Beat::Double => {
                self.ent("Block", x + 2, 2, 1, 1, &[("Op", json!("Double"))]);
                x + 5
            }
            Beat::StepWall => {
                // As in Take_Away_Tunnel: SPLIT off 2 by the wall and it
                // falls asleep on the pad as a step. The new piece goes just
                // behind you, so the pad runs right up to the wall and is as
                // wide as you could be.
                let px = x + 3;
                let wall = px + v as i32;
                self.ent(
                    "Plate",
                    px,
                    2,
                    v as i32,
                    1,
                    &[
                        ("Weight", json!(2)),
                        ("Target", json!("Step")),
                        ("Group", json!("")),
                    ],
                );
                self.fill(wall, 2, wall + 4, 6, Tile::Solid);
                wall + 7
            }
            Beat::Naughty => {
                self.ent(
                    "Octonaughty",
                    x + 16,
                    2,
                    2,
                    4,
                    &[("Range", json!(12.0)), ("Interval", json!(3.0))],
                );
                x + 32
            }
        }
    }
}

fn build(n: u32, plan: &Plan, rng: &mut XorShift) -> LevelData {
    // Room overhead for the tallest shape on the way, and for jumping.
    let height = (plan.max as i32 + 6).max(16);
    let mut b = Builder {
        height,
        fills: Vec::new(),
        entities: Vec::new(),
    };
    b.ent("Start", 2, 2, 1, 1, &[("Value", json!(plan.start))]);
    let mut x = 6;
    let mut v = plan.start;
    for (i, (beat, after)) in plan.beats.iter().enumerate() {
        x = b.beat(beat, x, v, rng) + 2;
        v = *after;
        if i % 2 == 1 && i + 1 < plan.beats.len() {
            b.ent("Checkpoint", x, 2, 1, 1, &[]);
            x += 3;
        }
    }
    // The flag, with two spare blocks past it for anyone who is short.
    x += v as i32 + 2;
    b.ent("Exit", x, 2, 1, 2, &[("Number", json!(v))]);
    b.ent("Block", x + 4, 2, 1, 1, &[("Value", json!(1))]);
    b.ent("Block", x + 6, 2, 1, 1, &[("Value", json!(1))]);
    let width = x + 10;
    // Ground under everything; beats dig into it afterwards.
    b.fills.insert(0, (0, 0, width - 1, 1, Tile::Solid));

    LevelData {
        name: name(n),
        hint: format!("Make {v}! {}", plan.newest.tip()),
        kind: LevelKind::Land,
        world: WORLD,
        goal: v,
        fixed_camera: false,
        grid: b.grid(width),
        entities: b.entities,
    }
}

/// A staircase level, as in Stair_Builder: build steps 1, 2, 3... and the
/// staircase is a triangle number. Each round puts out blocks that make you
/// the next step, among a little new scenery.
fn stairs(n: u32, rng: &mut XorShift) -> LevelData {
    let most = (3 + n / 8).min(10);
    let steps = rng.range(most.saturating_sub(2).max(3), most);
    let (width, height) = (34, 18);
    let mut b = Builder {
        height,
        fills: vec![
            (0, 0, width - 1, 1, Tile::Solid),
            (0, 2, 0, height - 1, Tile::Solid),
            (width - 1, 2, width - 1, height - 1, Tile::Solid),
        ],
        entities: Vec::new(),
    };
    let s = steps as i32;
    b.ent("Stairs", 1, 2, s, s, &[]);
    b.ent("Start", s + 3, 2, 1, 1, &[("Value", json!(1))]);
    // Places for things, clear of the steps and the start.
    let slots: Vec<i32> = (s + 6..width - 3).step_by(4).collect();
    let scenery = |b: &mut Builder, round: u32, (x0, y0, x1, y1): (i32, i32, i32, i32), tile| {
        let fields = [("Round", json!(round)), ("Tile", json!(tile))];
        b.ent("Scenery", x0, y0, x1 - x0 + 1, y1 - y0 + 1, &fields);
    };
    // Round k makes step k: you start it as 1, so it needs k - 1 more.
    for round in 2..=steps {
        let need = round - 1;
        let count = rng.range(1, need.min(3).min(slots.len() as u32));
        let mut values = vec![1; count as usize];
        for _ in count..need {
            values[rng.range(0, count - 1) as usize] += 1;
        }
        let mut free = slots.clone();
        for value in values {
            let x = free.remove(rng.range(0, free.len() as u32 - 1) as usize);
            let y = match rng.range(0, 3) {
                // On the ground.
                0 => 2,
                // On a hill.
                1 => {
                    let h = range_i(rng, 1, 2);
                    scenery(&mut b, round, (x - 1, 2, x + 1, 1 + h), "Solid");
                    2 + h
                }
                // On a ledge.
                2 => {
                    // A jump of 3.5 reaches its top, 2 or 3 up.
                    let y = range_i(rng, 3, 4);
                    scenery(&mut b, round, (x - 1, y, x + 2, y), "Platform");
                    y + 1
                }
                // Over a little dip of lava or spikes: jump for it.
                _ => {
                    let t = if coin(rng) { "Lava" } else { "Spikes" };
                    scenery(&mut b, round, (x - 1, 1, x + 1, 1), t);
                    4
                }
            };
            let fields = [("Value", json!(value)), ("Round", json!(round))];
            b.ent("Block", x, y, 1, 1, &fields);
        }
    }
    let total = crate::numbers::triangle(steps);
    let terms: Vec<String> = (1..=steps).map(|k| k.to_string()).collect();
    LevelData {
        name: name(n),
        hint: format!(
            "Build a staircase to {steps}: {} = {total}! Walk into the next step as its number.",
            terms.join(" + ")
        ),
        kind: LevelKind::Land,
        world: WORLD,
        goal: 1,
        fixed_camera: true,
        grid: b.grid(width),
        entities: b.entities,
    }
}

/// An exact race, as in Exact_Finish, aiming higher as the trail goes on.
fn race(n: u32, rng: &mut XorShift) -> LevelData {
    let width = 100;
    let mut b = Builder {
        height: 14,
        fills: vec![
            (0, 0, width - 1, 0, Tile::Solid),
            (0, 6, width - 1, 6, Tile::Solid),
        ],
        entities: Vec::new(),
    };
    let lo = (4 + n / 3).min(40);
    let hi = (lo + 5 + n / 5).min(50);
    let speed = (4.0 + n as f32 / 40.0).min(5.5);
    b.ent(
        "Race",
        0,
        1,
        width,
        6,
        &[
            ("Mode", json!("Exact")),
            ("Speed", json!(speed)),
            ("Seed", json!(rng.next_u32().max(1))),
            ("GoalMin", json!(lo)),
            ("GoalMax", json!(hi)),
            ("Star", json!(0)),
        ],
    );
    b.ent("Start", 3, 1, 1, 1, &[("Value", json!(1))]);
    LevelData {
        name: name(n),
        hint: "Race! Grow to the number on the sign. JUMP switches lanes.".into(),
        kind: LevelKind::Race,
        world: WORLD,
        goal: 0,
        fixed_camera: false,
        grid: b.grid(width),
        entities: b.entities,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_number_same_level() {
        // Fields are a HashMap, so compare them sorted.
        let text = |l: &LevelData| {
            let mut out = format!("{} {} {} {:?}", l.name, l.hint, l.goal, l.grid);
            for e in &l.entities {
                let mut f: Vec<_> = e.fields.iter().map(|(k, v)| format!("{k}={v}")).collect();
                f.sort();
                out += &format!("\n{} {} {} {f:?}", e.kind, e.tile, e.size);
            }
            out
        };
        for n in [1, 2, 7, 33, 250] {
            assert_eq!(
                text(&generate(n)),
                text(&generate(n)),
                "Trail {n} changed between builds"
            );
        }
        assert_ne!(
            format!("{:?}", generate(3).grid),
            format!("{:?}", generate(4).grid)
        );
    }

    #[test]
    fn every_level_is_playable() {
        for n in 1..=500 {
            let l = generate(n);
            crate::level::tests::assert_playable(&l);
            assert_eq!(l.name, format!("Trail {n}"));
            assert_eq!(l.world, WORLD);
            if is_land(n) {
                assert!(
                    (1..=cap(n)).contains(&l.goal),
                    "{}: goal {}",
                    l.name,
                    l.goal
                );
                let exit = l.first("Exit").unwrap();
                assert_eq!(exit.int("Number", 0) as u32, l.goal);
            }
        }
    }

    #[test]
    fn plans_stay_in_range() {
        for n in 1..=500 {
            if !is_land(n) {
                continue;
            }
            let p = plan(n, &mut XorShift::new(seed(n)));
            let mut v = p.start;
            for (beat, after) in &p.beats {
                // Doors only take what you have, or less after a split.
                if let Beat::Door(rule) = beat {
                    assert!(rule.admits(*after), "Trail {n}: {rule:?} refuses {after}");
                    assert!(*after <= v, "Trail {n}: a door can't make you bigger");
                }
                assert!(
                    (1..=cap(n)).contains(after),
                    "Trail {n}: {beat:?} -> {after}"
                );
                v = *after;
            }
            assert!(p.max <= cap(n));
        }
    }

    #[test]
    fn new_ideas_turn_up() {
        // Each idea appears within a few levels of unlocking.
        for (idea, from) in UNLOCKS {
            let seen = (from..from + 4)
                .filter(|n| is_land(*n))
                .any(|n| plan(n, &mut XorShift::new(seed(n))).newest >= idea);
            assert!(seen, "{idea:?} never turns up after Trail {from}");
        }
    }

    #[test]
    fn staircases_make_triangle_numbers() {
        for n in (3..300).filter(|n| is_stairs(*n)) {
            let l = generate(n);
            let stairs = l.first("Stairs").unwrap();
            let steps = stairs.size.x as u32;
            assert!((3..=10).contains(&steps), "{}: {steps} steps", l.name);
            assert!(l.fixed_camera);
            // Each round's blocks make you exactly the next step.
            for round in 2..=steps {
                let sum: i64 = l
                    .entities
                    .iter()
                    .filter(|e| e.kind == "Block" && e.int("Round", 0) == round as i64)
                    .map(|e| e.int("Value", 0))
                    .sum();
                assert_eq!(sum as u32, round - 1, "{} round {round}", l.name);
            }
            // The tallest step fits under the ceiling with room to jump.
            assert!(2 + steps as i32 + 3 <= l.grid.height);
        }
    }

    #[test]
    fn frontier_is_first_unfinished() {
        let done = ["Trail 1", "Trail 2", "Trail 4"];
        assert_eq!(frontier(|n| done.contains(&n)), 3);
        assert_eq!(frontier(|_| false), 1);
    }

    #[test]
    fn numbers_grow_then_level_off() {
        assert_eq!(cap(1), 5);
        assert!(cap(20) > cap(2));
        assert_eq!(cap(10_000), 24);
        assert!(generate(10_000).goal <= 24);
    }

    /// `NB_TRAIL=18-20 cargo test print_trail -- --ignored --nocapture`
    /// draws those Trail levels (default 1-12), top row first.
    #[test]
    #[ignore]
    fn print_trail() {
        let spec = std::env::var("NB_TRAIL").unwrap_or_else(|_| "1-12".into());
        let (a, b) = spec.split_once('-').unwrap_or((&spec, &spec));
        let (a, b): (u32, u32) = (a.parse().unwrap_or(1), b.parse().unwrap_or(12));
        for n in a..=b {
            let l = generate(n);
            println!("== {} (goal {}) {}", l.name, l.goal, l.hint);
            if is_land(n) {
                let p = plan(n, &mut XorShift::new(seed(n)));
                println!("start {}: {:?}", p.start, p.beats);
            }
            for y in (0..l.grid.height).rev() {
                let row: String = (0..l.grid.width)
                    .map(|x| {
                        let e = l.entities.iter().find(|e| {
                            e.tile.x <= x
                                && x < e.tile.x + e.size.x
                                && e.tile.y <= y
                                && y < e.tile.y + e.size.y
                                && e.kind != "Race"
                        });
                        if let Some(e) = e {
                            return match e.kind.as_str() {
                                "Block" if e.string("Op") == "Double" => 'x',
                                "Block" => char::from_digit(e.int("Value", 1) as u32 % 10, 10)
                                    .unwrap_or('?'),
                                "Start" => 'S',
                                "Exit" => 'E',
                                "Checkpoint" => 'C',
                                "NumberDoor" => 'D',
                                "Plate" => 'p',
                                "FireBar" => 'F',
                                "Octonaughty" => '8',
                                "Stairs" => 's',
                                "Scenery" => '+',
                                _ => '?',
                            };
                        }
                        match l.grid.get(x, y) {
                            Tile::Solid => '#',
                            Tile::Lava => 'L',
                            Tile::Spikes => '^',
                            Tile::OneWay => '=',
                            Tile::Empty => '.',
                        }
                    })
                    .collect();
                println!("{row}");
            }
            println!();
        }
    }
}
