//! The Number Trail: levels made by code, one after another for ever.
//!
//! Trail level `n` is built from a seed worked out from `n` alone, so it is
//! the same level on every play and for every player, and saved progress
//! ("Trail 12" is done) keeps meaning the same thing. Finishing the newest
//! level makes the next one (see `Levels::extend_trail`).
//!
//! Levels come in blocks of twelve, shuffled so the same kind never comes
//! twice in a row: five land levels, three rays levels, two rocket levels, a
//! race and a staircase (`kind_of`).
//!
//! A land level is planned first, as a list of beats with the number you are
//! after each one, then laid out left to right over ground that rises and
//! falls. Every beat is a copy of a piece of a hand-made level that is known
//! to work, and it is only chosen when the number you'll have there can get
//! past it. Each land level brings in one new idea until they are all out,
//! has a theme of two ideas it leans on, and from Trail 6 always has a
//! puzzle or two (a door, a plate, a shape to find).

use std::collections::HashMap;

use bevy::math::IVec2;
use serde_json::{Value, json};

use super::{EntityData, LevelData, LevelKind};
use crate::numbers::{DoorRule, square_root};
use crate::physics::{Tile, TileGrid};
use crate::piece::shape::{default_shape, shapes_for};
use crate::util::XorShift;

/// The Number Trail's world number. It sits after every hand-made world.
pub const WORLD: u32 = 100;
/// Changing this changes every Trail level, so leave it alone once shipped.
const BASE_SEED: u32 = 0x5EED_0002;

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

/// The biggest number a land level can ask you to be: up to 24 by Trail
/// 38, then slowly on to 50, where multiplying gets you.
pub fn cap(n: u32) -> u32 {
    if n <= 38 {
        (5 + n / 2).min(24)
    } else {
        (24 + (n - 38) / 4).min(50)
    }
}

/// The biggest number whose shapes lay out the old way: beats as wide or
/// tall as you are only come up to this, and the room before a beat and
/// the sky over a level stop growing here.
const ROOMY: u32 = 24;

/// Build Trail level `n` (counting from 1).
pub fn generate(n: u32) -> LevelData {
    let n = n.max(1);
    let mut rng = XorShift::new(seed(n));
    match kind_of(n) {
        TrailKind::Land => {
            let plan = plan(n, false, &mut rng);
            build(n, &plan, false, &mut rng)
        }
        TrailKind::Rays => {
            let plan = plan(n, true, &mut rng);
            build(n, &plan, true, &mut rng)
        }
        TrailKind::Rocket => rocket(n, &mut rng),
        TrailKind::Race => race(n, &mut rng),
        TrailKind::Stairs => stairs(n, &mut rng),
    }
}

// --------------------------------------------------------------- schedule

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrailKind {
    Land,
    Rays,
    Rocket,
    Race,
    Stairs,
}

const BLOCK: u32 = 12;

/// Trail 3 to 14: each kind in turn, so everything turns up early.
const FIRST_BLOCK: [TrailKind; 12] = {
    use TrailKind::*;
    [
        Rays, Land, Stairs, Land, Rocket, Land, Rays, Land, Race, Land, Rays, Rocket,
    ]
};

/// What each later block of twelve is made of.
const DECK: [TrailKind; 12] = {
    use TrailKind::*;
    [
        Land, Land, Land, Land, Land, Rays, Rays, Rays, Rocket, Rocket, Race, Stairs,
    ]
};

/// What kind of level Trail `n` is. Trail 1 and 2 are land; after that,
/// blocks of twelve that never put the same kind twice in a row.
fn kind_of(n: u32) -> TrailKind {
    if n < 3 {
        return TrailKind::Land;
    }
    let (block, i) = ((n - 3) / BLOCK, ((n - 3) % BLOCK) as usize);
    if block == 0 {
        FIRST_BLOCK[i]
    } else {
        block_deck(block)[i]
    }
}

/// A later block's order: the deck shuffled from the block's own seed. It
/// starts with land and doesn't end with it, so blocks join up without two
/// of a kind meeting.
fn block_deck(block: u32) -> [TrailKind; 12] {
    use TrailKind::*;
    let mut rng = XorShift::new(seed(block) ^ 0x00DE_C000);
    for _ in 0..10_000 {
        let mut d = DECK;
        for i in (1..d.len()).rev() {
            let j = rng.range(0, i as u32) as usize;
            d.swap(i, j);
        }
        if d[0] == Land && d[11] != Land && d.windows(2).all(|w| w[0] != w[1]) {
            return d;
        }
    }
    [
        Land, Rays, Land, Rocket, Land, Stairs, Land, Rays, Land, Race, Rays, Rocket,
    ]
}

/// How many land levels there are up to and including Trail `n`.
fn land_index(n: u32) -> u32 {
    if n < 3 {
        return n;
    }
    let lands = |d: &[TrailKind]| d.iter().filter(|k| **k == TrailKind::Land).count() as u32;
    let (block, i) = ((n - 3) / BLOCK, ((n - 3) % BLOCK) as usize);
    let first = if block == 0 {
        lands(&FIRST_BLOCK[..=i])
    } else {
        lands(&FIRST_BLOCK) + 5 * (block - 1) + lands(&block_deck(block)[..=i])
    };
    2 + first
}

// ------------------------------------------------------------------ plans

/// The ideas a land level is made of, in the order they unlock. A level's
/// hint is about the newest idea in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Idea {
    Collect,
    Hop,
    CountDoor,
    Tunnel,
    TakeAway,
    TallReach,
    Window,
    Fire,
    PlateGate,
    LongBridge,
    Club,
    Tube,
    Double,
    StepWall,
    MiniRay,
    TwoPlates,
    Naughty,
    Crawl,
    Bundle,
    ArrayDoor,
    CopyPad,
    SquareClub,
}

