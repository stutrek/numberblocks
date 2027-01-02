//! The rules, without Bevy's systems: `Game::tick` takes what the pen did and
//! returns what happened.

use bevy::prelude::*;

use crate::letters::{Shape, Style, layout};
use crate::ride::{Ride, RideEvent, length};

/// The world, always all on screen, with y up.
pub const WORLD: Vec2 = Vec2::new(960.0, 720.0);
const DT: f32 = 1.0 / 60.0;

/// The pen holds this many times the ink the word needs, so a scribble over
/// everything runs dry.
const INK: f32 = 2.6;
/// How long after the last line the rider sets off.
const SET_OFF: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pen {
    Down(Vec2),
    Move(Vec2),
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// On this stroke.
    Berry(usize),
    /// The dot on an i.
    Balloon,
    /// The bar of a t, from one end to the other.
    Plank(Vec2, Vec2),
}

#[derive(Clone, Copy, Debug)]
pub struct Treat {
    pub at: Vec2,
    pub what: What,
    /// There's ink here, so the rider will come.
    pub inked: bool,
    pub eaten: bool,
}

pub struct Line {
    pub points: Vec<Vec2>,
    /// A dot or a bar, which isn't ridden.
    pub extra: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Draw,
    Ride,
    /// The ride is over. All eaten or not, and how long ago.
    After(bool, f32),
    Complete,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// The ink reached a treat; how many it has reached.
    Inked(Vec2, usize),
    /// Has to start at the rider.
    NotThere(Vec2),
    /// Out of ink.
    Dry(Vec2),
    SetOff,
    Ride(RideEvent, Vec2),
    /// How many have been eaten.
    Eat(Vec2, usize),
    Pop(Vec2),
    /// Missed some.
    Missed,
    /// One word of a sentence is done.
    Word,
    Win,
}

struct Kept {
    /// In letter units from the start of the word.
    lines: Vec<(Vec<Vec2>, bool)>,
    width: f32,
}

#[derive(Resource)]
pub struct Game {
    pub text: &'static str,
    pub style: Style,
    words: Vec<&'static str>,
    /// Which word is being written.
    pub word: usize,
    /// How big a small letter is, in world units.
    pub unit: f32,
    /// Where the word starts, on the baseline.
    pub origin: Vec2,
    /// The word to write, in place.
    pub shape: Shape,
    pub treats: Vec<Treat>,
    /// Where the rider waits.
    pub home: Vec2,
    pub lines: Vec<Line>,
    /// The try before.
    pub ghost: Vec<Vec<Vec2>>,
    /// The last line is still being drawn.
    pub drawing: bool,
    used: f32,
    need: f32,
    pub phase: Phase,
    pub ride: Option<Ride>,
    /// Where along the ride each dot and bar is reached.
    extras: Vec<(usize, (usize, usize))>,
    /// Since the pen last did anything.
    pub idle: f32,
    /// The rider is shaking its head; fades to 0.
    pub no: f32,
    kept: Vec<Kept>,
    /// Riding the whole sentence. The baselines of its rows.
    pub finale: Option<Vec<f32>>,
    /// Goes up when the lines change, so they're drawn again.
    pub version: u32,
}

impl Game {
    pub fn new(text: &'static str, style: Style) -> Self {
        let mut game = Self {
            text,
            style,
            words: text.split(' ').collect(),
            word: 0,
            unit: 1.0,
            origin: Vec2::ZERO,
            shape: default(),
            treats: Vec::new(),
            home: Vec2::ZERO,
            lines: Vec::new(),
            ghost: Vec::new(),
            drawing: false,
            used: 0.0,
            need: 1.0,
            phase: Phase::Draw,
            ride: None,
            extras: Vec::new(),
            idle: 0.0,
            no: 0.0,
            kept: Vec::new(),
            finale: None,
            version: 0,
        };
        game.start_word();
        game
    }

    pub fn words(&self) -> &[&'static str] {
        &self.words
    }

    fn start_word(&mut self) {
        let word = self.words[self.word];
        let shape = layout(word, self.style);
        let largest = if self.text.len() == 1 { 150.0 } else { 126.0 };
        self.unit = (760.0 / shape.width.max(0.1)).min(largest);
        self.origin = Vec2::new((WORLD.x - shape.width * self.unit) / 2.0, 285.0);
        self.shape = shape.placed(self.origin, self.unit);
        self.home = self.shape.strokes[0][0];
        self.ghost.clear();
        self.clear();
        self.treats = treats(&self.shape, self.unit);
        let bars = self.shape.bars.iter().map(|(a, b)| a.distance(*b));
        let strokes = self.shape.strokes.iter().map(|s| length(s));
        self.need = strokes.chain(bars).sum::<f32>() + self.unit;
    }

