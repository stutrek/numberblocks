//! The rules, free of Bevy's systems so tests can play a whole level: rub
//! sand, roll, eat, win, and notice when the player may be stuck.

use bevy::prelude::*;

use crate::dino::{self, Act, Dino, Sleeper, Trick};
use crate::level::{BOULDER_R, Level};
use crate::physics::{self, Body, FULL_R, HUNGRY_R, World};
use crate::sand::{Capsule, Ground, WORLD, capsule};
use crate::water::Water;
use crate::worm::Worm;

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

/// How fast a worm goes, in units a second.
const CRAWL: f32 = 150.0;
/// How fast a dinosaur charges, and half the width of its tunnel.
const CHARGE: f32 = 420.0;
const CHARGE_R: f32 = 44.0;
/// How far a boulder that's shaken loose can fall.
const LOOSE: f32 = 60.0;

/// How fast the blob swims towards a critter, in units a second, and how much
/// higher or lower one can be for it to try.
const PADDLE: f32 = 45.0;
const SAME_LEVEL: f32 = 70.0;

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
    /// The player rubbed clay, which only water or a worm can shift.
    Squelch(Vec2),
    /// This lump of clay has started to melt.
    Melt(usize),
    /// This worm was touched, and sets off.
    Wiggle(usize),
    /// A worm took a bite here.
    Munch(Vec2),
    /// A bit more sand is off this dinosaur's bones: it rattles.
    Rattle(usize),
    /// This dinosaur woke up.
    Rise(usize),
    /// A dinosaur stomped here; the last stomp breaks things.
    Stomp(Vec2, bool),
    /// A dinosaur is charging, and has got to here.
    Charge(Vec2),
    /// This dinosaur tossed something.
    Toss(usize),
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
    pub worms: Vec<Worm>,
    pub dinos: Vec<Sleeper>,
    ticks: u32,
}

