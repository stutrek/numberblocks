//! The ride along what was drawn. The rider is like a bead on a wire: it goes
//! exactly where the pen went, in the same order, so lines that cross or go
//! back over themselves never confuse it.

use std::f32::consts::TAU;

use bevy::prelude::*;

/// Points on a track are this far apart, in letter units.
const STEP: f32 = 0.05;
/// How many points to look ahead and behind for a sharp turn. Further, and the
/// top of a narrow loop looks sharp.
const LOOK: usize = 3;
/// A bend tighter than this is a point, not a curve.
const SHARP: f32 = 1.5;

const CRUISE: f32 = 3.4;
const SLOWEST: f32 = 1.5;
const FASTEST: f32 = 7.5;
const GRAVITY: f32 = 7.0;
const FLIP: f32 = 0.34;
const BOUNCE: f32 = 0.16;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Turn {
    /// Up to a tip: hang, turn a somersault, and drop.
    Flip,
    /// Down to a point: squash, and spring back up.
    Bounce,
}

/// Points evenly spaced along a line.
pub fn even(line: &[Vec2], step: f32) -> Vec<Vec2> {
    let Some(&first) = line.first() else {
        return Vec::new();
    };
    let mut out = vec![first];
    let mut owed = step;
    for pair in line.windows(2) {
        let (mut a, b) = (pair[0], pair[1]);
        while a.distance(b) >= owed {
            a = a.move_towards(b, owed);
            out.push(a);
            owed = step;
        }
        owed -= a.distance(b);
    }
    out
}

pub fn length(line: &[Vec2]) -> f32 {
    line.windows(2).map(|p| p[0].distance(p[1])).sum()
}

/// Take the shake out of a line, a little.
pub fn soften(line: &[Vec2]) -> Vec<Vec2> {
    let mut out = line.to_vec();
    for i in 1..line.len().saturating_sub(1) {
        out[i] = (line[i - 1] + line[i] * 2.0 + line[i + 1]) / 4.0;
    }
    out
}

#[derive(Debug)]
pub struct Track {
    pub points: Vec<Vec2>,
    pub turns: Vec<(usize, Turn)>,
    /// How shaky the line is at each point, 0 to 1.
    pub shaky: Vec<f32>,
}

impl Track {
    pub fn new(line: &[Vec2], unit: f32) -> Self {
        let points = soften(&soften(&even(line, STEP * unit)));
        let n = points.len();
        let bend = |i: usize, k: usize| {
            if i < k || i + k >= n {
                return 0.0;
            }
            (points[i] - points[i - k]).angle_to(points[i + k] - points[i])
        };
        let mut turns: Vec<(usize, Turn)> = Vec::new();
        for i in LOOK..n.saturating_sub(LOOK) {
            let here = bend(i, LOOK).abs();
            let near = i - LOOK..=i + LOOK;
            let sharpest = near.clone().all(|j| bend(j, LOOK).abs() <= here);
            let new = turns.last().is_none_or(|(j, _)| i > j + LOOK);
            if here > SHARP && sharpest && new {
                let way_in = points[i] - points[i - LOOK];
                let turn = if way_in.y < -0.3 * way_in.length() {
                    Turn::Bounce
                } else {
                    Turn::Flip
                };
                turns.push((i, turn));
            }
        }
        // A curve bends one way; a shake bends to and fro. Points don't count.
        let pointed = |i: usize| turns.iter().any(|(t, _)| i.abs_diff(*t) <= LOOK);
        let shaky = (0..n)
            .map(|i| {
                let near = i.saturating_sub(5)..(i + 6).min(n);
                let bends: Vec<f32> = near.filter(|&j| !pointed(j)).map(|j| bend(j, 1)).collect();
                let all: f32 = bends.iter().map(|b| b.abs()).sum();
                let net: f32 = bends.iter().sum::<f32>().abs();
                ((all - net - 0.5) / 1.5).clamp(0.0, 1.0)
            })
            .collect();
        Self {
            points,
            turns,
            shaky,
        }
    }
}

enum Doing {
    Roll,
    Turn(Turn, f32),
    /// Through the air to the start of the next line.
    Hop {
        from: Vec2,
        time: f32,
        takes: f32,
    },
    Finished,
}

