//! The rules, free of Bevy's systems so tests can play a whole level: rub
//! sand, roll, eat, win, and notice when the player may be stuck.

use bevy::prelude::*;

use crate::level::Level;
use crate::physics::{Body, FULL_R, HUNGRY_R};
use crate::sand::{Ground, WORLD};

/// Half the width of a rubbed tunnel: roomy for the blob even
/// when it's full, so it can't jam.
pub const RUB_R: f32 = 36.0;
pub const CRITTER_R: f32 = 24.0;
/// The start-again button, always there, in the sky at top right.
pub const RESTART: (Vec2, f32) = (Vec2::new(896.0, 664.0), 46.0);
/// The play-again button, once every critter is eaten.
pub const AGAIN: (Vec2, f32) = (Vec2::new(480.0, 380.0), 100.0);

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
    /// Ate a critter here; how many that makes.
    Eat(Vec2, usize),
    Win,
}

/// A finger's movement: from, to.
pub type Stroke = (Vec2, Vec2);

#[derive(Resource)]
pub struct Game {
    pub level: &'static Level,
    pub ground: Ground,
    pub blob: Body,
    /// Where the blob was a tick ago, to draw it in between.
    pub last_pos: Vec2,
    pub eaten: Vec<bool>,
    pub phase: Phase,
    /// The player has rubbed some sand, so knows how.
    pub dug: bool,
    /// Where the blob last got to, and how long it has stayed near there.
    /// Not its speed: wedged against a rock, it jitters on the spot.
    rest: Vec2,
    still: u32,
    idle: u32,
}

impl Game {
    pub fn new(level: &'static Level) -> Self {
        Self {
            level,
            ground: level.ground(),
            blob: Body::at(level.start),
            last_pos: level.start,
            eaten: vec![false; level.critters.len()],
            phase: Phase::Playing,
            dug: false,
            rest: level.start,
            still: 0,
            idle: 0,
        }
    }

