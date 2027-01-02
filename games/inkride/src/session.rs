//! What is being written, the picture menu, where the buttons are, and what
//! has been finished (kept between plays).

use std::collections::BTreeSet;

use bevy::prelude::*;
use kit::storage;

use crate::game::{Game, Phase};
use crate::letters::Style;
use crate::levels::{Kind, Level};

/// What progress is saved under (see `kit::storage`). Changing it loses
/// everyone's progress.
const SAVE: &str = "inkride-progress";

/// Round buttons: middle and radius.
pub type Round = (Vec2, f32);
pub const HOME: Round = (Vec2::new(60.0, 660.0), 44.0);
pub const AGAIN: Round = (Vec2::new(900.0, 660.0), 44.0);
/// Once there's something to ride.
pub const GO: Round = (Vec2::new(894.0, 66.0), 50.0);
/// Once it's finished. Not where `GO` was, so tapping that twice is safe.
pub const NEXT: Round = (Vec2::new(480.0, 76.0), 64.0);
/// On the menu, back to the site's front page: away from where `HOME` was, so
/// tapping that twice doesn't leave the game.
pub const LEAVE: Round = (Vec2::new(60.0, 60.0), 44.0);

/// The menu's buttons for letters, words and sentences, and for the styles.
pub const TAB: Vec2 = Vec2::new(140.0, 92.0);
pub const STYLE: Vec2 = Vec2::new(100.0, 92.0);

pub fn tab_at(i: usize) -> Vec2 {
    Vec2::new(194.0 + 154.0 * i as f32, 656.0)
}

pub fn style_at(i: usize) -> Vec2 {
    Vec2::new(648.0 + 114.0 * i as f32, 656.0)
}

/// The middle and size of a level's tile on the menu.
pub fn tile(kind: Kind, i: usize) -> (Vec2, Vec2) {
    let (columns, step, size, top) = match kind {
        Kind::Letters => (7, Vec2::new(112.0, 130.0), Vec2::new(100.0, 116.0), 530.0),
        Kind::Words => (4, Vec2::new(200.0, 166.0), Vec2::new(184.0, 150.0), 500.0),
        Kind::Sentences => (2, Vec2::new(396.0, 166.0), Vec2::new(378.0, 150.0), 500.0),
    };
    let middle = (columns - 1) as f32 / 2.0;
    let x = 510.0 + ((i % columns) as f32 - middle) * step.x;
    (Vec2::new(x, top - (i / columns) as f32 * step.y), size)
}

/// A button the player pressed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Press {
    Menu,
    Leave,
    Again,
    Go,
    Next,
    Level(usize),
    Kind(Kind),
    Style(Style),
}

#[derive(Resource, Default)]
pub struct Session {
    pub kind: Kind,
    pub style: Style,
    pub index: usize,
    /// The menu is open, and the game waits.
    pub menu: bool,
    /// There's a front page to go back to.
    pub can_leave: bool,
    /// What's finished, such as "cursive cat": text, not numbers, so levels
    /// can be added and moved.
    done: BTreeSet<String>,
}

impl Session {
    pub fn load() -> Self {
        Self {
            menu: true,
            can_leave: kit::site::has_front_page(),
            done: storage::read(SAVE)
                .unwrap_or_default()
                .lines()
                .map(String::from)
                .collect(),
            ..default()
        }
    }

    pub fn levels(&self) -> &'static [Level] {
        self.kind.levels()
    }

    pub fn level(&self) -> &'static Level {
        &self.levels()[self.index]
    }

    fn key(&self, i: usize) -> String {
        format!("{} {}", self.style.name(), self.levels()[i].text)
    }

    pub fn is_done(&self, i: usize) -> bool {
        self.done.contains(&self.key(i))
    }

    /// The first not finished yet in this style.
    pub fn next_up(&self) -> Option<usize> {
        (0..self.levels().len()).find(|&i| !self.is_done(i))
    }

    pub fn finish(&mut self) {
        if self.done.insert(self.key(self.index)) {
            let text: String = self.done.iter().map(|n| format!("{n}\n")).collect();
            storage::write(SAVE, &text);
        }
    }

    pub fn button_at(&self, p: Vec2, game: &Game) -> Option<Press> {
        let on = |(c, r): Round| p.distance(c) < r;
        let within = |c: Vec2, size: Vec2| (p - c).abs().cmple(size / 2.0).all();
        if self.menu {
            if self.can_leave && on(LEAVE) {
                return Some(Press::Leave);
            }
            let kind = (0..3).find(|&i| within(tab_at(i), TAB));
            let style = (0..3).find(|&i| within(style_at(i), STYLE));
            let level = (0..self.levels().len()).find(|&i| {
                let (at, size) = tile(self.kind, i);
                within(at, size)
            });
            return kind
                .map(|i| Press::Kind(Kind::ALL[i]))
                .or(style.map(|i| Press::Style(Style::ALL[i])))
                .or(level.map(Press::Level));
        }
        if on(HOME) {
            Some(Press::Menu)
        } else if on(AGAIN) {
            Some(Press::Again)
        } else if game.phase == Phase::Complete && on(NEXT) {
            Some(Press::Next)
        } else if game.can_go() && on(GO) {
            Some(Press::Go)
        } else {
            None
        }
    }

    pub fn press(&mut self, press: Press, game: &mut Game) {
        match press {
            Press::Menu => self.menu = true,
            Press::Leave => kit::site::leave(),
            Press::Again => game.again(),
            Press::Go => game.go(&mut Vec::new()),
            Press::Next if self.index + 1 == self.levels().len() => self.menu = true,
            Press::Next => self.open(self.index + 1, game),
            Press::Level(i) => self.open(i, game),
            Press::Kind(kind) => self.kind = kind,
            Press::Style(style) => self.style = style,
        }
    }

    pub fn open(&mut self, i: usize, game: &mut Game) {
        self.index = i;
        self.menu = false;
        let version = game.version + 1;
        *game = Game::new(self.level().text, self.style);
        game.version += version;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tile_can_be_tapped_and_misses_the_other_buttons() {
        let game = Game::new("l", Style::Print);
        for kind in Kind::ALL {
            let s = Session {
                kind,
                menu: true,
                can_leave: true,
                ..default()
            };
            for i in 0..kind.levels().len() {
                let (at, size) = tile(kind, i);
                assert_eq!(s.button_at(at, &game), Some(Press::Level(i)));
                assert!((at - size / 2.0).min_element() > 0.0);
                let gap = (LEAVE.0 - at).abs() - size / 2.0;
                assert!(gap.max_element() > LEAVE.1, "{kind:?} {i}");
            }
            // Tapping the menu button twice does nothing.
            assert_eq!(s.button_at(HOME.0, &game), None);
        }
    }
}
