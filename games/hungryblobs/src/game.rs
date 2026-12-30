//! The rules, free of Bevy's systems so tests can play a whole level: rub
//! sand, roll, eat, win, and notice when the player may be stuck.

use bevy::prelude::*;

use crate::level::{BOULDER_R, Level};
use crate::physics::{self, Body, FULL_R, HUNGRY_R};
use crate::sand::{Ground, WORLD, capsule};

/// Half the width of a rubbed tunnel: roomy for the blob even
/// when it's full, so it can't jam.
pub const RUB_R: f32 = 36.0;
/// How far past the finger a touch at an edge digs. (A drag digs `RUB_R`.)
pub const NIBBLE: f32 = 14.0;
/// How far a finger goes before it's dragging, not just touching.
const DRAG: f32 = 40.0;
pub const CRITTER_R: f32 = 24.0;
/// A blob this big smashes cracked rock.
const STRONG_R: f32 = 27.5;
/// How much sand can be between something and the cracked rock it's on. A
/// thin layer hardly shows, and a boulder presses through a thicker one.
const THROUGH: f32 = 7.0;
const THROUGH_HEAVY: f32 = 14.0;
/// Ticks a boulder stays awake after it's rubbed or moves.
const AWAKE: u32 = 70;

/// Ticks the blob must be still before it counts as settled.
const SETTLED: u32 = 60;
/// Moving less than this far doesn't count as going anywhere.
const NEAR: f32 = 10.0;
/// Ticks with nothing happening before the restart button calls out.
const IDLE: u32 = 8 * 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Playing,
    Complete,
}

/// Something that happened, to show and sound.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// Sand was rubbed away here.
    Rub(Vec2),
    /// The player rubbed rock, which can't be done.
    Knock(Vec2),
    /// A trampoline flung something.
    Boing(usize),
    /// The player rubbed a trampoline: it jiggles.
    Jiggle(usize),
    /// The blob is now big enough to smash the cracked rock.
    Strong,
    /// Too small: the cracked rock at this place held.
    Bump(Vec2),
    Smash(usize),
    /// A sleepy boulder was woken by rubbing it, or by falling.
    Wake(usize),
    /// Ate a critter here; how many that makes.
    Eat(Vec2, usize),
    Win,
}

/// A finger's movement.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stroke {
    /// Where the finger touched down, until it has gone `DRAG` from there.
    /// Before that it's only touching or scribbling; after, it's dragging.
    touch: Option<Vec2>,
    from: Vec2,
    pub to: Vec2,
}

impl Stroke {
    /// A finger touching down.
    pub fn start(at: Vec2) -> Self {
        Self {
            touch: Some(at),
            from: at,
            to: at,
        }
    }

    /// The same finger's next movement.
    pub fn on_to(self, to: Vec2) -> Self {
        Self {
            touch: self.touch.filter(|t| t.distance(self.to) <= DRAG),
            from: self.to,
            to,
        }
    }
}

pub struct Boulder {
    pub body: Body,
    pub last_pos: Vec2,
    /// Ticks until it dozes off again.
    awake: u32,
    /// Where it last settled.
    rest: Vec2,
}

impl Boulder {
    fn at(pos: Vec2) -> Self {
        Self {
            body: Body::boulder(pos, BOULDER_R),
            last_pos: pos,
            awake: 0,
            rest: pos,
        }
    }

    pub fn is_awake(&self) -> bool {
        self.awake > 0
    }

    /// Says whether it was asleep.
    fn wake(&mut self) -> bool {
        std::mem::replace(&mut self.awake, AWAKE) == 0
    }
}

#[derive(Resource)]
pub struct Game {
    pub level: &'static Level,
    pub ground: Ground,
    pub blob: Body,
    /// Where the blob was a tick ago, to draw it in between.
    pub last_pos: Vec2,
    pub boulders: Vec<Boulder>,
    pub eaten: Vec<bool>,
    pub phase: Phase,
    /// The player has rubbed some sand, so knows how.
    pub dug: bool,
    /// Where the blob last got to, and how long it has stayed near there.
    /// Not its speed: wedged against a rock, it jitters on the spot.
    rest: Vec2,
    still: u32,
    idle: u32,
    /// Flung since the last rub or bite: moving isn't progress any more, as
    /// the blob might bounce for ever.
    flung: bool,
    /// Up against cracked rock already, so it has said no.
    bumping: bool,
}