impl Game {
    pub fn new(level: &'static Level) -> Self {
        let ground = level.ground();
        Self {
            level,
            water: (!level.water.is_empty()).then(|| Water::new(&ground, level.water)),
            ground,
            worms: level.worms.iter().map(|p| Worm::new(p)).collect(),
            dinos: level.dinos.iter().map(|d| Sleeper::new(*d)).collect(),
            ticks: 0,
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
        self.ticks += 1;
        self.munch(&mut events);
        self.dinosaurs(&mut events);
        self.melt(&mut events);
        self.run();
        self.roll(&mut events);
        self.float(&mut events);
        self.smash(&mut events);
        self.eat(&mut events);
        events
    }

    /// Worms that are awake eat their way along. They stop to chew clay.
    fn munch(&mut self, events: &mut Vec<Event>) {
        let bite = self.ticks.is_multiple_of(9);
        for w in &mut self.worms {
            if !w.awake || w.trip.is_over() {
                continue;
            }
            self.idle = 0;
            let (from, to) = (w.trip.here(), w.trip.next(CRAWL / physics::TICKS));
            if bite {
                events.push(Event::Munch(to));
            }
            if melt_near(&mut self.ground, to, RUB_R * 0.7, false, events) {
                continue;
            }
            w.trip.go(CRAWL / physics::TICKS);
            self.ground.dig(from, to, RUB_R);
            self.ground.crumble(from, to);
        }
    }

    /// Dinosaurs wake up when they're dug out, and do their tricks.
    fn dinosaurs(&mut self, events: &mut Vec<Event>) {
        for i in 0..self.dinos.len() {
            let d = &mut self.dinos[i];
            if d.awake.is_none() && self.ground.is_changed() {
                // In ten steps, so it doesn't rattle all the time.
                let before = (d.clear * 10.0) as u32;
                d.look(&self.ground);
                if (d.clear * 10.0) as u32 > before {
                    events.push(Event::Rattle(i));
                }
            }
            if d.is_busy() {
                self.idle = 0;
            }
            let feet = Vec2::Y * d.dino.feet();
            match d.tick() {
                Act::Nothing => {}
                Act::Wake => {
                    events.push(Event::Rise(i));
                    self.progress();
                }
                Act::Stomp(n) => {
                    let last = n == dino::STOMPS;
                    events.push(Event::Stomp(d.pos() - feet, last));
                    if last {
                        self.quake(events);
                    }
                }
                Act::Charge => {
                    let trip = d.trip.as_mut().expect("it has a path");
                    let far = CHARGE / physics::TICKS;
                    let (from, to) = (trip.here(), trip.next(far));
                    let floor = Vec2::Y * (CHARGE_R - d.dino.feet());
                    if melt_near(&mut self.ground, to + floor, CHARGE_R, true, events) {
                        continue;
                    }
                    trip.go(far);
                    self.ground.dig(from + floor, to + floor, CHARGE_R);
                    self.ground.crumble(from + floor, to + floor);
                    if self.ticks.is_multiple_of(6) {
                        events.push(Event::Charge(to - feet));
                    }
                    for k in 0..self.ground.cracked.len() {
                        let ((a, b, r), whole) = self.ground.cracked[k];
                        if whole && capsule(to + floor, a, b, r) < CHARGE_R + 8.0 {
                            self.ground.smash(k);
                            events.push(Event::Smash(k));
                        }
                    }
                }
            }
        }
    }

    /// Whatever is at cracked rock that broke, or clay that melted, gets a way
    /// through. The round
    /// end of its tunnel would pinch it, just above the hole.
    fn clear_way(&mut self, (from, to, r): Capsule) {
        let boulders = self.boulders.iter().map(|b| b.body);
        let critters = self.critters.iter().zip(&self.eaten);
        let critters = critters.filter(|(_, eaten)| !**eaten).map(|(c, _)| c.body);
        for b in boulders.chain(critters).chain([self.blob]) {
            let soon = b.vel.length() / physics::TICKS;
            if b.touches((from, to, r), THROUGH_HEAVY + soon) {
                let along = (b.pos - from).dot(to - from) / from.distance_squared(to);
                let hole = from.lerp(to, along.clamp(0.0, 1.0));
                // No lower than it is, or that would be a pit.
                let up = Vec2::Y * ROOM;
                self.ground.dig(b.pos + up, hole + up, b.r + ROOM);
            }
        }
    }

    /// Break all the cracked rock, and shake the boulders loose.
    fn quake(&mut self, events: &mut Vec<Event>) {
        for i in 0..self.ground.cracked.len() {
            let (rock, whole) = self.ground.cracked[i];
            if whole {
                self.ground.smash(i);
                self.clear_way(rock);
                events.push(Event::Smash(i));
            }
        }
        for (i, b) in self.boulders.iter_mut().enumerate() {
            let at = b.body.pos;
            self.ground.dig(at, at - Vec2::Y * LOOSE, BOULDER_R + ROOM);
            if b.wake() {
                events.push(Event::Wake(i));
            }
        }
        self.progress();
    }

    /// Water melts the clay it touches.
    fn melt(&mut self, events: &mut Vec<Event>) {
        if let Some(water) = &self.water {
            for (i, lump) in self.ground.clay.iter_mut().enumerate() {
                if !lump.is_melting()
                    && lump.rim().iter().any(|p| water.at(*p) > 0.5)
                    && lump.melt(false)
                {
                    events.push(Event::Melt(i));
                }
            }
        }
        let (any, gone) = self.ground.melt();
        if any {
            self.idle = 0;
        }
        for lump in gone {
            self.clear_way(lump);
        }
    }

    /// Let the water run where it can.
    fn run(&mut self) {
        /// Less than this much on the move, in cells, hardly shows.
        const TRICKLE: f32 = 3.0;
        let opened = self.ground.take_opened();
        let Some(water) = &mut self.water else {
            return;
        };
        if let Some(area) = opened {
            water.reopen(&self.ground, area);
        }
        let round = |b: &Body| (b.pos, b.r, b.vel);
        let mut swimmers = vec![round(&self.blob)];
        swimmers.extend(self.boulders.iter().map(|b| round(&b.body)));
        let food = self.critters.iter().zip(&self.eaten);
        let food = food.filter(|(c, eaten)| !**eaten && !c.body.floating);
        swimmers.extend(food.map(|(c, _)| round(&c.body)));
        water.tick(&swimmers);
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
        if self.ground.clay_at(b).is_some() {
            events.push(Event::Squelch(b));
        }
        for (i, w) in self.worms.iter_mut().enumerate() {
            let near = |p: &Vec2| p.distance(b) < Worm::R + ABOUT;
            if !w.awake && w.parts().iter().any(near) {
                w.awake = true;
                self.dug = true;
                // Where it lay is as wide as the rest of its tunnel.
                let [head, .., tail] = w.parts();
                self.ground.dig(tail, head, RUB_R);
                events.push(Event::Wiggle(i));
            }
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
        // Towards the nearest critter about as high as it is, or else a head
        // that will toss it.
        let blob = self.blob.pos;
        let nearest = |places: &mut dyn Iterator<Item = Vec2>| {
            places
                .map(|p| p - blob)
                .filter(|gap| gap.y.abs() < SAME_LEVEL)
                .min_by(|a, b| a.x.abs().total_cmp(&b.x.abs()))
        };
        let tosser = |d: &Sleeper| {
            let ready = matches!(d.dino.trick, Trick::Toss(_)) && d.is_ready();
            ready.then(|| d.dino.world(Dino::HEAD.0))
        };
        let paddle = nearest(&mut self.left())
            .or_else(|| nearest(&mut self.dinos.iter().filter_map(tosser)))
            .map_or(0.0, |gap| gap.x.signum() * PADDLE);
        self.blob.paddle = paddle;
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
        let tossers: Vec<(usize, _)> = self
            .dinos
            .iter()
            .enumerate()
            .filter(|(_, d)| d.is_ready())
            .filter_map(|(i, d)| {
                let Trick::Toss(launch) = d.dino.trick else {
                    return None;
                };
                let (head, r) = Dino::HEAD;
                Some((i, (d.dino.world(head), r, launch)))
            })
            .collect();
        for i in physics::step(
            &mut bodies,
            &World {
                ground: &self.ground,
                trampolines: self.level.trampolines,
                water: self.water.as_ref(),
                tossers: &tossers.iter().map(|t| t.1).collect::<Vec<_>>(),
            },
        ) {
            self.flung = true;
            events.push(match i.checked_sub(self.level.trampolines.len()) {
                Some(tosser) => Event::Toss(tossers[tosser].0),
                None => Event::Boing(i),
            });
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
                self.clear_way(rock);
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

/// Start any clay this near to `p` melting. Says whether there's some left.
fn melt_near(ground: &mut Ground, p: Vec2, near: f32, fast: bool, events: &mut Vec<Event>) -> bool {
    let mut any = false;
    for (i, lump) in ground.clay.iter_mut().enumerate() {
        if lump.left > 0.0 && lump.distance(p) < near {
            any = true;
            if lump.melt(fast) {
                events.push(Event::Melt(i));
            }
        }
    }
    any
}

#[cfg(test)]
mod tests;