/// Each idea and the land level (counting land levels only) that brings it
/// in. Every land level up to the last brings in one.
const UNLOCKS: [(Idea, u32); 22] = [
    (Idea::Collect, 1),
    (Idea::Hop, 1),
    (Idea::CountDoor, 2),
    (Idea::Tunnel, 3),
    (Idea::TakeAway, 4),
    (Idea::TallReach, 5),
    (Idea::Window, 6),
    (Idea::Fire, 7),
    (Idea::Bundle, 8),
    (Idea::PlateGate, 9),
    (Idea::LongBridge, 10),
    (Idea::Club, 11),
    (Idea::Tube, 12),
    (Idea::Double, 13),
    (Idea::StepWall, 14),
    (Idea::ArrayDoor, 15),
    (Idea::MiniRay, 16),
    (Idea::CopyPad, 17),
    (Idea::TwoPlates, 18),
    (Idea::Naughty, 19),
    (Idea::SquareClub, 20),
    (Idea::Crawl, 21),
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
            Idea::TallReach => "A block up high? Stand TALL with SHAPE (R), then jump for it!",
            Idea::Window => "A low gap in the wall? Find a SHAPE (R) that fits through!",
            Idea::Fire => "Watch out for the fire! Go flat with SHAPE (R) to slip under it.",
            Idea::PlateGate => "SPLIT (S) on the plate: leave its number there to hold the gate.",
            Idea::LongBridge => "Lava lake! Go long with SHAPE (R) to stretch across it.",
            Idea::Club => "Club doors let in a times table: the 2s club is 2, 4, 6, 8...",
            Idea::Tube => "A hole only 1 wide? Go THIN with SHAPE (R) and drop down!",
            Idea::Double => "The x2 block doubles you!",
            Idea::StepWall => "Wall too high? SPLIT off 2 by the wall to make a step.",
            Idea::MiniRay => "Ride the ray up the wall! A 2-ray carries 2, 4, 6, 8...",
            Idea::TwoPlates => "Two plates, two gates! SPLIT twice to hold them both.",
            Idea::Naughty => "Octonaughty! JUMP over the Terrible Twos.",
            Idea::Crawl => "One of you is a STEP, one crawls under the door. Then JOIN (M)!",
            Idea::Bundle => "Bundles! Count them in jumps: 3, 6, 9... that's 3 x 3!",
            Idea::ArrayDoor => "This door wants one SHAPE. Find it with SHAPE (R): 12 is 3 x 4!",
            Idea::CopyPad => "Copy pad! Stand on it to make copies of you: 4 x 3 = 12.",
            Idea::SquareClub => "The Square Club! Only squares: 4 is 2 x 2, 9 is 3 x 3.",
        }
    }

    /// Something to work out, not just get past. Every level from Trail 6
    /// has one, and from Trail 14 two.
    fn is_puzzle(self) -> bool {
        matches!(
            self,
            Idea::CountDoor
                | Idea::TakeAway
                | Idea::TallReach
                | Idea::Window
                | Idea::PlateGate
                | Idea::LongBridge
                | Idea::Club
                | Idea::Tube
                | Idea::StepWall
                | Idea::TwoPlates
                | Idea::Crawl
                | Idea::ArrayDoor
                | Idea::SquareClub
        )
    }

    /// Ideas that turn up at most once in a level.
    fn once(self) -> bool {
        self.is_puzzle()
            || matches!(
                self,
                Idea::Double | Idea::Naughty | Idea::MiniRay | Idea::Bundle | Idea::CopyPad
            )
    }

    /// How often an idea is picked, before the level's theme.
    fn weight(self) -> u32 {
        match self {
            Idea::Collect => 3,
            Idea::Hop | Idea::Fire | Idea::Tunnel => 2,
            Idea::Double | Idea::Naughty | Idea::CopyPad => 1,
            Idea::Bundle => 2,
            // The old Trail had it everywhere.
            Idea::StepWall => 2,
            _ => 3,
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
    /// The ground steps up or down by `dy`.
    Steps {
        dy: i32,
    },
    /// A block `h` up, too high to jump to unless you stand 1 wide and tall.
    TallReach {
        h: i32,
        gain: u32,
    },
    /// A wall to the sky with an `h`-tall gap at the bottom.
    Window {
        h: i32,
    },
    /// A plate of weight `w` holding a gate open.
    PlateGate {
        w: u32,
    },
    /// Up onto a plateau, down a 1-wide hole into a cave under a wall.
    Tube,
    /// An up `k`-ray beside a wall `h` high. Leave `leave` blocks behind
    /// first, if your number doesn't share out over `k` columns.
    MiniRay {
        k: u32,
        h: i32,
        leave: u32,
    },
    /// A sideways `k`-ray over a bottomless chasm `gap` wide (Ray_Track),
    /// with a block worth `k` on it if `on_ray`. Leave `leave` blocks behind
    /// first.
    RayChasm {
        k: u32,
        gap: i32,
        leave: u32,
        on_ray: bool,
    },
    /// Two plates, each holding its own gate.
    TwoPlates {
        a: u32,
        b: u32,
    },
    /// A high wall over a crawl tunnel with an = `k` door in it, and a pad
    /// for `k` to wait on as a step.
    Crawl {
        k: u32,
    },
    /// A row of `count` blocks worth `each`, to skip count.
    Bundle {
        each: u32,
        count: u32,
    },
    /// A copy pad that makes you `k` times as many.
    CopyPad {
        k: u32,
    },
}

#[derive(Debug)]
struct Plan {
    start: u32,
    /// Each beat, with the number you are after it.
    beats: Vec<(Beat, u32)>,
    /// The ideas, in order (beats without one, like steps, aren't here).
    ideas: Vec<Idea>,
    /// The biggest number on the way.
    max: u32,
    /// The idea the hint is about: the new one, or the latest used.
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
        vec![total.max(1)]
    }
}

/// How high a block can sit for `v` to reach it only by standing 1 wide:
/// above where any other shape's jump gets to, and within a jump of 1 x v.
fn tall_reach(v: u32) -> Option<(i32, i32)> {
    if v < 5 {
        return None;
    }
    let others = shapes_for(v)
        .iter()
        .filter(|s| s.cols > 1)
        .map(|s| s.rows)
        .max()
        .unwrap_or(1) as i32;
    let (lo, hi) = (others + 4, (v as i32 + 1).min(others + 5));
    (lo <= hi).then_some((lo, hi))
}

/// Gap heights that `v`'s usual shape is too tall for but another fits.
fn window_heights(v: u32) -> Vec<i32> {
    let rows = default_shape(v).rows;
    shapes_for(v)
        .iter()
        .map(|s| s.rows)
        .filter(|r| *r >= 2 && *r < rows)
        .map(|r| r as i32)
        .collect()
}

/// Bundles that fit under the cap from `v`: (each, count).
fn bundles(v: u32, cap: u32) -> Vec<(u32, u32)> {
    (2..=5)
        .flat_map(|k| (2..=4).map(move |c| (k, c)))
        .filter(|(k, c)| v + k * c <= cap)
        .collect()
}

/// Copy pads that keep `v` under the cap.
fn copy_pads(v: u32, cap: u32) -> Vec<u32> {
    if v < 2 {
        return Vec::new();
    }
    (2..=5).filter(|k| v * k <= cap).collect()
}

/// Rectangles of `v` an array door can ask for: not 1 wide or 1 tall, and
/// not its usual shape, so it takes a SHAPE to get in.
fn arrays(v: u32) -> Vec<(u32, u32)> {
    let usual = default_shape(v);
    shapes_for(v)
        .into_iter()
        .filter(|s| s.cols >= 2 && s.rows >= 2 && *s != usual)
        .map(|s| (s.cols, s.rows))
        .collect()
}

/// A Square Club door for `v`: how many blocks to collect first (0 if `v`
/// is square already).
fn square_for(v: u32, cap: u32) -> Option<u32> {
    (0..=4).find(|a| v + a <= cap && v + a >= 4 && square_root(v + a).is_some())
}

/// Rays that `v` can ride up a wall on: k columns of v / k.
fn mini_rays(v: u32) -> Vec<u32> {
    (2..=v.min(6)).filter(|k| v.is_multiple_of(*k)).collect()
}

/// Whether an idea can be used when you are `v` (with `cap` the most).
fn feasible(idea: Idea, v: u32, cap: u32) -> bool {
    match idea {
        Idea::Collect | Idea::CountDoor => v < cap,
        Idea::Hop | Idea::Fire => true,
        Idea::Tunnel => v >= 2,
        Idea::TakeAway => v >= 3,
        // Beats as wide (or tall) as you are, only while that's not huge.
        Idea::StepWall | Idea::PlateGate => (3..=ROOMY).contains(&v),
        Idea::TallReach => v < cap && v <= ROOMY && tall_reach(v).is_some(),
        Idea::Window => !window_heights(v).is_empty(),
        Idea::LongBridge => v >= 5,
        Idea::Club => v >= 2 && club_for(v, cap).is_some(),
        Idea::Tube => v <= ROOMY && default_shape(v).cols >= 2,
        Idea::Double => v >= 2 && v * 2 <= cap,
        Idea::MiniRay => !mini_rays(v).is_empty(),
        Idea::TwoPlates | Idea::Crawl => (4..=ROOMY).contains(&v),
        Idea::Naughty => v >= 4,
        Idea::Bundle => !bundles(v, cap).is_empty(),
        Idea::CopyPad => !copy_pads(v, cap).is_empty(),
        Idea::ArrayDoor => !arrays(v).is_empty(),
        Idea::SquareClub => square_for(v, cap).is_some(),
    }
}