impl Game {
    pub fn new(level: &'static Level) -> Self {
        Self {
            level,
            ground: level.ground(),
            blob: Body::at(level.start),
            last_pos: level.start,
            boulders: level.boulders.iter().map(|&p| Boulder::at(p)).collect(),
            eaten: vec![false; level.critters.len()],
            phase: Phase::Playing,
            dug: false,
            rest: level.start,
            still: 0,
            idle: 0,
            flung: false,
            bumping: false,
        }
    }

    pub fn count_eaten(&self) -> usize {
        self.eaten.iter().filter(|e| **e).count()
    }

    /// The critters still to eat.
    pub fn left(&self) -> impl Iterator<Item = Vec2> {
        self.level
            .critters
            .iter()
            .zip(&self.eaten)
            .filter(|(_, eaten)| !**eaten)
            .map(|(c, _)| *c)
    }

    /// Big enough to smash cracked rock.
    pub fn is_strong(&self) -> bool {
        self.blob.grow_to > STRONG_R
    }

    /// Time to point out the restart button: the blob has settled below a
    /// critter with nothing to throw it back up, or nothing has happened for
    /// a while.
    pub fn stuck(&self) -> bool {
        let y = self.blob.pos.y;
        let reach = y + self.blob.r + CRITTER_R;
        let lift = self.level.trampolines.iter().any(|t| t.at.y < y);
        self.phase == Phase::Playing
            && self.dug
            && (self.idle > IDLE
                || (self.still > SETTLED && !lift && self.left().any(|c| c.y > reach)))
    }

    /// Move on by one tick.
    pub fn tick(&mut self, strokes: &[Stroke]) -> Vec<Event> {
        let mut events = Vec::new();
        self.idle += 1;
        for stroke in strokes {
            self.rub(stroke, &mut events);
        }
        self.roll(&mut events);
        self.smash(&mut events);
        self.eat(&mut events);
        events
    }

    fn progress(&mut self) {
        self.idle = 0;
        self.flung = false;
    }

    /// Clear sand along a stroke, always wide enough for the blob. A drag digs
    /// a tunnel all the way from where the finger touched down. A touch or a
    /// scribble at an edge only takes a sliver, as the cleared circle leans
    /// into the open: a whole one would leave a pit for the blob to fall in.
    fn dig(&mut self, stroke: &Stroke) -> f32 {
        let &Stroke { touch, from, to } = stroke;
        match touch {
            None => self.ground.dig(from, to, RUB_R),
            Some(t) if t.distance(to) > DRAG => {
                self.ground.dig(t, from, RUB_R) + self.ground.dig(from, to, RUB_R)
            }
            Some(_) => {
                let lean = RUB_R - NIBBLE;
                let a = self.ground.gentlest(from, RUB_R, lean);
                let b = self.ground.gentlest(to, RUB_R, lean);
                self.ground.dig(a, b, RUB_R)
            }
        }
    }

    fn rub(&mut self, stroke: &Stroke, events: &mut Vec<Event>) {
        let b = stroke.to;
        if self.dig(stroke) > 0.5 {
            self.dug = true;
            self.progress();
            events.push(Event::Rub(b));
        }
        if self.ground.is_rock(b.clamp(Vec2::ZERO, WORLD)) {
            events.push(Event::Knock(b));
        }
        for (i, boulder) in self.boulders.iter_mut().enumerate() {
            if boulder.body.pos.distance(b) < boulder.body.r && boulder.wake() {
                events.push(Event::Wake(i));
            }
        }
        for (i, t) in self.level.trampolines.iter().enumerate() {
            let (from, to, r) = t.cap();
            if capsule(b, from, to, r) < 8.0 {
                events.push(Event::Jiggle(i));
            }
        }
    }

    fn roll(&mut self, events: &mut Vec<Event>) {
        self.last_pos = self.blob.pos;
        let mut bodies = vec![self.blob];
        for b in &mut self.boulders {
            b.last_pos = b.body.pos;
            bodies.push(b.body);
        }
        for i in physics::step(&mut bodies, &self.ground, self.level.trampolines) {
            self.flung = true;
            events.push(Event::Boing(i));
        }
        self.blob = bodies[0];
        for (i, b) in self.boulders.iter_mut().enumerate() {
            b.body = bodies[i + 1];
            b.awake = b.awake.saturating_sub(1);
            if b.body.pos.distance(b.rest) > NEAR {
                b.rest = b.body.pos;
                if b.wake() {
                    events.push(Event::Wake(i));
                }
            }
        }

        self.still += 1;
        if self.blob.pos.distance(self.rest) > NEAR {
            self.rest = self.blob.pos;
            self.still = 0;
            if !self.flung {
                self.idle = 0;
            }
        }
    }