pub struct Ride {
    pub tracks: Vec<Track>,
    unit: f32,
    /// How much faster than usual.
    hurry: f32,
    /// Which track, and how many points along it.
    pub track: usize,
    pub along: f32,
    speed: f32,
    doing: Doing,
    pub at: Vec2,
    pub spin: f32,
    /// Stretched tall (over 1) or squashed flat (under 1).
    pub stretch: f32,
    /// How far it has come without a shake or a gap, in letter units. It
    /// trails a rainbow that grows with this.
    pub streak: f32,
    pub trail: Vec<(Vec2, f32)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RideEvent {
    Flip,
    Bounce,
    Hop,
    Rattle,
    Finished,
}

impl Ride {
    pub fn new(lines: &[Vec<Vec2>], unit: f32, from: Vec2, hurry: f32) -> Self {
        let tracks: Vec<Track> = lines
            .iter()
            .map(|l| Track::new(l, unit))
            .filter(|t| !t.points.is_empty())
            .collect();
        let doing = if tracks.is_empty() {
            Doing::Finished
        } else {
            Doing::Hop {
                from,
                time: 0.0,
                takes: 0.35,
            }
        };
        Self {
            tracks,
            unit,
            hurry,
            track: 0,
            along: 0.0,
            speed: CRUISE,
            doing,
            at: from,
            spin: 0.0,
            stretch: 1.0,
            streak: 0.0,
            trail: Vec::new(),
        }
    }

    pub fn finished(&self) -> bool {
        matches!(self.doing, Doing::Finished)
    }

    /// Whether it has gone past this point of this track.
    pub fn passed(&self, track: usize, point: usize) -> bool {
        let hopping = matches!(self.doing, Doing::Hop { .. });
        self.finished()
            || self.track > track
            || (self.track == track && !hopping && self.along >= point as f32)
    }

    pub fn tick(&mut self, dt: f32) -> Option<RideEvent> {
        let dt = dt * self.hurry;
        let event = self.go(dt);
        self.stretch += (1.0 - self.stretch) * (dt * 9.0).min(1.0);
        self.trail.push((self.at, self.streak));
        if self.trail.len() > 45 {
            self.trail.remove(0);
        }
        event
    }

    fn go(&mut self, dt: f32) -> Option<RideEvent> {
        match &mut self.doing {
            Doing::Finished => None,
            Doing::Hop { from, time, takes } => {
                *time += dt;
                let t = (*time / *takes).min(1.0);
                let to = self.tracks[self.track].points[0];
                let high = self.unit * 0.35 + from.distance(to) * 0.25;
                self.at = from.lerp(to, t) + Vec2::Y * high * 4.0 * t * (1.0 - t);
                self.spin = 0.0;
                self.stretch = 1.12;
                if t >= 1.0 {
                    self.doing = Doing::Roll;
                    self.along = 0.0;
                    self.stretch = 0.75;
                }
                None
            }
            Doing::Turn(turn, time) => {
                *time += dt;
                let (turn, time) = (*turn, *time);
                let takes = if turn == Turn::Flip { FLIP } else { BOUNCE };
                let t = (time / takes).min(1.0);
                match turn {
                    Turn::Flip => {
                        self.spin = TAU * t;
                        let (_, tip) = self.here();
                        self.at = tip + Vec2::Y * self.unit * 0.5 * t * (1.0 - t);
                    }
                    Turn::Bounce => self.stretch = 1.0 - 0.4 * (t * TAU / 2.0).sin(),
                }
                if t >= 1.0 {
                    self.spin = 0.0;
                    self.speed = match turn {
                        Turn::Flip => SLOWEST,
                        Turn::Bounce => {
                            self.stretch = 1.25;
                            (self.speed * 0.9).max(CRUISE * 1.3)
                        }
                    };
                    self.along += 1.0;
                    self.doing = Doing::Roll;
                }
                None
            }
            Doing::Roll => self.roll(dt),
        }
    }

    /// The point of the track it's at, and where that is.
    fn here(&self) -> (usize, Vec2) {
        let points = &self.tracks[self.track].points;
        let i = (self.along as usize).min(points.len() - 1);
        let next = points[(i + 1).min(points.len() - 1)];
        (i, points[i].lerp(next, self.along.fract()))
    }

