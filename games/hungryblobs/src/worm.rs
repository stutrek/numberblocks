//! Following a set path and digging, as a worm does, and a charging dinosaur.

use bevy::math::Vec2;

/// Something on its way along a path.
#[derive(Clone)]
pub struct Trip {
    path: &'static [Vec2],
    /// How far along it is, in units.
    gone: f32,
}

impl Trip {
    pub fn new(path: &'static [Vec2], gone: f32) -> Self {
        Self { path, gone }
    }

    fn long(&self) -> f32 {
        self.path.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// The place this far along, or at the path's end.
    pub fn at(&self, mut far: f32) -> Vec2 {
        for w in self.path.windows(2) {
            let long = w[0].distance(w[1]);
            if far < long {
                return w[0].lerp(w[1], far.max(0.0) / long);
            }
            far -= long;
        }
        self.path[self.path.len() - 1]
    }

    pub fn here(&self) -> Vec2 {
        self.at(self.gone)
    }

    /// Where it will be this much further on.
    pub fn next(&self, far: f32) -> Vec2 {
        self.at(self.gone + far)
    }

    pub fn go(&mut self, far: f32) {
        self.gone += far;
    }

    pub fn gone(&self) -> f32 {
        self.gone
    }

    pub fn is_over(&self) -> bool {
        self.gone >= self.long()
    }

    /// Places every `gap` units along the whole path, with how far along
    /// each is.
    pub fn dots(&self, gap: f32) -> Vec<(f32, Vec2)> {
        (0..=(self.long() / gap) as u32)
            .map(|i| i as f32 * gap)
            .map(|far| (far, self.at(far)))
            .collect()
    }
}

/// A sleepy worm. Once it's touched, it munches its way to the path's end.
pub struct Worm {
    pub trip: Trip,
    pub awake: bool,
}

impl Worm {
    /// How long it is. It lies along the start of its path.
    pub const LONG: f32 = 72.0;
    /// How wide its body is, from the middle.
    pub const R: f32 = 13.0;

    pub fn new(path: &'static [Vec2]) -> Self {
        Self {
            trip: Trip::new(path, Self::LONG),
            awake: false,
        }
    }

    /// Parts of it, from the head back.
    pub fn parts(&self) -> [Vec2; Self::PARTS] {
        std::array::from_fn(|i| {
            let back = Self::LONG * i as f32 / (Self::PARTS - 1) as f32;
            self.trip.at(self.trip.gone() - back)
        })
    }
    pub const PARTS: usize = 6;
}
