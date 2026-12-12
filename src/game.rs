//! Game-wide state: which level we're on, checkpoints, and modes.

use bevy::prelude::*;

use crate::level::{LevelData, endless};
use crate::numbers::DoorRule;
use crate::physics::{Aabb, Solid};
use crate::piece::Piece;
use crate::piece::shape::Shape;
use crate::say::Say;
use crate::sound::{Sfx, Sound};

/// How long a toast stays up.
const TOAST_SECS: f32 = 3.0;
/// How soon `Game::refuse_once` says the same no again.
const REPEAT_SECS: f32 = 2.5;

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

    /// The levels the menu shows for a world: all of them, except on the
    /// Number Trail, which has just a button for the next one.
    pub fn in_menu(&self, world: u32) -> Vec<usize> {
        let all = self.in_world(world);
        if world == endless::WORLD {
            return all.last().into_iter().copied().collect();
        }
        all
    }

    /// The newest Number Trail level: the one to play next.
    pub fn trail_next(&self) -> Option<usize> {
        self.in_world(endless::WORLD).last().copied()
    }

    /// How many Number Trail levels have been made.
    pub fn trail_len(&self) -> u32 {
        self.0.iter().filter(|l| l.world == endless::WORLD).count() as u32
    }

    /// Make Number Trail levels up to level `n` (they go after every other
    /// level). Returns whether any were added.
    pub fn extend_trail(&mut self, n: u32) -> bool {
        let have = self.trail_len();
        for k in have + 1..=n {
            self.0.push(endless::generate(k));
        }
        n > have
    }

    /// Find a level by name ("Stair Builder", "Trail 17", any case) or by
    /// its number in the whole list (1-based). Trail levels are made as
    /// far as needed. Used by `NB_LEVEL`.
    pub fn find(&mut self, spec: &str) -> Option<usize> {
        let spec = spec.trim();
        if let Ok(n) = spec.parse::<usize>() {
            let made = self.0.len() - self.trail_len() as usize;
            self.extend_trail(n.saturating_sub(made) as u32);
            return (1..=self.0.len()).contains(&n).then(|| n - 1);
        }
        let words: Vec<_> = spec.split_whitespace().collect();
        if let [t, n] = words[..]
            && t.eq_ignore_ascii_case("trail")
            && let Ok(n) = n.parse::<u32>()
        {
            self.extend_trail(n);
        }
        let want = words.join(" ");
        self.0
            .iter()
            .position(|l| l.name.eq_ignore_ascii_case(&want))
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
        endless::WORLD => "Number Trail".into(),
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
    /// Solids that aren't tiles: closed gates and number doors, then
    /// Octonaughty. Rebuilt each tick: `mechanisms::plates_and_gates` clears
    /// and refills it and `naughty::octonaughty` adds to it, so that system
    /// must run after it (see the chain in `main`). Systems earlier in the
    /// tick see last tick's solids.
    pub gate_solids: Vec<Solid>,
    /// Number doors: also in `gate_solids`, but the numbers they admit walk
    /// through (see `solids_for`).
    pub doors: Vec<(Aabb, DoorRule)>,
    /// A short message for the player, and how long to show it.
    pub toast: Option<(Say, f32)>,
    /// Blocks placed in this level, and how many of them were collected.
    pub hidden: u32,
    pub found: u32,
    /// Runs of bundle blocks: bundle id -> (piece taking them, how many
    /// it has taken, what it was before the first).
    pub bundles: std::collections::HashMap<u32, (Entity, u32, u32)>,
    /// How a finished race went.
    pub race: Option<RaceResult>,
}

