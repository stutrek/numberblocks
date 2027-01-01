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

/// Turn the menu's page, when there's one that way.
pub const BACK: (Vec2, f32) = (Vec2::new(52.0, 360.0), 42.0);
pub const ON: (Vec2, f32) = (Vec2::new(908.0, 360.0), 42.0);

/// The size of a level's picture on the menu.
pub const TILE: Vec2 = Vec2::new(172.0, 129.0);
const COLUMNS: usize = 4;
/// How many levels are on a page of the menu. More would be too small to tap.
const PER_PAGE: usize = 16;
pub const PAGES: usize = LEVELS.len().div_ceil(PER_PAGE);

/// Which page of the menu level `i` is on.
pub fn page_of(i: usize) -> usize {
    i / PER_PAGE
}

/// The middle of level `i`'s picture on its page: four rows of four, with
/// room for buttons at both sides.
pub fn tile_at(i: usize) -> Vec2 {
    let i = i % PER_PAGE;
    Vec2::new(
        195.0 + 190.0 * (i % COLUMNS) as f32,
        612.0 - 163.0 * (i / COLUMNS) as f32,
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
    /// Turn the menu to this page.
    Page(usize),
}

#[derive(Resource, Default)]
pub struct Session {
    pub index: usize,
    /// The menu is open, and the game waits.
    pub menu: bool,
    /// Which page of it is showing.
    pub page: usize,
    /// There's a front page to go back to.
    pub can_leave: bool,
    /// Names of the levels finished. Names, not numbers, so adding or
    /// reordering levels keeps old progress.
    done: BTreeSet<String>,
}

impl Session {
    pub fn load() -> Self {
        let mut session = Self {
            menu: true,
            can_leave: kit::site::has_front_page(),
            done: parse(&storage::read(SAVE).unwrap_or_default()),
            ..default()
        };
        session.page = page_of(session.next_up().unwrap_or(0));
        session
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

    /// The pages before and after this one, if there are any.
    pub fn page_back(&self) -> Option<usize> {
        self.page.checked_sub(1)
    }

    pub fn page_on(&self) -> Option<usize> {
        Some(self.page + 1).filter(|&p| p < PAGES)
    }

    /// Open the menu at the page of the level being played.
    fn open_menu(&mut self) {
        self.menu = true;
        self.page = page_of(self.index);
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
            if let Some(page) = self.page_back().filter(|_| on(BACK)) {
                return Some(Press::Page(page));
            }
            if let Some(page) = self.page_on().filter(|_| on(ON)) {
                return Some(Press::Page(page));
            }
            return (0..LEVELS.len())
                .filter(|&i| page_of(i) == self.page)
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
            Press::Menu => self.open_menu(),
            Press::Leave => kit::site::leave(),
            Press::Next if self.index + 1 == LEVELS.len() => self.open_menu(),
            Press::Next => self.open(self.index + 1, game),
            Press::Restart => self.open(self.index, game),
            Press::Level(i) => self.open(i, game),
            Press::Page(p) => self.page = p,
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
        let mut s = Session {
            menu: true,
            ..default()
        };
        for i in 0..LEVELS.len() {
            s.page = page_of(i);
            assert_eq!(s.button_at(tile_at(i), &game), Some(Press::Level(i)));
            let edge = tile_at(i) - TILE / 2.0;
            assert!(edge.min_element() > 0.0);
        }
    }

    #[test]
    fn arrows_turn_through_every_page() {
        let mut game = Game::new(&LEVELS[0]);
        let mut s = Session {
            menu: true,
            ..default()
        };
        assert_eq!(s.button_at(BACK.0, &game), None);
        for page in 1..PAGES {
            let press = s.button_at(ON.0, &game).unwrap();
            s.press(press, &mut game);
            assert_eq!((s.page, s.menu), (page, true));
        }
        assert_eq!(s.button_at(ON.0, &game), None);
        assert_eq!(s.button_at(BACK.0, &game), Some(Press::Page(PAGES - 2)));
        // The menu opens where the level is.
        s.open(0, &mut game);
        s.press(Press::Menu, &mut game);
        assert_eq!(s.page, 0);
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
