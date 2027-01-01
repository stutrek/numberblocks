//! The rules, free of Bevy's systems so tests can play a whole level: rub
//! sand, roll, eat, win, and notice when the player may be stuck.

use bevy::prelude::*;

use crate::level::{BOULDER_R, Level};
use crate::physics::{self, Body, FULL_R, HUNGRY_R};
use crate::sand::{Ground, WORLD, capsule};

/// Half the width of a rubbed tunnel: roomy for the blob even
/// when it's full, so it can't jam.
pub const RUB_R: f32 = 36.0;
/// A tunnel's floor is this much lower than the blob needs to roll along the
/// line the finger drew. Any less, and rubbing from its middle leaves a lip.
const SPARE: f32 = 4.0;
/// How far past the finger a touch at an edge digs.
pub const NIBBLE: f32 = 14.0;
/// A finger this far from something's edge is still meant to be on it.
const ABOUT: f32 = 16.0;
/// How far a finger goes before it's dragging, not just touching.
const DRAG: f32 = 40.0;
pub const CRITTER_R: f32 = 24.0;
/// A balloon this high is out in the open air.
const POP_Y: f32 = 645.0;
/// Ticks the blob floats after eating a balloon.
const FLOAT: u32 = 240;
/// A finger this far from a balloon's edge still taps it.
const TAP: f32 = 12.0;
/// A blob this big smashes cracked rock.
const STRONG_R: f32 = 27.5;
/// How much sand can be between something and the cracked rock it's on. A
/// thin layer hardly shows, and a boulder presses through a thicker one.
const THROUGH: f32 = 7.0;
const THROUGH_HEAVY: f32 = 14.0;
/// How much wider than what broke it the way through cracked rock is.
const ROOM: f32 = 6.0;
/// Ticks a boulder stays awake after it's rubbed or moves.
const AWAKE: u32 = 70;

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
    /// A balloon popped here: it was tapped, got out into the open air, or had
    /// held the blob up for long enough.
    Pop(Vec2),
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
    /// The finger was lifted without having gone anywhere.
    tap: bool,
}

impl Stroke {
    /// A finger touching down.
    pub fn start(at: Vec2) -> Self {
        Self {
            touch: Some(at),
            from: at,
            to: at,
            tap: false,
        }
    }

    /// A finger that went down and up again here.
    pub fn tap(at: Vec2) -> Self {
        Self {
            tap: true,
            ..Self::start(at)
        }
    }

    /// The same finger's next movement.
    pub fn on_to(self, to: Vec2) -> Self {
        Self {
            touch: self.touch.filter(|t| t.distance(self.to) <= DRAG),
            from: self.to,
            to,
            tap: false,
        }
    }
}

/// Something to eat. In a bubble, it falls and rolls like the blob; in a
/// helium balloon, it floats up.
pub struct Critter {
    pub body: Body,
    pub last_pos: Vec2,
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
    pub critters: Vec<Critter>,
    /// Which of the critters have been eaten.
    pub eaten: Vec<bool>,
    pub phase: Phase,
    /// The player has rubbed some sand or popped a balloon, so knows how.
    pub dug: bool,
    /// Where the blob last got to. Not its speed: wedged against a rock, it
    /// jitters on the spot.
    rest: Vec2,
    idle: u32,
    /// Flung since the last rub or bite: moving isn't progress any more, as
    /// the blob might bounce for ever.
    flung: bool,
    /// Up against cracked rock already, so it has said no.
    bumping: bool,
    /// Ticks until the balloon the blob ate lets it down.
    lift: u32,
}

impl Game {
    pub fn new(level: &'static Level) -> Self {
        Self {
            level,
            ground: level.ground(),
            blob: Body::at(level.start),
            last_pos: level.start,
            boulders: level.boulders.iter().map(|&p| Boulder::at(p)).collect(),
            critters: level
                .critters
                .iter()
                .enumerate()
                .map(|(i, &p)| Critter {
                    body: Body::critter(p, CRITTER_R, level.balloons.contains(&i)),
                    last_pos: p,
                })
                .collect(),
            eaten: vec![false; level.critters.len()],
            phase: Phase::Playing,
            dug: false,
            rest: level.start,
            idle: 0,
            flung: false,
            bumping: false,
            lift: 0,
        }
    }

    pub fn count_eaten(&self) -> usize {
        self.eaten.iter().filter(|e| **e).count()
    }

    /// Where the critters still to eat are.
    pub fn left(&self) -> impl Iterator<Item = Vec2> {
        self.critters
            .iter()
            .zip(&self.eaten)
            .filter(|(_, eaten)| !**eaten)
            .map(|(c, _)| c.body.pos)
    }

