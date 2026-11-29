//! Game-wide state: which level we're on, checkpoints, and modes.

use bevy::prelude::*;

use crate::level::LevelData;
use crate::numbers::DoorRule;
use crate::physics::{Aabb, Solid};
use crate::piece::shape::Shape;

#[derive(Resource)]
pub struct Levels(pub Vec<LevelData>);

impl Levels {
    /// The worlds that have levels, in order.
    pub fn worlds(&self) -> Vec<u32> {
        let mut w: Vec<u32> = self.0.iter().map(|l| l.world).collect();
        w.dedup();
        w
    }

    /// The indices of a world's levels, in order.
    pub fn in_world(&self, world: u32) -> Vec<usize> {
        (0..self.0.len())
            .filter(|&i| self.0[i].world == world)
            .collect()
    }

    /// A level's place in its world, counting from 1.
    pub fn place(&self, index: usize) -> usize {
        let world = self.0[index].world;
        self.0[..index].iter().filter(|l| l.world == world).count() + 1
    }
}

/// What a world is called on the level menu.
pub fn world_name(world: u32) -> String {
    match world {
        0 => "Training Ground".into(),
        1 => "Number Meadow".into(),
        2 => "Times Towers".into(),
        3 => "Share Shore".into(),
        n => format!("World {n}"),
    }
}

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
    /// While choosing a shape: the shape picked.
    pub shape_select: Option<Shape>,
    /// While the actions menu is open: the item picked (see `menu_items`).
    pub action_menu: Option<usize>,
    /// Level to (re)load at the start of the next frame.
    pub pending_load: Option<usize>,
    pub next_order: u32,
    /// Solids that aren't tiles (closed gates, number doors), rebuilt each tick.
    pub gate_solids: Vec<Solid>,
    /// Number doors: also in `gate_solids`, but the numbers they admit walk
    /// through (see `solids_for`).
    pub doors: Vec<(Aabb, DoorRule)>,
    /// A short message for the player, and how long to show it.
    pub toast: Option<(String, f32)>,
    /// Blocks placed in this level, and how many of them were collected.
    pub hidden: u32,
    pub found: u32,
}

impl Game {
    /// Whether a chooser (split, shape or the actions menu) is open.
    pub fn choosing(&self) -> bool {
        self.split_select.is_some() || self.shape_select.is_some() || self.action_menu.is_some()
    }

    /// Close every chooser.
    pub fn close_choosers(&mut self) {
        self.split_select = None;
        self.shape_select = None;
        self.action_menu = None;
    }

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
            shape_select: None,
            action_menu: None,
            pending_load: Some(0),
            next_order: 1,
            gate_solids: Vec::new(),
            doors: Vec::new(),
            toast: None,
            hidden: 0,
            found: 0,
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 3.0));
    }

    /// The solids in the way of a moving piece worth `value`: everything in
    /// `gate_solids` except number doors that let it through.
    pub fn solids_for(&self, value: u32) -> Vec<Solid> {
        self.gate_solids
            .iter()
            .filter(|s| {
                !self
                    .doors
                    .iter()
                    .any(|(r, rule)| *r == s.rect && rule.admits(value))
            })
            .copied()
            .collect()
    }

    /// A number door that won't let `value` through, lying across the way
    /// between two x positions at height `y`.
    pub fn door_between(&self, value: u32, x0: f32, x1: f32, y: f32) -> Option<DoorRule> {
        let (lo, hi) = (x0.min(x1), x0.max(x1));
        self.doors
            .iter()
            .find(|(r, rule)| {
                !rule.admits(value)
                    && r.max.x > lo
                    && r.min.x < hi
                    && y >= r.min.y - crate::physics::TILE
                    && y < r.max.y
            })
            .map(|(_, rule)| *rule)
    }

    pub fn take_order(&mut self) -> u32 {
        self.next_order += 1;
        self.next_order
    }

    pub fn is_last_level(&self, levels: &Levels) -> bool {
        self.index + 1 >= levels.0.len()
    }
}