    pub fn restart(&mut self) {
        *self = Self::new(self.level);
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

    /// Is there a button at `p`? Both start the level again.
    pub fn is_button(&self, p: Vec2) -> bool {
        let on = |(c, r): (Vec2, f32)| p.distance(c) < r;
        on(RESTART) || (self.phase == Phase::Complete && on(AGAIN))
    }

    /// Time to point out the restart button: every critter left is above the
    /// settled blob, which can't climb, or nothing has happened for a while.
    pub fn stuck(&self) -> bool {
        let reach = self.blob.pos.y + self.blob.r + CRITTER_R;
        self.phase == Phase::Playing
            && self.dug
            && (self.idle > IDLE || (self.still > SETTLED && self.left().all(|c| c.y > reach)))
    }

    /// Move on by one tick.
    pub fn tick(&mut self, strokes: &[Stroke]) -> Vec<Event> {
        let mut events = Vec::new();
        self.idle += 1;
        for &(a, b) in strokes {
            if self.ground.dig(a, b, RUB_R) > 0.5 {
                self.dug = true;
                self.idle = 0;
                events.push(Event::Rub(b));
            }
            if self.ground.is_rock(b.clamp(Vec2::ZERO, WORLD)) {
                events.push(Event::Knock(b));
            }
        }

        self.last_pos = self.blob.pos;
        self.blob.step(&self.ground);
        self.still += 1;
        if self.blob.pos.distance(self.rest) > NEAR {
            self.rest = self.blob.pos;
            self.still = 0;
            self.idle = 0;
        }

        for (i, &c) in self.level.critters.iter().enumerate() {
            if !self.eaten[i] && c.distance(self.blob.pos) < self.blob.r + CRITTER_R {
                self.eaten[i] = true;
                self.idle = 0;
                let n = self.count_eaten();
                let share = n as f32 / self.eaten.len() as f32;
                self.blob.grow_to = HUNGRY_R + (FULL_R - HUNGRY_R) * share;
                events.push(Event::Eat(c, n));
            }
        }
        if self.phase == Phase::Playing && self.eaten.iter().all(|e| *e) {
            self.phase = Phase::Complete;
            events.push(Event::Win);
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::FIRST;

    fn wait(game: &mut Game, ticks: u32) {
        for _ in 0..ticks {
            game.tick(&[]);
        }
    }

    #[test]
    fn nothing_happens_without_rubbing() {
        let mut g = Game::new(&FIRST);
        wait(&mut g, 1200);
        assert_eq!(g.count_eaten(), 0);
        assert!(g.blob.pos.distance(FIRST.start) < 20.0);
        // The hint is still showing, so the restart button stays quiet.
        assert!(!g.stuck());
    }

    #[test]
    fn the_hint_reaches_the_first_critter() {
        let mut g = Game::new(&FIRST);
        g.tick(&[FIRST.hint]);
        wait(&mut g, 240);
        assert!(g.eaten[0]);
        assert!(g.blob.r > HUNGRY_R && g.blob.r < FULL_R);
    }

    #[test]
    fn falling_below_every_critter_is_stuck_and_restart_fixes_it() {
        let mut g = Game::new(&FIRST);
        g.tick(&[(FIRST.start, Vec2::new(170.0, 60.0))]);
        assert!(!g.stuck());
        wait(&mut g, 400);
        assert!(g.stuck(), "{:?}", g.blob);
        g.restart();
        assert!(!g.stuck() && !g.dug);
        assert_eq!(g.blob.pos, FIRST.start);
        assert_eq!(g.blob.r, HUNGRY_R);
        assert!(g.ground.solid(Vec2::new(170.0, 200.0)) > 0.9);
    }

    #[test]
    fn a_pause_part_way_calls_out_only_after_a_while() {
        let mut g = Game::new(&FIRST);
        // A rub that goes nowhere.
        g.tick(&[(Vec2::new(700.0, 450.0), Vec2::new(720.0, 450.0))]);
        wait(&mut g, 300);
        assert!(!g.stuck());
        wait(&mut g, 300);
        assert!(g.stuck());
    }

    #[test]
    fn a_straight_swipe_is_stopped_by_the_rock_and_can_be_put_right() {
        let mut g = Game::new(&FIRST);
        let c = FIRST.critters;
        g.tick(&[(FIRST.start, c[0]), (c[0], c[1]), (c[1], c[2])]);
        wait(&mut g, 300);
        assert_eq!(g.count_eaten(), 1, "{:?}", g.blob);
        // Rub down under the rock, from where the blob stopped.
        let (down, along) = (Vec2::new(390.0, 300.0), Vec2::new(500.0, 270.0));
        g.tick(&[(g.blob.pos, down), (down, along), (along, c[1])]);
        wait(&mut g, 600);
        assert_eq!(g.phase, Phase::Complete, "{:?}", g.blob);
        assert_eq!(g.blob.r, FULL_R);
    }

    #[test]
    fn a_wedged_blob_counts_as_stuck() {
        let mut g = Game::new(&FIRST);
        let c = FIRST.critters;
        g.tick(&[(FIRST.start, c[0]), (c[0], c[1])]);
        wait(&mut g, 300 + IDLE);
        assert!(g.stuck(), "{:?}", g.blob);
    }

    #[test]
    fn touching_the_outer_rock_leaves_the_hint_up() {
        let mut g = Game::new(&FIRST);
        let p = Vec2::new(-43.0, 370.0);
        assert_eq!(g.tick(&[(p, p)]), [Event::Knock(p)]);
        assert!(!g.dug);
    }

    #[test]
    fn rubbing_rock_knocks() {
        let mut g = Game::new(&FIRST);
        let rock = Vec2::new(455.0, 343.0);
        let events = g.tick(&[(rock, rock)]);
        assert!(events.contains(&Event::Knock(rock)));
    }
}