    fn clear(&mut self) {
        self.lines.clear();
        self.drawing = false;
        self.used = 0.0;
        self.phase = Phase::Draw;
        self.ride = None;
        self.idle = 0.0;
        self.version += 1;
        for t in &mut self.treats {
            (t.inked, t.eaten) = (false, false);
        }
    }

    /// Start this word again.
    pub fn again(&mut self) {
        if self.phase == Phase::Complete {
            *self = Self {
                version: self.version + 1,
                ..Self::new(self.text, self.style)
            };
        } else if self.finale.is_none() {
            self.clear();
        }
    }

    /// How much ink is left, 0 to 1.
    pub fn ink_left(&self) -> f32 {
        (1.0 - self.used / (self.need * INK)).max(0.0)
    }

    /// How near the pen must come to a treat. Kinder than the letter's size
    /// when it's small, as fingers aren't.
    pub fn reach(&self) -> f32 {
        (self.unit * 0.24).max(28.0)
    }

    /// How near the rider the first line must start.
    pub fn start_reach(&self) -> f32 {
        (self.unit * 0.55).max(65.0)
    }

    pub fn eaten(&self) -> usize {
        self.treats.iter().filter(|t| t.eaten).count()
    }

    /// There's something to ride.
    pub fn can_go(&self) -> bool {
        self.phase == Phase::Draw && !self.drawing && self.lines.iter().any(|l| !l.extra)
    }

    pub fn tick(&mut self, pens: &[Pen]) -> Vec<Event> {
        let mut events = Vec::new();
        self.no = (self.no - DT * 1.8).max(0.0);
        self.idle += DT;
        for &pen in pens {
            self.idle = 0.0;
            match pen {
                Pen::Down(p) => self.down(p, &mut events),
                Pen::Move(p) => self.draw_to(p, &mut events),
                Pen::Up => self.up(&mut events),
            }
        }
        match self.phase {
            Phase::Draw => {
                let all = self.treats.iter().all(|t| t.inked);
                if all && self.idle > SET_OFF && self.can_go() {
                    self.go(&mut events);
                }
            }
            Phase::Ride => self.ride(&mut events),
            Phase::After(ate_all, time) => self.after(ate_all, time + DT, &mut events),
            Phase::Complete => {}
        }
        events
    }

    fn down(&mut self, p: Vec2, events: &mut Vec<Event>) {
        if self.phase != Phase::Draw || self.drawing {
            return;
        }
        if self.lines.is_empty() && p.distance(self.home) > self.start_reach() {
            self.no = 1.0;
            events.push(Event::NotThere(p));
            return;
        }
        self.lines.push(Line {
            points: vec![p],
            extra: false,
        });
        self.drawing = true;
        self.version += 1;
        self.ink_near(p, p, events);
    }

    fn draw_to(&mut self, p: Vec2, events: &mut Vec<Event>) {
        if !self.drawing {
            return;
        }
        let points = &mut self.lines.last_mut().expect("a line is being drawn").points;
        let from = points[points.len() - 1];
        if from.distance(p) < 3.0 {
            return;
        }
        points.push(p);
        self.used += from.distance(p);
        self.version += 1;
        self.ink_near(from, p, events);
        if self.ink_left() <= 0.0 {
            events.push(Event::Dry(p));
            self.up(events);
            if self.can_go() {
                self.go(events);
            }
        }
    }

    fn up(&mut self, events: &mut Vec<Event>) {
        if !self.drawing {
            return;
        }
        self.drawing = false;
        self.version += 1;
        let (unit, reach) = (self.unit, self.reach());
        let line = self.lines.last_mut().expect("a line was being drawn");
        let long = length(&line.points);
        let first = line.points[0];
        let near = |p: Vec2| line.points.iter().any(|q| q.distance(p) < reach);

        let mut reached = Vec::new();
        for (i, t) in self.treats.iter().enumerate() {
            let hit = match t.what {
                What::Berry(_) => false,
                What::Balloon => long < unit * 0.7 && first.distance(t.at) < unit * 0.45,
                What::Plank(a, b) => near(a) && near(b) && long < a.distance(b) * 2.0 + unit * 0.3,
            };
            if hit {
                reached.push(i);
            }
        }
        // Two dots or bars may be close together. One that's done already
        // counts only if there isn't a new one.
        let new = reached.iter().copied().find(|&i| !self.treats[i].inked);
        if let Some(i) = new.or(reached.first().copied()) {
            line.extra = true;
            if !self.treats[i].inked {
                self.treats[i].inked = true;
                events.push(Event::Inked(self.treats[i].at, self.inked()));
            }
        } else if long < 12.0 {
            // A stray tap.
            self.lines.pop();
        }
    }