    fn roll(&mut self, dt: f32) -> Option<RideEvent> {
        let track = &self.tracks[self.track];
        let last = track.points.len() - 1;
        let (i, _) = self.here();
        let way = (track.points[(i + 2).min(last)] - track.points[i.min(last.saturating_sub(1))])
            .normalize_or_zero();
        let shaky = track.shaky[i];
        self.speed += (-GRAVITY * way.y + (CRUISE - self.speed) * 1.3) * dt;
        // Always enough to get up a hill, so it can't be stranded.
        self.speed = self.speed.clamp(SLOWEST, FASTEST);
        let speed = self.speed * (1.0 - 0.45 * shaky);
        let before = self.along;
        self.along = (before + speed * dt / STEP).min(last as f32);
        self.streak += speed * dt;

        let tip = track.turns.iter().find(|(at, _)| {
            let at = *at as f32;
            before < at && at <= self.along
        });
        if let Some(&(at, turn)) = tip {
            self.along = at as f32;
            self.at = self.here().1;
            self.doing = Doing::Turn(turn, 0.0);
            return Some(match turn {
                Turn::Flip => RideEvent::Flip,
                Turn::Bounce => RideEvent::Bounce,
            });
        }
        self.at = self.here().1;
        if self.along >= last as f32 {
            if self.track + 1 == self.tracks.len() {
                self.doing = Doing::Finished;
                return Some(RideEvent::Finished);
            }
            let to = self.tracks[self.track + 1].points[0];
            let far = self.at.distance(to) / self.unit;
            self.track += 1;
            self.along = 0.0;
            self.streak = 0.0;
            self.doing = Doing::Hop {
                from: self.at,
                time: 0.0,
                takes: 0.28 + 0.12 * far,
            };
            return Some(RideEvent::Hop);
        }
        if shaky > 0.35 {
            self.streak = 0.0;
            // A rattle from side to side.
            self.at += way.perp() * (self.along * 2.5).sin() * shaky * self.unit * 0.05;
            return Some(RideEvent::Rattle);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::letters::{Style, layout};

    fn turns(text: &str, style: Style) -> Vec<Turn> {
        layout(text, style)
            .strokes
            .iter()
            .flat_map(|s| Track::new(s, 1.0).turns)
            .map(|(_, t)| t)
            .collect()
    }

    #[test]
    fn points_flip_or_bounce_and_loops_do_neither() {
        use Turn::*;
        for c in 'a'..='z' {
            eprintln!(
                "{c} {:?} / {:?}",
                turns(&c.to_string(), Style::Print),
                turns(&c.to_string(), Style::Cursive)
            );
        }
        assert_eq!(turns("i", Style::Cursive), [Flip]);
        assert_eq!(turns("e", Style::Cursive), []);
        assert_eq!(turns("l", Style::Cursive), []);
        assert_eq!(turns("r", Style::Print), [Bounce]);
        assert_eq!(turns("v", Style::Print), [Bounce]);
        assert_eq!(turns("w", Style::Print), [Bounce, Flip, Bounce]);
        assert_eq!(turns("c", Style::Print), []);
    }

    #[test]
    fn a_shaky_line_is_shaky_and_a_smooth_one_is_not() {
        for c in 'a'..='z' {
            for s in layout(&c.to_string(), Style::Cursive).strokes {
                let worst = Track::new(&s, 1.0).shaky.into_iter().fold(0.0, f32::max);
                assert!(worst < 0.35, "{c} {worst}");
            }
        }
        let shake: Vec<Vec2> = (0..60)
            .map(|i| Vec2::new(i as f32 * 0.05, if i % 4 < 2 { 0.06 } else { 0.0 }))
            .collect();
        let shaky = Track::new(&shake, 1.0).shaky;
        assert!(shaky[30] > 0.35, "{}", shaky[30]);
    }

    #[test]
    fn the_rider_always_gets_to_the_end() {
        // Straight up, from a standing start.
        let mut ride = Ride::new(&[vec![Vec2::ZERO, Vec2::Y * 20.0]], 1.0, Vec2::ZERO, 1.0);
        for _ in 0..60 * 20 {
            ride.tick(1.0 / 60.0);
        }
        assert!(ride.finished());
    }
}
