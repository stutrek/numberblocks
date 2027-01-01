//! The rules, free of Bevy's systems so tests can play a whole level: rub
//! sand, roll, eat, win, and notice when the player may be stuck.

use bevy::prelude::*;

use crate::level::{BOULDER_R, Level};
use crate::physics::{self, Body, FULL_R, HUNGRY_R, World};
use crate::sand::{Ground, WORLD, capsule};
use crate::water::Water;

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
/// Slower than this, falling into water makes no splash.
const SPLASH: f32 = 140.0;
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
    /// Something fell into water here.
    Splash(Vec2),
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
    pub water: Option<Water>,
}

impl Game {
    pub fn new(level: &'static Level) -> Self {
        let ground = level.ground();
        Self {
            level,
            water: (!level.water.is_empty()).then(|| Water::new(&ground, level.water)),
            ground,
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
        self.run();
        self.roll(&mut events);
        self.float(&mut events);
        self.smash(&mut events);
        self.eat(&mut events);
        events
    }

    /// Let the water run where it can.
    fn run(&mut self) {
        /// Less than this much on the move, in cells, hardly shows.
        const TRICKLE: f32 = 3.0;
        let Some(water) = &mut self.water else {
            return;
        };
        if let Some(area) = self.ground.take_opened() {
            water.reopen(&self.ground, area);
        }
        water.tick();
        if water.moved() > TRICKLE {
            self.idle = 0;
        }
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
        for i in physics::step(
            &mut bodies,
            &World {
                ground: &self.ground,
                trampolines: self.level.trampolines,
                water: self.water.as_ref(),
            },
        ) {
            self.flung = true;
            events.push(Event::Boing(i));
        }
        if let Some(water) = &self.water {
            // Falling fast, with its underside just going in.
            for b in bodies.iter().filter(|b| b.vel.y < -SPLASH) {
                let under = b.pos - Vec2::Y * b.r;
                let before = under - b.vel / physics::TICKS;
                if water.at(under) > 0.5 && water.at(before) < 0.5 {
                    events.push(Event::Splash(under));
                }
            }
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
mod tests;