    fn inked(&self) -> usize {
        self.treats.iter().filter(|t| t.inked).count()
    }

    fn ink_near(&mut self, a: Vec2, b: Vec2, events: &mut Vec<Event>) {
        let reach = self.reach();
        for i in 0..self.treats.len() {
            let t = self.treats[i];
            let berry = matches!(t.what, What::Berry(_));
            if berry && !t.inked && kit::paint::segment(t.at, a, b, reach) < 0.0 {
                self.treats[i].inked = true;
                events.push(Event::Inked(t.at, self.inked()));
            }
        }
    }

    /// Send the rider off along what there is.
    pub fn go(&mut self, events: &mut Vec<Event>) {
        if !self.can_go() {
            return;
        }
        let hurry = 1.0 + (self.need / self.unit / 40.0).min(0.6);
        self.set_off(hurry, events);
        let ride = self.ride.as_ref().expect("it just set off");
        // A dot or bar is reached at the point of the ride nearest to it.
        self.extras = (0..self.treats.len())
            .filter(|&i| !matches!(self.treats[i].what, What::Berry(_)) && self.treats[i].inked)
            .filter_map(|i| {
                let at = self.treats[i].at;
                let all = ride.tracks.iter().enumerate().flat_map(|(t, track)| {
                    let points = track.points.iter().enumerate();
                    points.map(move |(p, q)| (q.distance_squared(at), (t, p)))
                });
                let nearest = all.min_by(|a, b| a.0.total_cmp(&b.0))?;
                Some((i, nearest.1))
            })
            .collect();
    }

    fn set_off(&mut self, hurry: f32, events: &mut Vec<Event>) {
        let lines: Vec<Vec<Vec2>> = self
            .lines
            .iter()
            .filter(|l| !l.extra)
            .map(|l| l.points.clone())
            .collect();
        self.ride = Some(Ride::new(&lines, self.unit, self.home, hurry));
        self.phase = Phase::Ride;
        events.push(Event::SetOff);
    }

    fn ride(&mut self, events: &mut Vec<Event>) {
        let reach = self.reach();
        let Some(ride) = &mut self.ride else {
            return;
        };
        let event = ride.tick(DT);
        let at = ride.at;
        let eat = reach + self.unit * 0.1;
        let mut count = self.treats.iter().filter(|t| t.eaten).count();
        for (i, t) in self.treats.iter_mut().enumerate().filter(|(_, t)| !t.eaten) {
            let got = match t.what {
                What::Berry(_) => t.at.distance(at) < eat,
                _ => self
                    .extras
                    .iter()
                    .any(|&(e, (track, point))| e == i && ride.passed(track, point)),
            };
            if got {
                t.eaten = true;
                count += 1;
                events.push(if matches!(t.what, What::Berry(_)) {
                    Event::Eat(t.at, count)
                } else {
                    Event::Pop(t.at)
                });
            }
        }
        if let Some(e) = event {
            events.push(Event::Ride(e, at));
        }
        if ride.finished() {
            let ate_all = self.treats.iter().all(|t| t.eaten);
            self.phase = Phase::After(ate_all, 0.0);
            if !ate_all {
                events.push(Event::Missed);
            } else if self.words.len() == 1 || self.finale.is_some() {
                self.phase = Phase::Complete;
                events.push(Event::Win);
            } else {
                events.push(Event::Word);
            }
        }
    }

    fn after(&mut self, ate_all: bool, time: f32, events: &mut Vec<Event>) {
        self.phase = Phase::After(ate_all, time);
        if time < 1.1 {
            return;
        }
        if !ate_all {
            self.ghost = self.lines.drain(..).map(|l| l.points).collect();
            self.clear();
            return;
        }
        let to_units = |p: Vec2| (p - self.origin) / self.unit;
        self.kept.push(Kept {
            lines: self
                .lines
                .iter()
                .map(|l| (l.points.iter().map(|&p| to_units(p)).collect(), l.extra))
                .collect(),
            width: self.shape.width,
        });
        self.word += 1;
        if self.word < self.words.len() {
            self.start_word();
        } else {
            self.start_finale(events);
        }
    }

