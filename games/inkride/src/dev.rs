//! Plays the game from a script (native builds only). Screenshots, exit,
//! speed and window size are in `kit::dev`.
//!
//! `NB_SCRIPT` is a list of steps with commas between, in world units (y up):
//!
//! - `60*` waits 60 ticks.
//! - `30*@200:560>420:430` draws from one point to the other over 30 ticks.
//! - `1*@900:660` taps a point.
//! - `write` writes the word that's asked for, when it's time to. A sentence
//!   needs one for each word.
//!
//! Real input is ignored while a script is set.
//!
//! `NB_LEVEL=cat` starts there, and `NB_STYLE=cursive` (or `nib`) picks the
//! style. `NB_MENU=words` opens the menu on that page.

use std::collections::VecDeque;

use bevy::prelude::*;
use kit::dev::Shots;

use crate::game::{Game, Pen, Phase};
use crate::input::{Input, Pointer};
use crate::letters::Style;
use crate::levels::Kind;
use crate::session::Session;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Write,
    Draw(u32, Option<(Vec2, Vec2)>),
}

#[derive(Resource, Default)]
pub struct Script {
    on: bool,
    steps: VecDeque<Step>,
    tick: u32,
    writing: VecDeque<Pen>,
}

fn parse_step(text: &str) -> Option<Step> {
    if text == "write" {
        return Some(Step::Write);
    }
    let (ticks, what) = text.split_once('*')?;
    let point = |s: &str| {
        let (x, y) = s.split_once(':')?;
        Some(Vec2::new(x.parse().ok()?, y.parse().ok()?))
    };
    let draw = match what.strip_prefix('@') {
        Some(line) => {
            let (a, b) = line.split_once('>').unwrap_or((line, line));
            Some((point(a)?, point(b)?))
        }
        None if what.is_empty() => None,
        None => return None,
    };
    Some(Step::Draw(ticks.parse().ok().filter(|t| *t > 0)?, draw))
}

impl Script {
    pub fn from_env() -> Self {
        let text = std::env::var("NB_SCRIPT").unwrap_or_default();
        let steps: VecDeque<Step> = text
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| parse_step(s).unwrap_or_else(|| panic!("NB_SCRIPT: can't read \"{s}\"")))
            .collect();
        Self {
            on: !steps.is_empty(),
            steps,
            ..default()
        }
    }

    pub fn active(&self) -> bool {
        self.on
    }

    /// Feed in one tick of the script.
    pub fn play(&mut self, input: &mut Input, session: &Session, game: &Game) {
        if let Some(pen) = self.writing.pop_front() {
            input.pens.push(pen);
            return;
        }
        if self.tick == 0 {
            input.lift(Pointer::Script);
        }
        match self.steps.front().copied() {
            None => {}
            Some(Step::Write) => {
                if game.phase == Phase::Draw && game.lines.is_empty() {
                    self.writing = game.perfect(|p| p).into();
                    self.steps.pop_front();
                }
            }
            Some(Step::Draw(ticks, draw)) => {
                if let Some((a, b)) = draw {
                    let t = self.tick as f32 / (ticks - 1).max(1) as f32;
                    input.press(Pointer::Script, a.lerp(b, t), session, game);
                }
                self.tick += 1;
                if self.tick >= ticks {
                    self.tick = 0;
                    self.steps.pop_front();
                }
            }
        }
    }
}

/// Start where `NB_LEVEL`, `NB_STYLE` and `NB_MENU` say.
pub fn start(session: &mut Session, game: &mut Game, scripted: bool) {
    if let Ok(want) = std::env::var("NB_STYLE") {
        session.style = Style::ALL
            .into_iter()
            .find(|s| s.name() == want)
            .unwrap_or_else(|| panic!("NB_STYLE={want}: no style called that"));
    }
    if let Ok(want) = std::env::var("NB_LEVEL") {
        let found = Kind::ALL.into_iter().find_map(|k| {
            let i = k.levels().iter().position(|l| l.text == want)?;
            Some((k, i))
        });
        let (kind, i) = found.unwrap_or_else(|| panic!("NB_LEVEL={want}: nothing like that"));
        session.kind = kind;
        session.open(i, game);
    } else if scripted {
        session.open(0, game);
    }
    if let Ok(page) = std::env::var("NB_MENU") {
        session.menu = true;
        session.kind = match page.as_str() {
            "words" => Kind::Words,
            "sentences" => Kind::Sentences,
            _ => Kind::Letters,
        };
    }
}

#[derive(Resource)]
pub struct Dev(pub Shots);

/// Runs last in each fixed tick: screenshots, logging, exit.
pub fn shots_and_exit(
    mut commands: Commands,
    mut dev: ResMut<Dev>,
    session: Res<Session>,
    game: Res<Game>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(t) = dev.0.tick(&mut commands) {
        info!(
            "tick {t}: {} {}{}: {:?} word {} eaten {}/{}",
            game.style.name(),
            game.text,
            if session.menu { " (menu open)" } else { "" },
            game.phase,
            game.word,
            game.eaten(),
            game.treats.len(),
        );
    }
    dev.0.exit_if_due(&mut exit);
}