/// A club door for `v`: its times table, and how many blocks to collect
/// first (0 if `v` is in it already).
fn club_for(v: u32, cap: u32) -> Option<(u32, u32)> {
    (0..=3).filter(|a| v + a <= cap).find_map(|a| {
        // From 20, the 10s club too: 10, 20, 30...
        let tens = (v + a >= 20).then_some(10);
        tens.into_iter()
            .chain([5, 3, 2])
            .find(|k| (v + a).is_multiple_of(*k) && v + a > *k)
            .map(|k| (k, a))
    })
}

/// A Collect or TakeAway that makes `v` right for `idea`, if one does.
fn steer(idea: Idea, v: u32, cap: u32, ok: impl Fn(Idea) -> bool) -> Option<(Idea, u32)> {
    if ok(Idea::Collect)
        && let Some(t) = (1..=4).find(|t| v + t <= cap && feasible(idea, v + t, cap))
    {
        return Some((Idea::Collect, t));
    }
    if ok(Idea::TakeAway)
        && let Some(t) = (1..=4).find(|t| *t + 1 < v && feasible(idea, v - t, cap))
    {
        return Some((Idea::TakeAway, t));
    }
    None
}

/// Two ideas a level leans on, from the unlocked ones.
fn pick_theme(unlocked: &[Idea], rng: &mut XorShift) -> Vec<Idea> {
    let mut pool: Vec<Idea> = unlocked
        .iter()
        .copied()
        .filter(|i| !matches!(i, Idea::Collect | Idea::Hop))
        .collect();
    let mut theme = Vec::new();
    while theme.len() < 2 && !pool.is_empty() {
        theme.push(pool.remove(rng.range(0, pool.len() as u32 - 1) as usize));
    }
    theme
}

fn weighted(rng: &mut XorShift, options: &[(Idea, u32)]) -> Option<Idea> {
    let total: u32 = options.iter().map(|(_, w)| w).sum();
    if total == 0 {
        return None;
    }
    let mut r = rng.range(0, total - 1);
    for &(idea, w) in options {
        if r < w {
            return Some(idea);
        }
        r -= w;
    }
    None
}