    /// Big enough to smash cracked rock.
    pub fn is_strong(&self) -> bool {
        self.blob.grow_to > STRONG_R
    }

    /// Time to point out the restart button: nothing has happened for a
    /// while. Being below a critter doesn't count, as it can be dug down.
    pub fn stuck(&self) -> bool {
        self.phase == Phase::Playing && self.dug && self.idle > IDLE
    }

    /// Move on by one tick.
    pub fn tick(&mut self, strokes: &[Stroke]) -> Vec<Event> {
        let mut events = Vec::new();
        self.idle += 1;
        for stroke in strokes {
            self.rub(stroke, &mut events);
        }
        self.roll(&mut events);
        self.float(&mut events);
        self.smash(&mut events);
        self.eat(&mut events);
        events
    }

    fn progress(&mut self) {
        self.idle = 0;
        self.flung = false;
    }

    /// Clear sand along a stroke, always wide enough for the blob, then let any
    /// thin bits left near it crumble. The finger draws the line the blob's
    /// middle rolls along, so most of the tunnel is above it. A touch at an edge only takes a sliver, as the
    /// cleared circle leans into the open: a whole one would leave a pit for
    /// the blob to fall in. The further the finger goes, the less it leans, so
    /// a touch turns into a tunnel with no sudden jump.
    fn dig(&mut self, stroke: &Stroke) -> f32 {
        let &Stroke {
            touch, from, to, ..
        } = stroke;
        let above = Vec2::Y * (RUB_R - self.blob.r - SPARE);
        let (a, b) = match touch {
            None => (from + above, to + above),
            Some(t) => {
                let part = (t.distance(to) / DRAG).min(1.0);
                let lean = |ground: &Ground, p: Vec2| {
                    ground
                        .gentlest(p, p + above, RUB_R, RUB_R - NIBBLE)
                        .lerp(p + above, part)
                };
                // Rubbing from the blob or a critter starts no higher than its
                // own floor, however roughly the finger was put down: a lip
                // would hold it in. A bit above, or its floor would sink with
                // it.
                let critters = self.critters.iter().zip(&self.eaten);
                let on = critters
                    .filter(|(c, eaten)| !**eaten && !c.body.floating)
                    .map(|(c, _)| c.body)
                    .chain([self.blob])
                    .find(|b| t.distance(b.pos) < b.r + ABOUT);
                let start = if let Some(b) = on {
                    let floor = b.pos.y + RUB_R - b.r + 1.0;
                    Vec2::new(b.pos.x, floor.min(t.y + above.y))
                } else {
                    // From the touch, to deepen what was only shaved there.
                    lean(&self.ground, t)
                };
                let mut end = lean(&self.ground, to);
                if on.is_some() && to.y <= t.y {
                    // Nor may it climb first, on the way down.
                    end.y = end.y.min(start.y);
                }
                (start, end)
            }
        };
        let gone = self.ground.dig(a, b, RUB_R);
        self.ground.crumble(a, b);
        gone
    }

    /// Time left before the blob's balloon pops: 1 when new, 0 without one.
    pub fn lift_left(&self) -> f32 {
        self.lift as f32 / FLOAT as f32
    }

    /// Pop the balloon here, the blob's too, and let down what's in it.
    fn pop(&mut self, at: Vec2, events: &mut Vec<Event>) {
        let loose = self
            .critters
            .iter_mut()
            .zip(&self.eaten)
            .filter(|(_, eaten)| !**eaten)
            .map(|(c, _)| &mut c.body);
        for b in loose.chain([&mut self.blob]) {
            if b.floating && b.pos.distance(at) < b.r + TAP {
                b.floating = false;
                events.push(Event::Pop(b.pos));
                self.dug = true;
                self.idle = 0;
            }
        }
        if !self.blob.floating {
            self.lift = 0;
        }
    }

    /// The blob's balloon lasts a few seconds, or until it's in the open air.
    fn float(&mut self, events: &mut Vec<Event>) {
        if !self.blob.floating {
            return;
        }
        self.lift = self.lift.saturating_sub(1);
        if self.lift == 0 || self.blob.pos.y > POP_Y {
            self.lift = 0;
            self.blob.floating = false;
            events.push(Event::Pop(self.blob.pos));
        }
    }