    /// The whole sentence, in the player's own writing, in one ride.
    fn start_finale(&mut self, events: &mut Vec<Event>) {
        const GAP: f32 = 0.9;
        const ROW: f32 = 3.3;
        let rows_at = |unit: f32| {
            let (mut x, mut row, mut at) = (0.0, 0, Vec::new());
            for k in &self.kept {
                if x > 0.0 && (x + k.width) * unit > 860.0 {
                    (x, row) = (0.0, row + 1);
                }
                at.push((x, row));
                x += k.width + GAP;
            }
            (at, row + 1)
        };
        let mut unit = 90.0;
        while unit > 20.0 && rows_at(unit).1 as f32 * ROW * unit > 500.0 {
            unit -= 2.0;
        }
        let (at, rows) = rows_at(unit);
        let top = 365.0 + rows as f32 * ROW * unit / 2.0;
        let baselines: Vec<f32> = (0..rows)
            .map(|r| top - (r as f32 * ROW + 2.1) * unit)
            .collect();
        self.lines.clear();
        for (k, (x, row)) in self.kept.iter().zip(at) {
            let origin = Vec2::new(50.0 + x * unit, baselines[row]);
            self.lines
                .extend(k.lines.iter().map(|(points, extra)| Line {
                    points: points.iter().map(|&p| origin + p * unit).collect(),
                    extra: *extra,
                }));
        }
        self.unit = unit;
        self.home = self.lines[0].points[0];
        self.treats.clear();
        self.extras.clear();
        self.ghost.clear();
        self.finale = Some(baselines);
        self.version += 1;
        self.set_off(1.9, events);
    }

    /// Where the spark that shows how to write it is: along the first stroke
    /// that still needs ink, while the player isn't drawing.
    pub fn hint(&self) -> Option<Vec2> {
        let wait = if self.lines.is_empty() { 0.8 } else { 1.6 };
        if self.phase != Phase::Draw || self.drawing || self.idle < wait {
            return None;
        }
        let left = self.treats.iter().filter(|t| !t.inked);
        let stroke = left.clone().find_map(|t| match t.what {
            What::Berry(s) => Some(s),
            _ => None,
        });
        let line = match (stroke, left.clone().next()?.what) {
            (Some(s), _) => self.shape.strokes[s].clone(),
            (None, What::Plank(a, b)) => vec![a, b],
            (None, _) => vec![left.clone().next()?.at],
        };
        let along = (self.idle - wait) * 2.6 * self.unit;
        // Rest at the end before going round again.
        let mut rest = along % (length(&line) + 1.6 * self.unit);
        for pair in line.windows(2) {
            let step = pair[0].distance(pair[1]);
            if rest <= step {
                return Some(pair[0].move_towards(pair[1], rest));
            }
            rest -= step;
        }
        line.last().copied()
    }

    /// What a good pen would do to write this word, for tests and scripts.
    /// `off` moves each point, to write it badly.
    pub fn perfect(&self, off: impl Fn(Vec2) -> Vec2) -> Vec<Pen> {
        let bars = self.shape.bars.iter().map(|&(a, b)| vec![a, b]);
        let dots = self.shape.dots.iter().map(|&d| vec![d]);
        let strokes = self.shape.strokes.iter().cloned();
        let mut pens = Vec::new();
        for line in strokes.chain(bars).chain(dots) {
            let end = line[line.len() - 1];
            let mut points = crate::ride::even(&line, 8.0);
            points.push(end);
            pens.push(Pen::Down(off(points[0])));
            pens.extend(points[1..].iter().map(|&p| Pen::Move(off(p))));
            pens.push(Pen::Up);
        }
        pens
    }
}