/// Plan a land level, or with `rays`, a rays level: the same ground beats
/// and puzzles, with two or three ray crossings among them.
fn plan(n: u32, rays: bool, rng: &mut XorShift) -> Plan {
    let cap = cap(n);
    let level = land_index(n);
    let unlocked: Vec<Idea> = UNLOCKS
        .iter()
        .filter(|(_, from)| level >= *from)
        // A rays level has rays of its own.
        .filter(|(i, _)| !(rays && *i == Idea::MiniRay))
        .map(|(i, _)| *i)
        .collect();
    // The idea this level brings in: it turns up as soon as it can. Only
    // land levels bring ideas in.
    let mut fresh = UNLOCKS
        .iter()
        .find(|(_, from)| *from == level && level > 1 && !rays)
        .map(|(i, _)| *i);
    let introduced = fresh;
    let count = if rays {
        (3 + n / 8).min(6)
    } else {
        (3 + n / 6).min(7)
    } as usize;
    // Where the rays go, spread out among the ground beats (never first).
    let ray_count = if rays { 2 + (n >= 12) as usize } else { 0 };
    let ray_slots: Vec<usize> = (0..ray_count)
        .map(|j| (j + 1) * (count + ray_count) / (ray_count + 1))
        .collect();
    let mut last_k = 0;
    let mut tower = rays && coin(rng);
    let need = if n >= 14 {
        2
    } else if n >= 6 {
        1
    } else {
        0
    };
    // A couple of puzzles, with easier beats between them.
    let most = need.max(1) + 1;
    let theme = pick_theme(&unlocked, rng);

    let doubling = matches!(fresh, Some(Idea::Double | Idea::CopyPad));
    let start = if n < 4 || doubling {
        1
    } else {
        rng.range(1, (cap / 2).max(1))
    };
    let mut v = start;
    let mut max = v;
    let mut floor = 2;
    let mut beats: Vec<(Beat, u32)> = Vec::new();
    let mut ideas: Vec<Idea> = Vec::new();
    let mut puzzles = 0;
    let mut hops = 0;

    let mut i = 0;
    let mut ground = 0;
    while ground < count || ((puzzles < need || fresh.is_some()) && ground < count + 4) {
        if ray_slots.contains(&i) {
            ray_beat(n, cap, &mut v, &mut last_k, &mut tower, &mut beats, rng);
            max = max.max(v);
            i += 1;
            continue;
        }
        ground += 1;
        let last = ideas.last().copied();
        let usable = |idea: Idea, ideas: &[Idea]| {
            unlocked.contains(&idea)
                && Some(idea) != last
                && !(idea.once() && ideas.contains(&idea))
        };
        let (idea, amount) = if i == 0 {
            // Start by collecting. Before the x2 block, stay small enough
            // to double.
            let limit = if doubling {
                cap / 2 - v
            } else {
                cap - v
            };
            (
                Idea::Collect,
                Some(rng.range(1, limit.min(3 + n / 8).max(1))),
            )
        } else if let Some(f) = fresh.filter(|f| usable(*f, &ideas) && feasible(*f, v, cap)) {
            (f, None)
        } else if let Some((s, t)) = fresh.and_then(|f| steer(f, v, cap, |s| usable(s, &ideas))) {
            (s, Some(t))
        } else {
            let left = count.saturating_sub(ground - 1);
            let must_puzzle = puzzles < need && left <= need - puzzles;
            let options = |puzzle_only: bool| -> Vec<(Idea, u32)> {
                unlocked
                    .iter()
                    .copied()
                    .filter(|i| usable(*i, &ideas) && feasible(*i, v, cap))
                    .filter(|i| !(*i == Idea::Hop && hops >= 2))
                    .filter(|i| !puzzle_only || i.is_puzzle())
                    .filter(|i| !i.is_puzzle() || puzzles < most)
                    .map(|i| (i, i.weight() * if theme.contains(&i) { 3 } else { 1 }))
                    .collect()
            };
            let pick = must_puzzle
                .then(|| weighted(rng, &options(true)))
                .flatten()
                .or_else(|| weighted(rng, &options(false)));
            let fallback = if v < cap && last != Some(Idea::Collect) {
                Idea::Collect
            } else {
                Idea::Hop
            };
            (pick.unwrap_or(fallback), None)
        };

        if Some(idea) == fresh {
            fresh = None;
        }
        if idea.is_puzzle() {
            puzzles += 1;
        }
        ideas.push(idea);
        let push = |beats: &mut Vec<(Beat, u32)>, b: Beat, v: u32| beats.push((b, v));
        match idea {
            Idea::Collect => {
                let total = amount.unwrap_or_else(|| rng.range(1, (cap - v).min(3 + n / 8)));
                v += total;
                push(&mut beats, Beat::Blocks(pickups(rng, total)), v);
            }
            Idea::Hop => {
                hops += 1;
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
                    max = max.max(v + a + b);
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
                v -= amount.unwrap_or_else(|| rng.range(1, (v - 1).min(4)));
                push(&mut beats, Beat::Door(DoorRule::Equal(v)), v);
            }
            Idea::TallReach => {
                let (lo, hi) = tall_reach(v).expect("checked by feasible");
                let h = range_i(rng, lo, hi);
                let gain = rng.range(1, (cap - v).min(3));
                v += gain;
                push(&mut beats, Beat::TallReach { h, gain }, v);
            }
            Idea::Window => {
                let hs = window_heights(v);
                let h = hs[rng.range(0, hs.len() as u32 - 1) as usize];
                push(&mut beats, Beat::Window { h }, v);
            }
            Idea::Fire => {
                let speed = rng.range(55, 95) as f32 * if coin(rng) { 1.0 } else { -1.0 };
                push(&mut beats, Beat::FireBar { speed }, v);
            }
            Idea::PlateGate => {
                let w = rng.range(1, (v - 1).min(4));
                v -= w;
                push(&mut beats, Beat::PlateGate { w }, v);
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
            Idea::Tube => push(&mut beats, Beat::Tube, v),
            Idea::Double => {
                v *= 2;
                push(&mut beats, Beat::Double, v);
            }
            Idea::StepWall => {
                v -= 2;
                push(&mut beats, Beat::StepWall, v);
            }
            Idea::MiniRay => {
                let ks = mini_rays(v);
                let k = ks[rng.range(0, ks.len() as u32 - 1) as usize];
                push(&mut beats, Beat::MiniRay { k, h: 12, leave: 0 }, v);
            }
            Idea::TwoPlates => {
                let a = rng.range(1, (v - 3).min(3));
                let b = rng.range(1, (v - 1 - a).min(3));
                v -= a + b;
                push(&mut beats, Beat::TwoPlates { a, b }, v);
            }
            Idea::Naughty => push(&mut beats, Beat::Naughty, v),
            Idea::Bundle => {
                let opts = bundles(v, cap);
                let (each, count) = opts[rng.range(0, opts.len() as u32 - 1) as usize];
                v += each * count;
                push(&mut beats, Beat::Bundle { each, count }, v);
            }
            Idea::CopyPad => {
                let ks = copy_pads(v, cap);
                let k = ks[rng.range(0, ks.len() as u32 - 1) as usize];
                v *= k;
                push(&mut beats, Beat::CopyPad { k }, v);
            }
            Idea::ArrayDoor => {
                let opts = arrays(v);
                let (cols, rows) = opts[rng.range(0, opts.len() as u32 - 1) as usize];
                push(&mut beats, Beat::Door(DoorRule::Array { cols, rows }), v);
            }
            Idea::SquareClub => {
                let a = square_for(v, cap).expect("checked by feasible");
                if a > 0 {
                    v += a;
                    push(&mut beats, Beat::Blocks(vec![a]), v);
                }
                push(&mut beats, Beat::Door(DoorRule::Square), v);
            }
            Idea::Crawl => {
                let k = rng.range(2, (v - 2).min(4));
                push(&mut beats, Beat::Crawl { k }, v);
            }
        }
        max = max.max(v);
        // Now and then the ground steps up or down.
        if i > 0 && n >= 3 && rng.range(0, 2) == 0 {
            let dy = [-2, -1, 1, 2][rng.range(0, 3) as usize];
            let to = (floor + dy).clamp(2, 6);
            if to != floor {
                push(&mut beats, Beat::Steps { dy: to - floor }, v);
                floor = to;
            }
        }
        i += 1;
    }
    let newest = introduced
        .filter(|f| ideas.contains(f))
        .or_else(|| ideas.iter().copied().max())
        .unwrap_or(Idea::Collect);
    Plan {
        start,
        beats,
        ideas,
        max,
        newest,
    }
}

// ----------------------------------------------------------------- layout

/// Tiles and entities, in y-up tile coordinates like `tools/make_levels.py`.
struct Builder {
    height: i32,
    /// The top of the ground where the next beat goes.
    floor: i32,
    /// Where the ground's height changes: (from x, top).
    ground: Vec<(i32, i32)>,
    fills: Vec<(i32, i32, i32, i32, Tile)>,
    entities: Vec<EntityData>,
}

impl Builder {
    fn new(height: i32) -> Self {
        Builder {
            height,
            floor: 2,
            ground: vec![(0, 2)],
            fills: Vec::new(),
            entities: Vec::new(),
        }
    }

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

    fn plate(&mut self, x: i32, y: i32, w: i32, weight: u32, target: &str) {
        self.ent(
            "Plate",
            x,
            y,
            w,
            1,
            &[
                ("Weight", json!(weight)),
                ("Target", json!(target)),
                ("Group", json!("")),
            ],
        );
    }

    /// A gate from the ground to the sky.
    fn gate(&mut self, x: i32, id: &str) {
        let f = self.floor;
        self.ent("Gate", x, f, 1, self.height - f, &[("Id", json!(id))]);
    }

    /// Lay the ground under everything, under whatever beats dug into it.
    fn lay_ground(&mut self, width: i32) {
        let mut under = Vec::new();
        for (i, &(x0, top)) in self.ground.iter().enumerate() {
            let x1 = self.ground.get(i + 1).map_or(width, |g| g.0) - 1;
            // A top of 0 is a bottomless chasm.
            if top > 0 {
                under.push((x0, 0, x1, top - 1, Tile::Solid));
            }
        }
        under.append(&mut self.fills);
        self.fills = under;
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
    /// Beats that need a reshape or a split start with a flat run as long as
    /// the widest shape of `v`.
    fn beat(&mut self, beat: &Beat, x: i32, v: u32, rng: &mut XorShift) -> i32 {
        let top = self.height - 1;
        let f = self.floor;
        let lead = v.min(ROOMY) as i32 + 2;
        match beat {
            Beat::Blocks(values) => {
                let mut x = x;
                for &value in values {
                    let block = [("Value", json!(value))];
                    match rng.range(0, 3) {
                        0 => {
                            self.ent("Block", x + 2, f, 1, 1, &block);
                            x += 5;
                        }
                        1 => {
                            let h = range_i(rng, 1, 2);
                            self.fill(x + 1, f, x + 3, f - 1 + h, Tile::Solid);
                            self.ent("Block", x + 2, f + h, 1, 1, &block);
                            x += 6;
                        }
                        2 => {
                            self.fill(x + 1, f + 1, x + 4, f + 1, Tile::OneWay);
                            self.ent("Block", x + 2, f + 2, 1, 1, &block);
                            x += 7;
                        }
                        _ => {
                            // On a ledge over a lava dip.
                            self.fill(x + 2, f - 1, x + 4, f - 1, Tile::Lava);
                            self.fill(x + 1, f + 2, x + 5, f + 2, Tile::OneWay);
                            self.ent("Block", x + 3, f + 3, 1, 1, &block);
                            x += 8;
                        }
                    }
                }
                x
            }
            Beat::Hill { w, h } => {
                self.fill(x + 2, f, x + 1 + w, f - 1 + h, Tile::Solid);
                x + w + 4
            }
            Beat::Pit { w, lava } => {
                let t = if *lava { Tile::Lava } else { Tile::Spikes };
                self.fill(x + 2, f - 1, x + 1 + w, f - 1, t);
                x + w + 4
            }
            Beat::Door(rule) => {
                let (number, kind, cols) = match rule {
                    DoorRule::Equal(k) => (*k, "Equal", 0),
                    DoorRule::Club(k) => (*k, "Club", 0),
                    DoorRule::Array { cols, rows } => (cols * rows, "Array", *cols),
                    DoorRule::Square => (0, "Square", 0),
                };
                self.ent(
                    "NumberDoor",
                    x + lead,
                    f,
                    1,
                    self.height - f,
                    &if cols > 0 {
                        vec![
                            ("Number", json!(number)),
                            ("Rule", json!(kind)),
                            ("Cols", json!(cols)),
                        ]
                    } else {
                        vec![("Number", json!(number)), ("Rule", json!(kind))]
                    },
                );
                x + lead + 3
            }
            Beat::Tunnel { len, gap } => {
                let x0 = x + lead;
                self.fill(x0, f + gap, x0 + len - 1, top, Tile::Solid);
                if *gap == 1 && v >= 3 {
                    // A spiky dip only a flat piece wider than it can cross.
                    let w = (v as i32 - 1).min(3);
                    let mid = x0 + len / 2 - 1;
                    self.fill(mid, f - 1, mid + w - 1, f - 1, Tile::Spikes);
                }
                x0 + len + lead
            }
            Beat::LavaLake { w } => {
                self.fill(x + lead, f - 1, x + lead + w - 1, f - 1, Tile::Lava);
                x + lead + w + 2
            }
            Beat::FireBar { speed } => {
                let ax = x + lead + 3;
                self.fill(ax, f + 6, ax, f + 6, Tile::Solid);
                self.ent(
                    "FireBar",
                    ax,
                    f + 6,
                    1,
                    1,
                    &[("Length", json!(3)), ("Speed", json!(speed))],
                );
                ax + 6
            }
            Beat::Double => {
                self.ent("Block", x + 2, f, 1, 1, &[("Op", json!("Double"))]);
                x + 5
            }
            Beat::Bundle { each, count } => {
                // In a row on the ground, so they're taken one after
                // another. The id only has to differ within the level.
                for i in 0..*count as i32 {
                    self.ent(
                        "Block",
                        x + 2 + 3 * i,
                        f,
                        1,
                        1,
                        &[
                            ("Value", json!(each)),
                            ("Bundle", json!(x)),
                            ("Of", json!(count)),
                        ],
                    );
                }
                x + 3 * *count as i32 + 3
            }
            Beat::CopyPad { k } => {
                // The pad, then flat ground as long as the copies could be.
                self.ent("CopyPad", x + 2, f, 2, 1, &[("Times", json!(k))]);
                x + 4 + (v * k).max(10) as i32 + 2
            }
            Beat::StepWall => {
                // As in Take_Away_Tunnel: SPLIT off 2 by the wall and it
                // falls asleep on the pad as a step. The new piece goes just
                // behind you, so the pad runs right up to the wall and is as
                // wide as you could be.
                let px = x + 3;
                let wall = px + v as i32;
                self.plate(px, f, v as i32, 2, "Step");
                self.fill(wall, f, wall + 4, f + 4, Tile::Solid);
                wall + 7
            }
            Beat::Naughty => {
                self.ent(
                    "Octonaughty",
                    x + 16,
                    f,
                    2,
                    4,
                    &[("Range", json!(12.0)), ("Interval", json!(3.0))],
                );
                x + 32
            }
            Beat::Steps { dy } => {
                self.floor = f + dy;
                self.ground.push((x + 2, self.floor));
                x + 4
            }
            Beat::TallReach { h, gain } => {
                // Flat all round, so there's nothing to jump from.
                self.ent(
                    "Block",
                    x + lead + 3,
                    f + h,
                    1,
                    1,
                    &[("Value", json!(gain))],
                );
                x + lead + 8
            }
            Beat::Window { h } => {
                // As in Tall_Order: a wall to the sky, open at the bottom.
                let x0 = x + lead;
                self.fill(x0, f + h, x0 + 1, top, Tile::Solid);
                x0 + 5
            }
            Beat::PlateGate { w } => {
                // As in Split_Up. The gate is far enough off that standing
                // on the plate yourself won't hold it open as you get there.
                let px = x + 3;
                let id = format!("G{px}");
                self.plate(px, f, v as i32, *w, &id);
                let gx = px + v as i32 + lead;
                self.gate(gx, &id);
                gx + 3
            }
            Beat::TwoPlates { a, b } => {
                let px = x + 3;
                let (ia, ib) = (format!("G{px}"), format!("H{px}"));
                self.plate(px, f, v as i32, *a, &ia);
                let qx = px + v as i32 + 2;
                self.plate(qx, f, v as i32, *b, &ib);
                let gx = qx + v as i32 + lead;
                self.gate(gx, &ia);
                self.gate(gx + 3, &ib);
                gx + 6
            }
            Beat::Tube => {
                // As in Shape_Shifter: a step up onto a plateau, a 1-wide
                // hole down into a 2-tall cave, and a wall to the sky over
                // the cave, so the hole is the only way on.
                let cols = default_shape(v).cols as i32;
                self.fill(x + 1, f, x + 2, f, Tile::Solid);
                let xs = x + 3;
                let xt = xs + cols + 3;
                let xe = xt + v as i32 + 1;
                self.fill(xs, f, xe, f + 2, Tile::Solid);
                self.fill(xt, f, xe, f + 1, Tile::Empty);
                self.fill(xt, f + 2, xt, f + 2, Tile::Empty);
                self.fill(xe, f + 3, xe, top, Tile::Solid);
                xe + 3
            }
            Beat::MiniRay { k, h, .. } => {
                // As in Ride_The_Rays: the ray, and the ledge it reaches
                // right beside its top. The lead before it is room to split.
                let rx = x + lead;
                let k = *k as i32;
                self.ent(
                    "Ray",
                    rx,
                    f,
                    k,
                    *h,
                    &[("K", json!(k)), ("Dir", json!("Up"))],
                );
                self.fill(rx + k, f, rx + k + 3, f + h - 1, Tile::Solid);
                rx + k + 6
            }
            Beat::RayChasm { k, gap, on_ray, .. } => {
                // As in Ray_Track: a checkpoint, room to split, then the ray
                // starts two tiles before the edge and ends at the far one.
                // Falling in sends you back to the checkpoint.
                self.ent("Checkpoint", x + 1, f, 1, 1, &[]);
                let rx = x + 3 + lead;
                let k = *k as i32;
                self.ent(
                    "Ray",
                    rx,
                    f,
                    gap + 2,
                    k,
                    &[("K", json!(k)), ("Dir", json!("Right"))],
                );
                self.ground.push((rx + 2, 0));
                self.ground.push((rx + 2 + gap, f));
                if *on_ray {
                    let value = [("Value", json!(k))];
                    self.ent("Block", rx + 2 + gap / 2, f, 1, 1, &value);
                }
                rx + gap + 4
            }
            Beat::Crawl { k } => {
                // As in Step_And_Crawl: k waits on the pad as a step for
                // the rest to climb the wall, then crawls under it through
                // the = k door, and you JOIN up again.
                let px = x + 3;
                let wall = px + v as i32;
                let h = (default_shape(*k).rows as i32 + 2).max(4);
                let len = 7;
                self.plate(px, f, v as i32, *k, "Pad");
                self.fill(wall, f + 1, wall + len - 1, f + h - 1, Tile::Solid);
                self.ent(
                    "NumberDoor",
                    wall + len / 2,
                    f,
                    1,
                    1,
                    &[("Number", json!(k)), ("Rule", json!("Equal"))],
                );
                self.plate(wall + len - 3, f + h, 2, 1, "Rest");
                wall + len + 3
            }
        }
    }
}

/// How tall a land level must be for its beats.
fn land_height(plan: &Plan) -> i32 {
    let mut floor = 2;
    let mut top = 16;
    let mut v = plan.start;
    for (beat, after) in &plan.beats {
        let need = match beat {
            Beat::Steps { dy } => {
                floor += dy;
                0
            }
            Beat::MiniRay { k, h, leave } => h + ((v - leave) / k) as i32 + 4,
            Beat::RayChasm { k, .. } => *k as i32 + 4,
            Beat::Tube => 3 + v as i32 + 3,
            _ => 0,
        };
        top = top
            .max(floor + need)
            .max(floor + plan.max.min(ROOMY) as i32 + 6);
        v = *after;
    }
    top
}

fn build(n: u32, plan: &Plan, rays: bool, rng: &mut XorShift) -> LevelData {
    let mut b = Builder::new(land_height(plan));
    b.ent("Start", 2, 2, 1, 1, &[("Value", json!(plan.start))]);
    let mut x = 6;
    let mut v = plan.start;
    let mut done = 0;
    let ideas = plan.ideas.len();
    for (beat, after) in &plan.beats {
        x = b.beat(beat, x, v, rng) + 2;
        v = *after;
        if matches!(beat, Beat::Steps { .. }) {
            continue;
        }
        done += 1;
        if done % 2 == 0 && done < ideas {
            b.ent("Checkpoint", x, b.floor, 1, 1, &[]);
            x += 3;
        }
    }
    let f = b.floor;
    x += v as i32 + 2;
    // Big enough to fly? Now and then the level ends on a launch pad, as
    // Ten_Friends does.
    let launch = !rays && n >= 20 && v >= 10 && coin(rng);
    if launch {
        b.ent("LaunchPad", x, f, 2, 1, &[]);
    } else {
        // The flag, with two spare blocks past it for anyone who is short.
        b.ent("Exit", x, f, 1, 2, &[("Number", json!(v))]);
        b.ent("Block", x + 4, f, 1, 1, &[("Value", json!(1))]);
        b.ent("Block", x + 6, f, 1, 1, &[("Value", json!(1))]);
    }
    let width = x + 10;
    b.lay_ground(width);

    let first_ray = plan.beats.iter().find_map(|(b, _)| match b {
        Beat::RayChasm { k, .. } | Beat::MiniRay { k, .. } => Some(*k),
        _ => None,
    });
    let hint = match first_ray {
        Some(k) if rays => format!(
            "Make {v}! Ride the rays: {} {k}-ray carries {k}, {}, {}, {}...",
            if k == 8 { "an" } else { "a" },
            2 * k,
            3 * k,
            4 * k
        ),
        _ if launch => format!("Make {v} and blast off! {}", plan.newest.tip()),
        _ => format!("Make {v}! {}", plan.newest.tip()),
    };
    LevelData {
        name: name(n),
        hint,
        kind: if rays {
            LevelKind::Rays
        } else {
            LevelKind::Land
        },
        world: WORLD,
        goal: v,
        fixed_camera: false,
        grid: b.grid(width),
        entities: b.entities,
    }
}

// ------------------------------------------------------------------- rays

/// Which rays a level uses: 2s and 3s at first, up to 8s later.
fn ray_ks(n: u32) -> std::ops::RangeInclusive<u32> {
    if n < 10 {
        2..=3
    } else if n < 20 {
        2..=5
    } else {
        2..=8
    }
}

/// A ray crossing on a rays level: up a tower or over a chasm, taking turns.
/// The ray is a different one from the last, and when your number won't
/// share out over it, there are blocks to collect first, or some to leave
/// behind (which is the puzzle: what does the ray want?).
fn ray_beat(
    n: u32,
    cap: u32,
    v: &mut u32,
    last_k: &mut u32,
    tower: &mut bool,
    beats: &mut Vec<(Beat, u32)>,
    rng: &mut XorShift,
) {
    // (change to v, k): a change of 0 is a ray you can ride already.
    let options = |avoid: u32| -> Vec<(i32, u32)> {
        (-3..=3)
            .map(|d| (d, *v as i32 + d))
            .filter(|&(_, w)| w >= 2 && w <= cap as i32)
            .flat_map(|(d, w)| {
                ray_ks(n)
                    .filter(move |k| *k != avoid && (w as u32).is_multiple_of(*k))
                    // Blocks left behind mustn't fit the ray, or they'd
                    // follow you onto it.
                    .filter(move |k| d >= 0 || !((-d) as u32).is_multiple_of(*k))
                    .map(move |k| (d, k))
            })
            .collect()
    };
    let mut opts = options(*last_k);
    if opts.is_empty() {
        opts = options(0);
    }
    let Some(&(d, k)) = opts.get(rng.range(0, opts.len().max(1) as u32 - 1) as usize) else {
        return;
    };
    let mut leave = 0;
    if d > 0 {
        *v += d as u32;
        beats.push((Beat::Blocks(pickups(rng, d as u32)), *v));
    } else {
        leave = (-d) as u32;
    }
    let w = *v - leave;
    let beat = if *tower {
        Beat::MiniRay { k, h: 13, leave }
    } else {
        let gap = range_i(rng, 14, (16 + n as i32 / 4).min(24));
        let on_ray = n >= 15 && w + k <= cap && coin(rng);
        Beat::RayChasm {
            k,
            gap,
            leave,
            on_ray,
        }
    };
    *v = match beat {
        Beat::RayChasm { on_ray: true, .. } => w + k,
        _ => w,
    };
    beats.push((beat, *v));
    *last_k = k;
    *tower = !*tower;
}

// ----------------------------------------------------------------- rocket

/// A rocket level, as in Blast_Off and Planets: make 10 on the ground, blast
/// off, and visit each planet as exactly its number, collecting blocks on
/// the way up (or dropping one with SPLIT) past asteroids.
fn rocket(n: u32, rng: &mut XorShift) -> LevelData {
    let width = 44;
    let planets = 2 + (n >= 15) as i32 + (n >= 35) as i32;
    let size = if n >= 15 { 5 } else { 4 };
    let most = (20 + n / 5).min(30);
    let band = 14;
    let first = 16;
    let height = first + band * (planets - 1) + size + 8;
    let mut b = Builder::new(height);
    b.fill(0, 0, width - 1, 1, Tile::Solid);

    let mut v;
    if n >= 20 && coin(rng) {
        v = rng.range(10, 12);
        b.ent("Start", 6, 2, 1, 1, &[("Value", json!(v))]);
        b.ent("LaunchPad", 6, 2, 2, 1, &[]);
    } else {
        v = rng.range(6, 9);
        b.ent("Start", 3, 2, 1, 1, &[("Value", json!(v))]);
        let gather = 10 - v + rng.range(0, 1);
        let mut x = 9;
        for value in pickups(rng, gather) {
            if coin(rng) {
                b.fill(x - 1, 2, x + 1, 2, Tile::Solid);
                b.ent("Block", x, 3, 1, 1, &[("Value", json!(value))]);
            } else {
                b.ent("Block", x, 2, 1, 1, &[("Value", json!(value))]);
            }
            x += 5;
        }
        v += gather;
        b.ent("LaunchPad", 24, 2, 2, 1, &[]);
    }

    let asteroids = match n {
        0..10 => 0,
        10..20 => 1,
        20..30 => 2,
        _ => 3,
    };
    let mut fire = n >= 18 && coin(rng);
    let mut left = coin(rng);
    let spots = [7, 12, 31, 36];
    let mut numbers = Vec::new();
    for i in 0..planets {
        let py = first + band * i;
        // On the way up to it: blocks to collect, or one to drop.
        let drop = i > 0 && n >= 15 && v >= 13 && (v + 1 > most || rng.range(0, 3) == 0);
        if drop {
            v -= rng.range(1, (v - 11).min(2));
        } else {
            let d = rng.range(1, (most - v).clamp(1, 4));
            let mut free = spots.to_vec();
            for value in pickups(rng, d) {
                let x = free.remove(rng.range(0, free.len() as u32 - 1) as usize);
                b.ent("Block", x, py - 3, 1, 1, &[("Value", json!(value))]);
            }
            v += d;
        }
        numbers.push(v);
        let px = if left {
            range_i(rng, 3, 6)
        } else {
            width - size - range_i(rng, 3, 6)
        };
        b.ent("Planet", px, py, size, size, &[("Number", json!(v))]);
        // A spare by each planet, for when an asteroid knocks one off. It sits
        // on the side by the wall, away from where the rocket comes in.
        let sx = if left { px - 2 } else { px + size + 1 };
        b.ent("Block", sx, py + size / 2, 1, 1, &[("Value", json!(1))]);
        left = !left;

        // Between this planet and the next: an asteroid or a fire bar.
        if i + 1 < planets {
            let ay = py + size + 2;
            if i < asteroids {
                let dx = range_i(rng, 5, 9) as f32 * if coin(rng) { 1.0 } else { -1.0 };
                let speed = (1.5 + n as f32 / 40.0).min(3.0);
                b.ent(
                    "Asteroid",
                    21,
                    ay,
                    2,
                    2,
                    &[
                        ("DX", json!(dx)),
                        ("DY", json!(0.0)),
                        ("Speed", json!(speed)),
                    ],
                );
            } else if fire {
                fire = false;
                b.fill(22, ay + 1, 22, ay + 1, Tile::Solid);
                b.ent(
                    "FireBar",
                    22,
                    ay + 1,
                    1,
                    1,
                    &[("Length", json!(3)), ("Speed", json!(60.0))],
                );
            }
        }
    }
    let list: Vec<String> = numbers.iter().map(|k| k.to_string()).collect();
    LevelData {
        name: name(n),
        hint: format!(
            "Make 10 and blast off! Visit planets {} as exactly their number.",
            list.join(", ")
        ),
        kind: LevelKind::Rocket,
        world: WORLD,
        goal: 0,
        fixed_camera: false,
        grid: b.grid(width),
        entities: b.entities,
    }
}

// ------------------------------------------------------- stairs and races

/// A staircase level, as in Stair_Builder: build steps 1, 2, 3... and the
/// staircase is a triangle number. Each round puts out blocks that make you
/// the next step, among a little new scenery.
fn stairs(n: u32, rng: &mut XorShift) -> LevelData {
    let most = (3 + n / 8).min(10);
    let steps = rng.range(most.saturating_sub(2).max(3), most);
    let (width, height) = (34, 18);
    let mut b = Builder::new(height);
    b.fills = vec![
        (0, 0, width - 1, 1, Tile::Solid),
        (0, 2, 0, height - 1, Tile::Solid),
        (width - 1, 2, width - 1, height - 1, Tile::Solid),
    ];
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
    let mut b = Builder::new(14);
    b.fills = vec![
        (0, 0, width - 1, 0, Tile::Solid),
        (0, 6, width - 1, 6, Tile::Solid),
    ];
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
    use crate::piece::shape::{Shape, ray_shape};

    fn is_land(n: u32) -> bool {
        kind_of(n) == TrailKind::Land
    }

    #[test]
    fn same_number_same_level() {
        // `levels_match_golden` checks that levels don't change across builds.
        let text = crate::level::tests::dump;
        for n in [1, 2, 7, 33, 250] {
            assert_eq!(
                text(&generate(n)),
                text(&generate(n)),
                "Trail {n} changed between builds"
            );
        }
        assert_ne!(
            format!("{:?}", generate(4).grid),
            format!("{:?}", generate(6).grid)
        );
    }

    #[test]
    fn every_level_is_playable() {
        for n in 1..=500 {
            let l = generate(n);
            crate::level::tests::assert_playable(&l);
            assert_eq!(l.name, format!("Trail {n}"));
            assert_eq!(l.world, WORLD);
            match kind_of(n) {
                TrailKind::Land => {
                    assert_eq!(l.kind, LevelKind::Land);
                    assert!(
                        (1..=cap(n)).contains(&l.goal),
                        "{}: goal {}",
                        l.name,
                        l.goal
                    );
                    match l.first("Exit") {
                        Some(exit) => assert_eq!(exit.int("Number", 0) as u32, l.goal),
                        None => assert!(l.first("LaunchPad").is_some(), "{}", l.name),
                    }
                }
                TrailKind::Rays => {
                    assert_eq!(l.kind, LevelKind::Rays);
                    assert!(l.entities.iter().filter(|e| e.kind == "Ray").count() >= 2);
                    let exit = l.first("Exit").unwrap();
                    assert_eq!(exit.int("Number", 0) as u32, l.goal);
                }
                TrailKind::Rocket => {
                    assert_eq!(l.kind, LevelKind::Rocket);
                    assert!(l.first("LaunchPad").is_some());
                }
                TrailKind::Race => assert_eq!(l.kind, LevelKind::Race),
                TrailKind::Stairs => assert!(l.first("Stairs").is_some()),
            }
        }
    }

    #[test]
    fn schedule_mixes_kinds() {
        let kinds: Vec<TrailKind> = (1..=600).map(kind_of).collect();
        for (i, w) in kinds.windows(2).enumerate() {
            if i >= 1 {
                assert_ne!(
                    w[0],
                    w[1],
                    "Trail {} and {} are both {:?}",
                    i + 1,
                    i + 2,
                    w[0]
                );
            }
        }
        assert_eq!(kind_of(3), TrailKind::Rays);
        assert_eq!(kind_of(7), TrailKind::Rocket);
        for block in 0..40 {
            let n0 = 3 + block * BLOCK;
            let of = |k| (n0..n0 + BLOCK).filter(|n| kind_of(*n) == k).count();
            assert_eq!(of(TrailKind::Land), 5);
            assert_eq!(of(TrailKind::Rays), 3);
            assert_eq!(of(TrailKind::Rocket), 2);
            assert_eq!(of(TrailKind::Race), 1);
            assert_eq!(of(TrailKind::Stairs), 1);
        }
        // land_index counts land levels.
        let mut lands = 0;
        for n in 1..=600 {
            lands += is_land(n) as u32;
            assert_eq!(land_index(n), lands, "Trail {n}");
        }
    }

    #[test]
    fn plans_stay_in_range() {
        for n in (1..=500).filter(|n| is_land(*n) || kind_of(*n) == TrailKind::Rays) {
            let rays = kind_of(n) == TrailKind::Rays;
            let p = plan(n, rays, &mut XorShift::new(seed(n)));
            let mut v = p.start;
            for (beat, after) in &p.beats {
                // Doors only take what you have, or less after a split.
                if let Beat::Door(rule) = beat {
                    assert!(
                        shapes_for(*after).iter().any(|s| rule.admits(*s)),
                        "Trail {n}: {rule:?} refuses {after}"
                    );
                    assert!(*after <= v, "Trail {n}: a door can't make you bigger");
                }
                match beat {
                    Beat::TallReach { h, gain } => {
                        // Only 1 x v reaches it: other shapes' jumps fall
                        // short, and it's within 1 x v's.
                        let others = shapes_for(v)
                            .iter()
                            .filter(|s| s.cols > 1)
                            .map(|s| s.rows)
                            .max()
                            .unwrap_or(1);
                        assert!(
                            *h as u32 >= others + 4 && *h as u32 <= v + 1,
                            "Trail {n}: {beat:?} as {v}"
                        );
                        assert_eq!(v + gain, *after);
                    }
                    Beat::Window { h } => {
                        assert!((*h as u32) < default_shape(v).rows);
                        assert!(shapes_for(v).iter().any(|s| s.rows as i32 <= *h));
                    }
                    Beat::MiniRay { k, leave, .. } => {
                        assert!(ray_shape(*k, true, v - leave).is_some(), "Trail {n}");
                        assert_eq!(v - leave, *after);
                    }
                    Beat::RayChasm {
                        k,
                        gap,
                        leave,
                        on_ray,
                    } => {
                        // You can ride it as you are after leaving some,
                        // and still after taking the block on it.
                        assert!(ray_shape(*k, false, v - leave).is_some(), "Trail {n}");
                        assert!(*gap >= 14);
                        assert_eq!(v - leave + if *on_ray { k } else { &0 }, *after);
                        assert!(ray_shape(*k, false, *after).is_some());
                    }
                    Beat::Crawl { k } => assert!(v >= k + 2),
                    Beat::PlateGate { w } => assert_eq!(v - w, *after),
                    Beat::Bundle { each, count } => {
                        assert_eq!(v + each * count, *after, "Trail {n}");
                        assert!(*count >= 2, "Trail {n}");
                    }
                    Beat::CopyPad { k } => assert_eq!(v * k, *after, "Trail {n}"),
                    Beat::Door(DoorRule::Array { cols, rows }) => {
                        assert_eq!(cols * rows, *after, "Trail {n}");
                        assert_ne!(default_shape(*after), Shape::new(*cols, *rows));
                    }
                    Beat::Door(DoorRule::Square) => {
                        assert!(square_root(*after).is_some_and(|r| r >= 2), "Trail {n}")
                    }
                    Beat::TwoPlates { a, b } => assert_eq!(v - a - b, *after),
                    _ => {}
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
    fn land_has_variety() {
        let mut seen = [0u32; UNLOCKS.len()];
        let mut lands = 0;
        for n in (1..=300).filter(|n| is_land(*n)) {
            let p = plan(n, false, &mut XorShift::new(seed(n)));
            for w in p.ideas.windows(2) {
                assert_ne!(w[0], w[1], "Trail {n}: {:?} twice running", w[0]);
            }
            for idea in &p.ideas {
                if idea.once() {
                    let times = p.ideas.iter().filter(|i| *i == idea).count();
                    assert_eq!(times, 1, "Trail {n}: {idea:?} {times} times");
                }
            }
            let puzzles = p.ideas.iter().filter(|i| i.is_puzzle()).count();
            let need = if n >= 14 {
                2
            } else if n >= 6 {
                1
            } else {
                0
            };
            assert!(
                puzzles >= need,
                "Trail {n}: {puzzles} puzzles in {:?}",
                p.ideas
            );
            if n >= 10 {
                let mut kinds = p.ideas.clone();
                kinds.sort();
                kinds.dedup();
                assert!(kinds.len() >= 3, "Trail {n}: {:?}", p.ideas);
            }
            if land_index(n) > 20 {
                lands += 1;
                for (i, (idea, _)) in UNLOCKS.iter().enumerate() {
                    seen[i] += p.ideas.contains(idea) as u32;
                }
            }
        }
        // Once everything is unlocked, no single puzzle crowds out the
        // rest (StepWall used to be in nearly every level).
        let share: Vec<_> = UNLOCKS
            .iter()
            .zip(&seen)
            .map(|((idea, _), s)| (*idea, s * 100 / lands))
            .collect();
        println!("{share:?}");
        for (idea, pct) in share {
            if idea.is_puzzle() {
                assert!(pct <= 40, "{idea:?} in {pct}% of land levels");
            }
        }
    }

    #[test]
    fn new_ideas_turn_up() {
        // Each land level brings in its idea, and its hint is about it.
        for (idea, from) in UNLOCKS.iter().skip(2) {
            let n = (1..)
                .find(|n| is_land(*n) && land_index(*n) == *from)
                .unwrap();
            let p = plan(n, false, &mut XorShift::new(seed(n)));
            assert!(
                p.ideas.contains(idea),
                "Trail {n} lacks {idea:?}: {:?}",
                p.ideas
            );
            assert_eq!(p.newest, *idea, "Trail {n}");
        }
    }

    #[test]
    fn rays_levels_have_ground_too() {
        for n in (1..=500).filter(|n| kind_of(*n) == TrailKind::Rays) {
            let p = plan(n, true, &mut XorShift::new(seed(n)));
            let rays: Vec<u32> = p
                .beats
                .iter()
                .filter_map(|(b, _)| match b {
                    Beat::RayChasm { k, .. } | Beat::MiniRay { k, .. } => Some(*k),
                    _ => None,
                })
                .collect();
            assert!(rays.len() >= 2, "Trail {n}: {} rays", rays.len());
            assert!(rays.iter().all(|k| ray_ks(n).contains(k)));
            // Ground beats and puzzles between the rays, as on land.
            assert!(p.ideas.len() >= 3, "Trail {n}: {:?}", p.ideas);
            let puzzles = p.ideas.iter().filter(|i| i.is_puzzle()).count();
            assert!(puzzles >= (n >= 6) as usize, "Trail {n}: {:?}", p.ideas);
            // Not the same ray twice running, when the level has others.
            if n >= 10 {
                assert!(rays.windows(2).all(|w| w[0] != w[1]), "Trail {n}: {rays:?}");
            }
            // Each ray stands on the ground. An up ray's top meets the
            // tower beside it, and a sideways ray reaches the far side.
            let l = generate(n);
            for r in l.entities.iter().filter(|e| e.kind == "Ray") {
                let (x, y) = (r.tile.x, r.tile.y);
                assert_eq!(
                    l.grid.get(x, y - 1),
                    Tile::Solid,
                    "Trail {n}: ray in the air"
                );
                if r.string("Dir") == "Up" {
                    let (tx, ty) = (x + r.size.x, y + r.size.y - 1);
                    assert_eq!(
                        l.grid.get(tx, ty),
                        Tile::Solid,
                        "Trail {n}: no ledge at the top"
                    );
                    assert_eq!(l.grid.get(tx, ty + 1), Tile::Empty);
                } else {
                    let end = x + r.size.x;
                    assert_eq!(
                        l.grid.get(end, y - 1),
                        Tile::Solid,
                        "Trail {n}: no far side"
                    );
                    assert_eq!(l.grid.get(end - 2, 0), Tile::Empty, "Trail {n}: no chasm");
                }
            }
        }
    }

    #[test]
    fn rocket_route_reachable() {
        for n in (1..=500).filter(|n| kind_of(*n) == TrailKind::Rocket) {
            let l = generate(n);
            let planets: Vec<_> = l.entities.iter().filter(|e| e.kind == "Planet").collect();
            assert!(planets.len() >= 2);
            let rect =
                |e: &EntityData| (e.tile.x, e.tile.y, e.tile.x + e.size.x, e.tile.y + e.size.y);
            for p in &planets {
                assert!(p.int("Number", 0) >= 11, "Trail {n}");
                assert!(p.int("Number", 0) <= 30, "Trail {n}");
            }
            // Each asteroid's whole path misses planets, blocks and the pad.
            for a in l.entities.iter().filter(|e| e.kind == "Asteroid") {
                let dx = a.float("DX", 0.0).abs() as i32 + 1;
                let (x0, y0, x1, y1) = rect(a);
                let path = (x0 - dx, y0 - 1, x1 + dx, y1 + 1);
                for e in l
                    .entities
                    .iter()
                    .filter(|e| matches!(e.kind.as_str(), "Planet" | "Block" | "LaunchPad"))
                {
                    let (ex0, ey0, ex1, ey1) = rect(e);
                    let hit = ex0 < path.2 && ex1 > path.0 && ey0 < path.3 && ey1 > path.1;
                    assert!(!hit, "Trail {n}: asteroid crosses a {}", e.kind);
                }
            }
            // You can reach 10 on the ground.
            let start = l.first("Start").unwrap().value();
            let ground: u32 = l
                .entities
                .iter()
                .filter(|e| e.kind == "Block" && e.tile.y <= 3)
                .map(|e| e.value())
                .sum();
            assert!(
                start + ground >= 10,
                "Trail {n}: only {} on the ground",
                start + ground
            );
        }
    }

    #[test]
    fn staircases_make_triangle_numbers() {
        for n in (3..300).filter(|n| kind_of(*n) == TrailKind::Stairs) {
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
        assert_eq!(cap(38), 24);
        assert!(cap(60) > 24);
        assert_eq!(cap(10_000), 50);
        let n = (10_000..).find(|n| is_land(*n)).unwrap();
        assert!(generate(n).goal <= 50);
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
            println!(
                "== {} {:?} (goal {}) {}",
                l.name,
                kind_of(n),
                l.goal,
                l.hint
            );
            match kind_of(n) {
                TrailKind::Land => {
                    let p = plan(n, false, &mut XorShift::new(seed(n)));
                    println!("start {}: {:?}", p.start, p.beats);
                }
                TrailKind::Rays => {
                    let p = plan(n, true, &mut XorShift::new(seed(n)));
                    println!("start {}: {:?}", p.start, p.beats);
                }
                _ => {}
            }
            for y in (0..l.grid.height).rev() {
                let row: String = (0..l.grid.width)
                    .map(|x| {
                        let e = l.entities.iter().rev().find(|e| {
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
                                "CopyPad" => 'X',
                                "Gate" => 'G',
                                "FireBar" => 'F',
                                "Octonaughty" => '8',
                                "Stairs" => 's',
                                "Scenery" => '+',
                                "Ray" => 'r',
                                "Planet" => 'P',
                                "LaunchPad" => '_',
                                "Asteroid" => 'a',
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
