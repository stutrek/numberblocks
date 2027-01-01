//! Buried dinosaurs that wake up when the sand over their bones is gone, and
//! do their trick.

use bevy::math::{Vec2, vec2};

use crate::fossils;
use crate::sand::Ground;
use crate::worm::Trip;

/// What a dinosaur does once it's awake. Each kind is a different dinosaur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trick {
    /// A T. rex stamps its feet: all the cracked rock breaks, and every boulder
    /// is shaken loose.
    Stomp,
    /// A long-neck puts its head down and tosses whatever comes to it, always
    /// at this speed.
    Toss(Vec2),
    /// A triceratops charges along this path, which starts where it is. It
    /// leaves a tunnel, and breaks cracked rock and clay.
    Charge(&'static [Vec2]),
}

#[derive(Clone, Copy, Debug)]
pub struct Dino {
    /// The middle of it.
    pub at: Vec2,
    /// Facing right, not left.
    pub right: bool,
    pub trick: Trick,
}

impl Dino {
    /// How wide and high it is from the middle.
    pub fn half(&self) -> Vec2 {
        match self.trick {
            Trick::Stomp => vec2(104.0, 66.0),
            Trick::Toss(_) => vec2(122.0, 66.0),
            Trick::Charge(_) => vec2(100.0, 52.0),
        }
    }

    /// How far its feet are below its middle.
    pub fn feet(&self) -> f32 {
        match self.trick {
            Trick::Stomp => 64.0,
            Trick::Toss(_) => 60.0,
            Trick::Charge(_) => 50.0,
        }
    }

    /// Distance to its bones from its middle, facing left.
    pub fn bones(&self, awake: bool) -> fn(Vec2) -> f32 {
        match (self.trick, awake) {
            (Trick::Stomp, _) => fossils::rex,
            (Trick::Toss(_), false) => fossils::long_neck,
            (Trick::Toss(_), true) => fossils::long_neck_down,
            (Trick::Charge(_), _) => fossils::horned,
        }
    }

    /// Where its eye is, facing left, and how big.
    pub fn eye(&self, awake: bool) -> (Vec2, f32) {
        match (self.trick, awake) {
            (Trick::Stomp, _) => (vec2(-68.0, 48.0), 6.5),
            (Trick::Toss(_), false) => (vec2(-103.0, 53.5), 5.0),
            (Trick::Toss(_), true) => (vec2(-98.0, -38.0), 5.5),
            (Trick::Charge(_), _) => (vec2(-62.0, 3.0), 6.0),
        }
    }

    /// A place on it, facing left, in the world.
    pub fn world(&self, local: Vec2) -> Vec2 {
        self.at
            + if self.right {
                vec2(-local.x, local.y)
            } else {
                local
            }
    }

    /// The other way round.
    pub fn local(&self, world: Vec2) -> Vec2 {
        let p = world - self.at;
        if self.right { vec2(-p.x, p.y) } else { p }
    }

    /// The middle of a tossing head, and how near counts as touching it.
    pub const HEAD: (Vec2, f32) = (Vec2::new(-104.0, -42.0), 17.0);
}

/// This much of a skeleton has to be clear of sand.
pub const CLEAR: f32 = 0.75;
/// Ticks from waking up until it starts its trick.
const STRETCH: u32 = 40;
/// Ticks between stomps, and how many there are.
const STOMP: u32 = 30;
pub const STOMPS: u32 = 3;

pub struct Sleeper {
    pub dino: Dino,
    /// Places on its bones.
    bones: Vec<Vec2>,
    /// How much of it is clear of sand, 0 to 1.
    pub clear: f32,
    /// Ticks since it woke up.
    pub awake: Option<u32>,
    /// A charge, under way or over.
    pub trip: Option<Trip>,
    /// Where it was a tick ago, to draw it in between.
    pub last_pos: Vec2,
}

/// What it does in a tick.
#[derive(PartialEq, Debug)]
pub enum Act {
    Nothing,
    Wake,
    /// Which stomp this is, from 1.
    Stomp(u32),
    Charge,
}

impl Sleeper {
    pub fn new(dino: Dino) -> Self {
        const STEP: f32 = 4.0;
        let shape = dino.bones(false);
        let n = (dino.half() / STEP).as_ivec2();
        let bones = (-n.y..=n.y)
            .flat_map(|y| (-n.x..=n.x).map(move |x| vec2(x as f32, y as f32) * STEP))
            .filter(|p| shape(*p) < 1.0)
            .map(|p| dino.world(p))
            .collect();
        Self {
            dino,
            bones,
            clear: 0.0,
            awake: None,
            trip: match dino.trick {
                Trick::Charge(path) => Some(Trip::new(path, 0.0)),
                _ => None,
            },
            last_pos: dino.at,
        }
    }

    pub fn pos(&self) -> Vec2 {
        self.trip.as_ref().map_or(self.dino.at, Trip::here)
    }

    /// Has it stretched, so that it's ready?
    pub fn is_ready(&self) -> bool {
        self.awake.is_some_and(|t| t >= STRETCH)
    }

    /// The ground has changed: see how much of it is clear.
    pub fn look(&mut self, ground: &Ground) {
        let clear = self
            .bones
            .iter()
            .filter(|p| ground.solid(**p) < 0.5)
            .count();
        self.clear = clear as f32 / self.bones.len() as f32;
    }

    pub fn tick(&mut self) -> Act {
        self.last_pos = self.pos();
        let Some(t) = &mut self.awake else {
            if self.clear < CLEAR {
                return Act::Nothing;
            }
            self.awake = Some(0);
            return Act::Wake;
        };
        *t += 1;
        let t = *t;
        match self.dino.trick {
            Trick::Stomp if t >= STRETCH && (t - STRETCH).is_multiple_of(STOMP) => {
                let n = (t - STRETCH) / STOMP + 1;
                if n <= STOMPS {
                    Act::Stomp(n)
                } else {
                    Act::Nothing
                }
            }
            Trick::Charge(_)
                if t >= STRETCH && self.trip.as_ref().is_some_and(|t| !t.is_over()) =>
            {
                Act::Charge
            }
            _ => Act::Nothing,
        }
    }

    /// Whether it's in the middle of something.
    pub fn is_busy(&self) -> bool {
        match (self.awake, self.dino.trick) {
            (None, _) => false,
            (Some(t), Trick::Stomp) => t <= STRETCH + STOMP * STOMPS,
            (Some(t), Trick::Toss(_)) => t <= STRETCH,
            (Some(_), Trick::Charge(_)) => self.trip.as_ref().is_some_and(|t| !t.is_over()),
        }
    }
}