/// Something to eat at each stroke's ends and all along it.
fn treats(shape: &Shape, unit: f32) -> Vec<Treat> {
    let new = |at, what| Treat {
        at,
        what,
        inked: false,
        eaten: false,
    };
    let mut all: Vec<Treat> = Vec::new();
    for (s, stroke) in shape.strokes.iter().enumerate() {
        let count = (length(stroke) / (unit * 0.48)).round().max(1.0);
        let mut points = crate::ride::even(stroke, length(stroke) / count - 0.01);
        // Under the rider, the first would be hidden.
        if s == 0 {
            points.remove(0);
        }
        for p in points {
            // Not twice where the pen goes back over a line.
            if all.iter().all(|t| t.at.distance(p) > unit * 0.3) {
                all.push(new(p, What::Berry(s)));
            }
        }
    }
    let bars = shape.bars.iter();
    all.extend(bars.map(|&(a, b)| new(a.midpoint(b), What::Plank(a, b))));
    all.extend(shape.dots.iter().map(|&d| new(d, What::Balloon)));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::Kind;

    /// Write everything asked for, with each point moved by `off`.
    fn finish(text: &'static str, style: Style, off: impl Fn(Vec2) -> Vec2) -> Game {
        let mut game = Game::new(text, style);
        for _ in 0..game.words().len() {
            for pen in game.perfect(&off) {
                game.tick(&[pen]);
            }
            for _ in 0..60 * 60 {
                game.tick(&[]);
                if matches!(game.phase, Phase::Draw | Phase::Complete) && game.lines.is_empty()
                    || game.phase == Phase::Complete
                {
                    break;
                }
            }
        }
        game
    }

    fn all() -> impl Iterator<Item = (&'static str, Style)> {
        let texts = Kind::ALL.into_iter().flat_map(|k| k.levels());
        texts.flat_map(|l| Style::ALL.map(|s| (l.text, s)))
    }

    #[test]
    fn everything_can_be_finished() {
        for (text, style) in all() {
            let game = finish(text, style, |p| p);
            assert_eq!(game.phase, Phase::Complete, "{text} {style:?}");
        }
    }

    #[test]
    fn wobbly_writing_is_good_enough() {
        for (text, style) in all() {
            let wobble = |p: Vec2| p + Vec2::new((p.y * 0.05).sin(), (p.x * 0.06).cos()) * 13.0;
            let game = finish(text, style, wobble);
            assert_eq!(game.phase, Phase::Complete, "{text} {style:?}");
        }
    }

    #[test]
    fn doing_nothing_finishes_nothing() {
        let mut game = Game::new("cat", Style::Print);
        for _ in 0..2000 {
            game.tick(&[]);
        }
        assert_eq!(game.phase, Phase::Draw);
    }

    #[test]
    fn the_first_line_starts_at_the_rider() {
        let mut game = Game::new("l", Style::Print);
        let end = *game.shape.strokes[0].last().unwrap();
        let events = game.tick(&[Pen::Down(end), Pen::Move(game.home), Pen::Up]);
        assert_eq!(events, [Event::NotThere(end)]);
        assert!(game.lines.is_empty());
    }

    #[test]
    fn half_a_letter_is_ridden_and_then_starts_again() {
        let mut game = Game::new("l", Style::Print);
        let home = game.home;
        game.tick(&[Pen::Down(home), Pen::Move(home - Vec2::Y * 90.0), Pen::Up]);
        let mut events = Vec::new();
        game.go(&mut events);
        for _ in 0..300 {
            events.extend(game.tick(&[]));
        }
        assert!(events.contains(&Event::Missed));
        assert_eq!(game.phase, Phase::Draw);
        assert!(game.lines.is_empty() && game.ghost.len() == 1);
        assert_eq!(game.eaten(), 0);
    }

    #[test]
    fn a_scribble_runs_out_of_ink() {
        let mut game = Game::new("o", Style::Print);
        let mut events = game.tick(&[Pen::Down(game.home)]);
        for i in 0..400 {
            let side = if i % 2 == 0 { 150.0 } else { -150.0 };
            events.extend(game.tick(&[Pen::Move(game.home + Vec2::new(side, -i as f32))]));
        }
        assert!(events.iter().any(|e| matches!(e, Event::Dry(_))));
    }

    /// Prints what to draw for each word of `NB_LEVEL`, for driving the web
    /// page from a script: see the game's AGENTS.md.
    #[test]
    #[ignore = "a tool, not a check"]
    fn pens() {
        let want = std::env::var("NB_LEVEL").expect("NB_LEVEL");
        let style = std::env::var("NB_STYLE").unwrap_or_default();
        let (text, style) = all()
            .find(|(t, s)| *t == want && (style.is_empty() || s.name() == style))
            .expect("a level and style");
        let mut game = Game::new(text, style);
        for word in 0..game.words().len() {
            game.word = word;
            game.start_word();
            for pen in game.perfect(|p| p) {
                match pen {
                    Pen::Down(p) => print!("PENS D {:.0} {:.0}", p.x, p.y),
                    Pen::Move(p) => print!(" M {:.0} {:.0}", p.x, p.y),
                    Pen::Up => println!(),
                }
            }
            println!("PENS W");
        }
    }

    #[test]
    fn stray_taps_leave_nothing() {
        let mut game = Game::new("i", Style::Print);
        game.tick(&[Pen::Down(game.home), Pen::Up]);
        assert!(game.lines.is_empty());
        for pen in game.perfect(|p| p) {
            game.tick(&[pen]);
        }
        assert_eq!(game.lines.iter().filter(|l| l.extra).count(), 1);
    }
}