/// The end of a race: the number you finished as, and the number that earns
/// a gold star (0 = no star in this race).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RaceResult {
    pub made: u32,
    pub star: u32,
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
            bundles: Default::default(),
            race: None,
        }
    }

    /// Whether the level earned its gold star: every hidden block found, or
    /// a race finished at the star number or more.
    pub fn all_found(&self) -> bool {
        match self.race {
            Some(r) => r.star > 0 && r.made >= r.star,
            None => self.hidden > 0 && self.found >= self.hidden,
        }
    }

    pub fn toast(&mut self, msg: impl Into<Say>) {
        self.toast = Some((msg.into(), TOAST_SECS));
    }

    /// Say no, the way the game always does: the piece wobbles, the Nope
    /// sound plays, and a toast says why.
    pub fn refuse(&mut self, sfx: &mut Sfx, piece: &mut Piece, why: impl Into<Say>) {
        piece.wobble = 0.3;
        piece.feel(crate::piece::Mood::Oops, 1.0);
        sfx.play(Sound::Nope);
        self.toast(why);
    }

    /// `refuse`, for something the player keeps doing every tick (pushing
    /// on a door, standing on the wrong step): it says no again only once
    /// the same message has been up for a while.
    pub fn refuse_once(&mut self, sfx: &mut Sfx, piece: &mut Piece, why: impl Into<Say>) {
        let why = why.into();
        let fresh =
            matches!(&self.toast, Some((m, t)) if *m == why && *t > TOAST_SECS - REPEAT_SECS);
        if !fresh {
            self.refuse(sfx, piece, why);
        }
    }

    /// The solids in the way of a moving piece of this shape: everything in
    /// `gate_solids` except number doors that let it through.
    pub fn solids_for(&self, shape: Shape) -> Vec<Solid> {
        self.gate_solids
            .iter()
            .filter(|s| {
                !self
                    .doors
                    .iter()
                    .any(|(r, rule)| *r == s.rect && rule.admits(shape))
            })
            .copied()
            .collect()
    }

    /// A number door that won't let `value` through, lying across the way
    /// between two x positions at height `y`.
    pub fn door_between(&self, shape: Shape, x0: f32, x1: f32, y: f32) -> Option<DoorRule> {
        let (lo, hi) = (x0.min(x1), x0.max(x1));
        self.doors
            .iter()
            .find(|(r, rule)| {
                !rule.admits(shape)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{EMBEDDED_PROJECT, parse_project};

    #[test]
    fn trail_grows_after_the_made_levels() {
        let mut levels = Levels(parse_project(EMBEDDED_PROJECT).unwrap());
        let made = levels.0.len();
        assert!(levels.extend_trail(3));
        assert!(!levels.extend_trail(2), "never shrinks or repeats");
        assert_eq!(levels.0.len(), made + 3);
        assert_eq!(levels.0[made + 2].name, "Trail 3");
        assert_eq!(levels.place(made + 2), 3);
        assert_eq!(*levels.worlds().last().unwrap(), endless::WORLD);
        // The menu shows only the next one.
        levels.extend_trail(20);
        let shown = levels.in_menu(endless::WORLD);
        assert_eq!(shown, vec![levels.0.len() - 1]);
        assert_eq!(levels.trail_next(), Some(levels.0.len() - 1));
        assert_eq!(levels.0[shown[0]].name, "Trail 20");
    }

    #[test]
    fn refuse_once_waits_before_saying_it_again() {
        let levels = Levels(parse_project(EMBEDDED_PROJECT).unwrap());
        let mut game = Game::new(&levels);
        let mut piece = Piece::new(3, crate::piece::shape::default_shape(3), 0);
        let mut sfx = Sfx::default();
        game.refuse_once(&mut sfx, &mut piece, "no");
        assert!(piece.wobble > 0.0);
        piece.wobble = 0.0;
        game.refuse_once(&mut sfx, &mut piece, "no");
        assert_eq!(piece.wobble, 0.0, "same message, too soon");
        game.refuse_once(&mut sfx, &mut piece, "a different no");
        assert!(piece.wobble > 0.0, "a new reason is said at once");
        piece.wobble = 0.0;
        game.toast = Some(("no".into(), TOAST_SECS - REPEAT_SECS - 0.1));
        game.refuse_once(&mut sfx, &mut piece, "no");
        assert!(piece.wobble > 0.0, "said again after a while");
    }

    #[test]
    fn find_levels_by_name_or_number() {
        let mut levels = Levels(parse_project(EMBEDDED_PROJECT).unwrap());
        let made = levels.0.len();
        assert_eq!(levels.find("1"), Some(0));
        assert_eq!(levels.find("stair  builder"), levels.find("Stair Builder"));
        assert!(levels.find("Stair Builder").is_some());
        assert_eq!(levels.find("Trail 5"), Some(made + 4));
        assert_eq!(levels.find(&(made + 9).to_string()), Some(made + 8));
        assert_eq!(levels.0[made + 8].name, "Trail 9");
        assert_eq!(levels.find("No Such Level"), None);
        assert_eq!(levels.find("0"), None);
    }

    /// `tools/playtest.sh` has a solution for every hand-made level.
    #[test]
    fn every_made_level_has_a_playtest() {
        let script = include_str!("../tools/playtest.sh");
        for l in parse_project(EMBEDDED_PROJECT).unwrap() {
            assert!(
                script.contains(&format!("\"{}|", l.name)),
                "tools/playtest.sh has no solution for {}",
                l.name
            );
        }
    }
}