    fn smash(&mut self, events: &mut Vec<Event>) {
        let mut bump = false;
        for i in 0..self.ground.cracked.len() {
            let (rock, whole) = self.ground.cracked[i];
            if !whole {
                continue;
            }
            // Just before it lands, so it bursts through without losing speed.
            let soon = |b: &Body| b.vel.length() / physics::TICKS;
            let blob = self.blob.touches(rock, THROUGH + soon(&self.blob));
            // Landing on the blob squashes it against the rock.
            let boulder = self.boulders.iter().any(|b| {
                let gap = b.body.pos.distance(self.blob.pos) - b.body.r - self.blob.r;
                b.body.touches(rock, THROUGH_HEAVY + soon(&b.body)) || (blob && gap < 2.0)
            });
            if (blob && self.is_strong()) || boulder {
                self.ground.smash(i);
                self.progress();
                events.push(Event::Smash(i));
            } else if blob {
                bump = true;
                if !self.bumping {
                    events.push(Event::Bump(self.blob.pos - Vec2::Y * self.blob.r));
                }
            }
        }
        self.bumping = bump;
    }

    fn eat(&mut self, events: &mut Vec<Event>) {
        for (i, &c) in self.level.critters.iter().enumerate() {
            if !self.eaten[i] && c.distance(self.blob.pos) < self.blob.r + CRITTER_R {
                self.eaten[i] = true;
                self.progress();
                let was_strong = self.is_strong();
                let n = self.count_eaten();
                let share = n as f32 / self.eaten.len() as f32;
                self.blob.grow_to = HUNGRY_R + (FULL_R - HUNGRY_R) * share;
                events.push(Event::Eat(c, n));
                if !was_strong && self.is_strong() && self.ground.cracked.iter().any(|c| c.1) {
                    events.push(Event::Strong);
                }
            }
        }
        if self.phase == Phase::Playing && self.eaten.iter().all(|e| *e) {
            self.phase = Phase::Complete;
            events.push(Event::Win);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::LEVELS;

    use std::sync::LazyLock;

    fn level(name: &str) -> &'static Level {
        LEVELS.iter().find(|l| l.name == name).unwrap()
    }

    static FIRST: LazyLock<&Level> = LazyLock::new(|| level("First Roll"));
    static BOING: LazyLock<&Level> = LazyLock::new(|| level("Boing"));
    static SMASH: LazyLock<&Level> = LazyLock::new(|| level("Smash"));
    static SLEEPY: LazyLock<&Level> = LazyLock::new(|| level("Sleepy"));

    fn wait(game: &mut Game, ticks: u32) {
        for _ in 0..ticks {
            game.tick(&[]);
        }
    }

    /// One tick, with whole drags done in it.
    fn rub(game: &mut Game, drags: &[(Vec2, Vec2)]) -> Vec<Event> {
        let strokes: Vec<_> = drags
            .iter()
            .map(|&(a, b)| Stroke {
                to: b,
                ..Stroke::start(a)
            })
            .collect();
        game.tick(&strokes)
    }

    #[test]
    fn nothing_happens_without_rubbing() {
        for level in &LEVELS {
            let mut g = Game::new(level);
            for _ in 0..1200 {
                assert_eq!(g.tick(&[]), [], "{}", level.name);
            }
            assert!(g.blob.pos.distance(level.start) < 25.0, "{}", level.name);
            // The hint is still showing, so the restart button stays quiet.
            assert!(!g.stuck());
        }
    }

    /// Everything that happens while waiting.
    fn watch(game: &mut Game, ticks: u32) -> Vec<Event> {
        (0..ticks).flat_map(|_| game.tick(&[])).collect()
    }

    #[test]
    fn the_trampoline_throws_the_blob_up_to_the_ledge() {
        // Dug a bit off centre each way, as a child would.
        for x in [-15.0, 0.0, 15.0] {
            let mut g = Game::new(*BOING);
            let down = Vec2::new(135.0 + x, 160.0);
            rub(&mut g, &[(Vec2::new(120.0 + x, 390.0), down)]);
            let events = watch(&mut g, 420);
            assert!(events.contains(&Event::Boing(0)), "{x} {:?}", g.blob);
            assert_eq!(g.eaten, [true, true, false], "{x} {:?}", g.blob);
            assert!(g.blob.pos.x > 480.0, "{x} {:?}", g.blob);
            assert!(!g.stuck());
        }
    }

    #[test]
    fn a_blob_that_bounces_for_ever_ends_up_stuck() {
        static UP: Level = Level {
            trampolines: &[physics::Trampoline {
                at: Vec2::new(480.0, 90.0),
                launch: Vec2::new(0.0, 500.0),
            }],
            start: Vec2::new(480.0, 200.0),
            critters: &[Vec2::new(480.0, 540.0)],
            caves: &[(Vec2::new(480.0, 100.0), Vec2::new(480.0, 300.0), 50.0)],
            ..FIRST_LEVEL
        };
        const FIRST_LEVEL: Level = Level {
            name: "",
            start: Vec2::ZERO,
            critters: &[],
            rocks: &[],
            cracked: &[],
            trampolines: &[],
            boulders: &[],
            caves: &[],
            hint: (Vec2::ZERO, Vec2::ZERO),
        };
        let mut g = Game::new(&UP);
        let p = Vec2::new(800.0, 400.0);
        rub(&mut g, &[(p, p)]);
        wait(&mut g, 120);
        assert!(!g.stuck());
        wait(&mut g, 600);
        assert!(g.stuck());
    }

    #[test]
    fn only_a_big_blob_smashes_cracked_rock() {
        let (a, b, _) = SMASH.cracked[0];
        let middle = (a + b) / 2.0;
        // Straight down, still hungry: it holds, and says so once.
        let mut g = Game::new(*SMASH);
        rub(&mut g, &[(SMASH.start, middle + Vec2::Y * 50.0)]);
        let events = watch(&mut g, 300);
        let bumps = events.iter().filter(|e| matches!(e, Event::Bump(_)));
        assert!((1..4).contains(&bumps.count()), "{events:?}");
        assert!(!events.contains(&Event::Smash(0)));
        assert!(g.stuck());
        // Both critters first, one rub at a time.
        let mut g = Game::new(*SMASH);
        let c = SMASH.critters;
        let mut events = Vec::new();
        for drag in [
            (SMASH.start, c[0]),
            (c[0], c[1]),
            (c[1], middle + Vec2::Y * 50.0),
        ] {
            rub(&mut g, &[drag]);
            events.extend(watch(&mut g, 200));
        }
        assert!(events.contains(&Event::Strong), "{:?}", g.blob);
        assert!(events.contains(&Event::Smash(0)), "{:?}", g.blob);
    }

    #[test]
    fn a_falling_boulder_smashes_cracked_rock() {
        let mut g = Game::new(*SMASH);
        g.boulders.push(Boulder::at(Vec2::new(480.0, 420.0)));
        rub(
            &mut g,
            &[(Vec2::new(480.0, 420.0), Vec2::new(480.0, 290.0))],
        );
        assert!(watch(&mut g, 120).contains(&Event::Smash(0)));
    }

    #[test]
    fn only_the_boulder_opens_the_floor_under_a_small_blob() {
        let to_crack = (SLEEPY.start, Vec2::new(480.0, 440.0));
        let mut g = Game::new(*SLEEPY);
        rub(&mut g, &[to_crack]);
        let events = watch(&mut g, 600);
        assert!(events.iter().any(|e| matches!(e, Event::Bump(_))));
        assert!(!events.contains(&Event::Smash(0)));
        assert!(g.blob.pos.y > 400.0, "{:?}", g.blob);
        // With the blob in the way, the boulder still gets through.
        rub(&mut g, &[SLEEPY.hint]);
        let events = watch(&mut g, 600);
        assert!(events.contains(&Event::Wake(0)));
        assert!(events.contains(&Event::Smash(0)), "{:?}", g.blob);
        assert!(g.eaten[0], "{:?}", g.blob);
        assert!(!g.boulders[0].is_awake(), "it dozes off again");
    }

    #[test]
    fn the_hint_reaches_the_first_critter() {
        let mut g = Game::new(*FIRST);
        rub(&mut g, &[FIRST.hint]);
        wait(&mut g, 240);
        assert!(g.eaten[0]);
        assert!(g.blob.r > HUNGRY_R && g.blob.r < FULL_R);
    }

    #[test]
    fn falling_below_every_critter_is_stuck_and_restart_fixes_it() {
        let mut g = Game::new(*FIRST);
        rub(&mut g, &[(FIRST.start, Vec2::new(170.0, 60.0))]);
        assert!(!g.stuck());
        wait(&mut g, 400);
        assert!(g.stuck(), "{:?}", g.blob);
        g = Game::new(g.level);
        assert!(!g.stuck() && !g.dug);
        assert_eq!(g.blob.pos, FIRST.start);
        assert_eq!(g.blob.r, HUNGRY_R);
        assert!(g.ground.solid(Vec2::new(170.0, 200.0)) > 0.9);
    }

    #[test]
    fn a_pause_part_way_calls_out_only_after_a_while() {
        let mut g = Game::new(*FIRST);
        // A rub that goes nowhere.
        rub(
            &mut g,
            &[(Vec2::new(700.0, 450.0), Vec2::new(720.0, 450.0))],
        );
        wait(&mut g, 300);
        assert!(!g.stuck());
        wait(&mut g, 300);
        assert!(g.stuck());
    }

    #[test]
    fn a_straight_swipe_is_stopped_by_the_rock_and_can_be_put_right() {
        let mut g = Game::new(*FIRST);
        let c = FIRST.critters;
        rub(&mut g, &[(FIRST.start, c[0]), (c[0], c[1]), (c[1], c[2])]);
        wait(&mut g, 300);
        assert_eq!(g.count_eaten(), 1, "{:?}", g.blob);
        // Rub down under the rock, from where the blob stopped.
        let (down, along) = (Vec2::new(390.0, 300.0), Vec2::new(500.0, 270.0));
        let at = g.blob.pos;
        rub(&mut g, &[(at, down), (down, along), (along, c[1])]);
        wait(&mut g, 600);
        assert_eq!(g.phase, Phase::Complete, "{:?}", g.blob);
        assert_eq!(g.blob.r, FULL_R);
    }

    #[test]
    fn a_wedged_blob_counts_as_stuck() {
        let mut g = Game::new(*FIRST);
        let c = FIRST.critters;
        rub(&mut g, &[(FIRST.start, c[0]), (c[0], c[1])]);
        wait(&mut g, 300 + IDLE);
        assert!(g.stuck(), "{:?}", g.blob);
    }

    #[test]
    fn touching_the_outer_rock_leaves_the_hint_up() {
        let mut g = Game::new(*FIRST);
        let p = Vec2::new(-43.0, 370.0);
        assert_eq!(rub(&mut g, &[(p, p)]), [Event::Knock(p)]);
        assert!(!g.dug);
    }

    #[test]
    fn rubbing_rock_knocks() {
        let mut g = Game::new(*FIRST);
        let rock = Vec2::new(455.0, 343.0);
        let events = rub(&mut g, &[(rock, rock)]);
        assert!(events.contains(&Event::Knock(rock)));
    }

    /// A wide cave with a flat floor at y = 300.
    static CAVE: Level = Level {
        name: "",
        start: Vec2::new(300.0, 321.0),
        critters: &[Vec2::new(900.0, 600.0)],
        rocks: &[],
        cracked: &[],
        trampolines: &[],
        boulders: &[],
        caves: &[(Vec2::new(200.0, 360.0), Vec2::new(700.0, 360.0), 60.0)],
        hint: (Vec2::ZERO, Vec2::ZERO),
    };

    /// How far below the cave's floor the ground starts at `x`.
    fn pit(g: &Game, x: f32) -> f32 {
        (0..200)
            .map(|d| d as f32)
            .find(|d| g.ground.solid(Vec2::new(x, 300.0 - d)) > 0.5)
            .unwrap()
    }

    #[test]
    fn touching_an_edge_takes_a_sliver_not_a_pit() {
        for deep in [-5.0, 0.0, 5.0, 10.0] {
            let mut g = Game::new(&CAVE);
            let at = Vec2::new(450.0, 300.0 - deep);
            rub(&mut g, &[(at, at)]);
            assert!(g.dug, "{deep}");
            let pit = pit(&g, 450.0);
            assert!((pit - deep - NIBBLE).abs() < 5.0, "{deep}: {pit}");
        }
    }

    #[test]
    fn scribbling_on_an_edge_stays_shallow() {
        let mut g = Game::new(&CAVE);
        let mut s = Stroke::start(Vec2::new(450.0, 298.0));
        for i in 0..200 {
            g.tick(&[s]);
            let a = i as f32;
            s = s.on_to(
                Vec2::new(450.0, 298.0) + Vec2::new((a * 0.5).sin() * 14.0, (a * 0.7).sin() * 4.0),
            );
        }
        assert!(pit(&g, 450.0) < 26.0, "{}", pit(&g, 450.0));
    }

    #[test]
    fn dragging_into_a_wall_digs_a_whole_tunnel() {
        let mut g = Game::new(&CAVE);
        rub(
            &mut g,
            &[(Vec2::new(450.0, 330.0), Vec2::new(450.0, 150.0))],
        );
        assert!(pit(&g, 450.0) > 150.0 + RUB_R - 4.0);
        for y in [280.0, 220.0, 160.0] {
            for x in [-1.0, 1.0] {
                let p = Vec2::new(450.0 + x * FULL_R, y);
                assert!(g.ground.solid(p) < 0.5, "{p}");
            }
        }
    }
}
