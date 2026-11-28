//! Game-wide state: which level we're on, checkpoints, and modes.

use bevy::prelude::*;

use crate::level::LevelData;
use crate::physics::Solid;

#[derive(Resource)]
pub struct Levels(pub Vec<LevelData>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Playing,
    /// Reached the exit; waiting for the player to continue.
    Complete,
}

#[derive(Clone, Copy, Debug)]
pub struct Checkpoint {
    /// Bottom-centre of where to respawn.
    pub anchor: Vec2,
    pub value: u32,
}

#[derive(Resource)]
pub struct Game {
    pub index: usize,
    pub level: LevelData,
    pub phase: Phase,
    pub checkpoint: Checkpoint,
    /// While choosing how many blocks to split off: the number chosen.
    pub split_select: Option<u32>,
    /// Level to (re)load at the start of the next frame.
    pub pending_load: Option<usize>,
    pub next_order: u32,
    /// Solids that aren't tiles (closed gates), rebuilt each tick.
    pub gate_solids: Vec<Solid>,
    /// A short message for the player, and how long to show it.
    pub toast: Option<(String, f32)>,
    /// Blocks placed in this level, and how many of them were collected.
    pub hidden: u32,
    pub found: u32,
}

impl Game {
    pub fn new(levels: &Levels) -> Self {
        Self {
            index: 0,
            level: levels.0[0].clone(),
            phase: Phase::Playing,
            checkpoint: Checkpoint {
                anchor: Vec2::ZERO,
                value: 1,
            },
            split_select: None,
            pending_load: Some(0),
            next_order: 1,
            gate_solids: Vec::new(),
            toast: None,
            hidden: 0,
            found: 0,
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 3.0));
    }

    pub fn take_order(&mut self) -> u32 {
        self.next_order += 1;
        self.next_order
    }

    pub fn is_last_level(&self, levels: &Levels) -> bool {
        self.index + 1 >= levels.0.len()
    }
}