    fn rub(&mut self, stroke: &Stroke, events: &mut Vec<Event>) {
        if stroke.tap {
            self.pop(stroke.to, events);
            return;
        }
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
        let loose: Vec<usize> = (0..self.eaten.len()).filter(|&i| !self.eaten[i]).collect();
        for &i in &loose {
            let c = &mut self.critters[i];
            c.last_pos = c.body.pos;
            bodies.push(c.body);
        }
        for i in physics::step(&mut bodies, &self.ground, self.level.trampolines) {
            self.flung = true;
            events.push(Event::Boing(i));
        }
        self.blob = bodies[0];
        for (&i, body) in loose.iter().zip(&bodies[1 + self.boulders.len()..]) {
            let c = &mut self.critters[i].body;
            *c = *body;
            // Or it would float away, where the blob could never get it.
            if c.floating && c.pos.y > POP_Y {
                c.floating = false;
                events.push(Event::Pop(c.pos));
            }
        }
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

        if self.blob.pos.distance(self.rest) > NEAR {
            self.rest = self.blob.pos;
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
                // Whatever broke it gets a way through. The round end of its
                // tunnel would pinch it, just above the hole.
                let boulders = self.boulders.iter().map(|b| b.body);
                for b in boulders.chain([self.blob]) {
                    if b.touches(rock, THROUGH_HEAVY + soon(&b)) {
                        let (from, to, _) = rock;
                        let along = (b.pos - from).dot(to - from) / from.distance_squared(to);
                        let hole = from.lerp(to, along.clamp(0.0, 1.0));
                        // No lower than it is, or that would be a pit.
                        let up = Vec2::Y * ROOM;
                        self.ground.dig(b.pos + up, hole + up, b.r + ROOM);
                    }
                }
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
        for i in 0..self.critters.len() {
            let c = self.critters[i].body.pos;
            if !self.eaten[i] && c.distance(self.blob.pos) < self.blob.r + CRITTER_R {
                self.eaten[i] = true;
                self.progress();
                if self.critters[i].body.floating {
                    self.blob.floating = true;
                    self.lift = FLOAT;
                }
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
            let events = watch(&mut g, 700);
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
            balloons: &[],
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
        assert!(g.blob.pos.y < 350.0, "{:?}", g.blob);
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
    fn a_critter_can_be_dug_down_to_a_blob_below_it() {
        let mut g = Game::new(*FIRST);
        let bottom = Vec2::new(170.0, 60.0);
        rub(&mut g, &[(FIRST.start, bottom)]);
        wait(&mut g, 300);
        assert!(g.blob.pos.y < 100.0 && !g.stuck(), "{:?}", g.blob);
        // Down the slope from the critter to the blob.
        rub(&mut g, &[(FIRST.critters[0], bottom)]);
        wait(&mut g, 300);
        assert!(g.eaten[0], "{:?}", g.critters[0].body);
    }

    #[test]
    fn critters_fall_and_land_when_dug_out() {
        let mut g = Game::new(*FIRST);
        let c = FIRST.critters[1];
        rub(&mut g, &[(c, c - Vec2::Y * 150.0)]);
        wait(&mut g, 200);
        let p = g.critters[1].body.pos;
        // Lying on the tunnel's floor.
        let floor = c.y - 150.0 - HUNGRY_R - SPARE + CRITTER_R;
        assert!((p.y - floor).abs() < 4.0, "{p}");
        assert!(!g.eaten[1]);
    }

    /// The cave, with its critter in a balloon.
    static FLOATY: Level = Level {
        critters: &[Vec2::new(450.0, 325.0)],
        balloons: &[0],
        ..CAVE
    };

    #[test]
    fn a_balloon_floats_up_a_tunnel_dug_above_it() {
        let mut g = Game::new(&FLOATY);
        wait(&mut g, 240);
        let roof = g.critters[0].body.pos;
        assert!((roof.y - (420.0 - CRITTER_R)).abs() < 4.0, "{roof}");
        rub(&mut g, &[(roof, roof + Vec2::Y * 100.0)]);
        wait(&mut g, 240);
        let up = g.critters[0].body.pos;
        assert!(up.y > roof.y + 90.0, "{up}");
    }

    #[test]
    fn a_tap_pops_a_balloon_but_a_drag_does_not() {
        let mut g = Game::new(&FLOATY);
        wait(&mut g, 240);
        let at = g.critters[0].body.pos;
        rub(&mut g, &[(at, at + Vec2::X * 30.0)]);
        assert!(g.critters[0].body.floating);
        let events = g.tick(&[Stroke::tap(at)]);
        assert!(matches!(events[..], [Event::Pop(_)]), "{events:?}");
        wait(&mut g, 120);
        assert!(g.critters[0].body.pos.y < 340.0);
        assert_eq!(g.tick(&[Stroke::tap(at)]), []);
    }

    #[test]
    fn eating_a_balloon_lifts_the_blob_for_a_while() {
        static NEAR_IT: Level = Level {
            critters: &[Vec2::new(900.0, 200.0), Vec2::new(300.0, 350.0)],
            balloons: &[1],
            ..CAVE
        };
        let mut g = Game::new(&NEAR_IT);
        assert!(g.tick(&[]).iter().any(|e| matches!(e, Event::Eat(..))));
        rub(
            &mut g,
            &[(Vec2::new(300.0, 350.0), Vec2::new(300.0, 480.0))],
        );
        wait(&mut g, FLOAT - 10);
        assert!(g.blob.pos.y > 470.0, "{:?}", g.blob);
        let events = watch(&mut g, 120);
        assert!(events.iter().any(|e| matches!(e, Event::Pop(_))));
        assert!(!g.blob.floating && g.blob.pos.y < 340.0, "{:?}", g.blob);
    }

    #[test]
    fn a_balloon_let_out_of_the_ground_pops_and_falls_back() {
        let mut g = Game::new(&FLOATY);
        rub(
            &mut g,
            &[(Vec2::new(450.0, 325.0), Vec2::new(450.0, 640.0))],
        );
        let events = watch(&mut g, 600);
        let pops = events.iter().filter(|e| matches!(e, Event::Pop(_)));
        assert_eq!(pops.count(), 1);
        let c = g.critters[0].body;
        assert!(!c.floating && c.pos.y < 335.0, "{c:?}");
    }

    #[test]
    fn starting_again_puts_everything_back() {
        let mut g = Game::new(*FIRST);
        rub(&mut g, &[(FIRST.start, Vec2::new(170.0, 60.0))]);
        wait(&mut g, 300);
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
        // It's wedged on top of the rock. Rub on from there.
        let at = g.blob.pos;
        rub(&mut g, &[(at, c[1])]);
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
        balloons: &[],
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
    fn dragging_along_a_floor_lowers_it_evenly() {
        // However long the drag, and with no sudden jump on the way.
        let mut g = Game::new(&CAVE);
        let start = Vec2::new(400.0, 310.0);
        let mut s = Stroke::start(start);
        let mut before = 0.0;
        for i in 1..=100 {
            g.tick(&[s]);
            s = s.on_to(start + Vec2::X * 2.0 * i as f32);
            let now = pit(&g, 400.0);
            assert!(now - before < 7.0, "{i}: {before} to {now}");
            before = now;
        }
        for x in [400.0, 450.0, 500.0, 550.0] {
            assert!(pit(&g, x) < 18.0, "{x}: {}", pit(&g, x));
        }
    }

    /// One drag down plain sand by a shaky finger, and how often out of 20
    /// the blob rolls all the way.
    fn shaky_drags(slope: f32, shake: f32) -> u32 {
        static PLAIN: Level = Level {
            start: Vec2::new(150.0, 500.0),
            critters: &[Vec2::new(900.0, 80.0)],
            caves: &[],
            ..CAVE
        };
        let roll = |seed: u64| {
            let mut rng = kit::rng::XorShift::new(100 + seed as u32);
            let (p1, p2) = (rng.signed() * 3.1, rng.signed() * 3.1);
            let wave = 110.0 + rng.signed() * 40.0;
            let at = |t: f32| {
                let x = t * 500.0;
                let a = x / wave * std::f32::consts::TAU;
                let y = 0.7 * (a + p1).sin() + 0.3 * (a * 2.2 + p2).sin();
                PLAIN.start + Vec2::new(x, (t * 8.0).min(1.0) * shake * y - x * slope)
            };
            let mut g = Game::new(&PLAIN);
            let mut s = Stroke::start(at(0.0));
            for i in 1..=90 {
                g.tick(&[s]);
                s = s.on_to(at(i as f32 / 90.0));
            }
            g.tick(&[s]);
            wait(&mut g, 500);
            g.blob.pos.x > 600.0
        };
        (0..20).filter(|&seed| roll(seed)).count() as u32
    }

    #[test]
    fn shaky_tunnels_still_roll() {
        let gentle = shaky_drags(0.1, 10.0);
        let steep = shaky_drags(0.35, 20.0);
        assert!(gentle >= 9 && steep >= 17, "{gentle} {steep}");
    }

    #[test]
    fn dragging_into_a_wall_digs_a_whole_tunnel() {
        let mut g = Game::new(&CAVE);
        rub(
            &mut g,
            &[(Vec2::new(450.0, 330.0), Vec2::new(450.0, 150.0))],
        );
        assert!(pit(&g, 450.0) > 150.0 + HUNGRY_R);
        for y in [280.0, 220.0, 160.0] {
            for x in [-1.0, 1.0] {
                let p = Vec2::new(450.0 + x * FULL_R, y);
                assert!(g.ground.solid(p) < 0.5, "{p}");
            }
        }
    }
}
