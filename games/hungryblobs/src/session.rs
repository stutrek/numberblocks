//! Which level is being played, the picture menu, the buttons, and which
//! levels have been finished (kept between plays).

use std::collections::BTreeSet;

use bevy::prelude::*;
use kit::storage;

use crate::game::{Game, Phase};
use crate::level::{LEVELS, Level};

/// What progress is saved under (see `kit::storage`). Changing it loses
/// everyone's progress.
const SAVE: &str = "hungryblobs-progress";

/// Round buttons: middle and radius. These two are always there, in the sky.
pub const HOME: (Vec2, f32) = (Vec2::new(64.0, 664.0), 46.0);
pub const RESTART: (Vec2, f32) = (Vec2::new(896.0, 664.0), 46.0);
/// These two come up once every critter is eaten.
pub const AGAIN: (Vec2, f32) = (Vec2::new(340.0, 380.0), 75.0);
pub const NEXT: (Vec2, f32) = (Vec2::new(570.0, 380.0), 105.0);

/// On the menu, back to the site's front page. It's away from where `HOME`
/// was, so tapping that twice doesn't leave the game.
pub const LEAVE: (Vec2, f32) = (Vec2::new(56.0, 64.0), 46.0);

/// The size of a level's picture on the menu.
pub const TILE: Vec2 = Vec2::new(184.0, 138.0);
const COLUMNS: usize = 4;

/// The middle of level `i`'s picture on the menu: four rows of four,
/// with room for `LEAVE` on their left.
pub fn tile_at(i: usize) -> Vec2 {
    Vec2::new(
        212.0 + 205.0 * (i % COLUMNS) as f32,
        607.5 - 165.0 * (i / COLUMNS) as f32,
    )
}

/// A button the player pressed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Press {
    Menu,
    /// Back to the front page, to choose another game.
    Leave,
    Restart,
    Next,
    Level(usize),
}

#[derive(Resource, Default)]
pub struct Session {
    pub index: usize,
    /// The menu is open, and the game waits.
    pub menu: bool,
    /// There's a front page to go back to.
    pub can_leave: bool,
    /// Names of the levels finished. Names, not numbers, so adding or
    /// reordering levels keeps old progress.
    done: BTreeSet<String>,
}

impl Session {
    pub fn load() -> Self {
        Self {
            menu: true,
            can_leave: kit::site::has_front_page(),
            done: parse(&storage::read(SAVE).unwrap_or_default()),
            ..default()
        }
    }

    pub fn level(&self) -> &'static Level {
        &LEVELS[self.index]
    }

    pub fn is_done(&self, i: usize) -> bool {
        self.done.contains(LEVELS[i].name)
    }

    /// The first level not finished yet.
    pub fn next_up(&self) -> Option<usize> {
        (0..LEVELS.len()).find(|&i| !self.is_done(i))
    }

    /// Remember that this level is finished.
    pub fn finish(&mut self) {
        if self.done.insert(self.level().name.into()) {
            storage::write(SAVE, &format(&self.done));
        }
    }

    /// The button at `p`, if there's one.
    pub fn button_at(&self, p: Vec2, game: &Game) -> Option<Press> {
        let on = |(c, r): (Vec2, f32)| p.distance(c) < r;
        if self.menu {
            if self.can_leave && on(LEAVE) {
                return Some(Press::Leave);
            }
            return (0..LEVELS.len())
                .find(|&i| (p - tile_at(i)).abs().cmple(TILE / 2.0).all())
                .map(Press::Level);
        }
        let won = game.phase == Phase::Complete;
        if on(HOME) {
            Some(Press::Menu)
        } else if on(RESTART) || (won && on(AGAIN)) {
            Some(Press::Restart)
        } else if won && on(NEXT) {
            Some(Press::Next)
        } else {
            None
        }
    }

    pub fn press(&mut self, press: Press, game: &mut Game) {
        match press {
            Press::Menu => self.menu = true,
            Press::Leave => kit::site::leave(),
            Press::Next if self.index + 1 == LEVELS.len() => self.menu = true,
            Press::Next => self.open(self.index + 1, game),
            Press::Restart => self.open(self.index, game),
            Press::Level(i) => self.open(i, game),
        }
    }

    pub fn open(&mut self, i: usize, game: &mut Game) {
        self.index = i;
        self.menu = false;
        *game = Game::new(self.level());
    }
}

/// One level name per line.
fn parse(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

fn format(done: &BTreeSet<String>) -> String {
    done.iter().map(|n| format!("{n}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_round_trips() {
        let done: BTreeSet<String> = ["Boing", "First Roll"].map(String::from).into();
        assert_eq!(parse(&format(&done)), done);
        assert!(parse("\n  \n").is_empty());
    }

    #[test]
    fn every_level_has_its_own_tile_on_screen() {
        let game = Game::new(&LEVELS[0]);
        let s = Session {
            menu: true,
            ..default()
        };
        for i in 0..LEVELS.len() {
            assert_eq!(s.button_at(tile_at(i), &game), Some(Press::Level(i)));
            let edge = tile_at(i) - TILE / 2.0;
            assert!(edge.min_element() > 0.0);
        }
    }

    #[test]
    fn leaving_needs_a_front_page_and_is_not_under_another_button() {
        let game = Game::new(&LEVELS[0]);
        let mut s = Session {
            menu: true,
            ..default()
        };
        assert_eq!(s.button_at(LEAVE.0, &game), None);
        s.can_leave = true;
        assert_eq!(s.button_at(LEAVE.0, &game), Some(Press::Leave));
        // Tapping the menu button twice stays in the game.
        assert_eq!(s.button_at(HOME.0, &game), None);
        for i in 0..LEVELS.len() {
            let gap = (LEAVE.0 - tile_at(i)).abs() - TILE / 2.0;
            assert!(gap.max_element() > LEAVE.1);
        }
        s.menu = false;
        assert_eq!(s.button_at(LEAVE.0, &game), None);
    }

    #[test]
    fn next_goes_on_and_ends_at_the_menu() {
        let mut game = Game::new(&LEVELS[0]);
        let mut s = Session::default();
        // No next button until the level is finished.
        assert_eq!(s.button_at(NEXT.0, &game), None);
        game.phase = Phase::Complete;
        assert_eq!(s.button_at(NEXT.0, &game), Some(Press::Next));
        for (i, level) in LEVELS.iter().enumerate().skip(1) {
            s.press(Press::Next, &mut game);
            assert_eq!((s.index, s.menu), (i, false));
            assert_eq!(game.level.name, level.name);
        }
        s.press(Press::Next, &mut game);
        assert!(s.menu);
    }
}
