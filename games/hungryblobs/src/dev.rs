//! Plays the game from a script (native builds only). Screenshots, exit,
//! speed and window size are in `kit::dev`.
//!
//! `NB_SCRIPT` is a list of steps with commas between, in world units (y up):
//!
//! - `60*` waits 60 ticks.
//! - `30*@200:560>420:430` rubs from one point to the other over 30 ticks.
//! - `1*@896:664` taps a point.
//!
//! Real input is ignored while a script is set.

use bevy::prelude::*;
use kit::dev::Shots;

use crate::game::Game;
use crate::input::{Input, Pointer};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    ticks: u32,
    rub: Option<(Vec2, Vec2)>,
}

#[derive(Resource, Default)]
pub struct Script {
    steps: Vec<Step>,
    step: usize,
    tick: u32,
}

fn parse_step(text: &str) -> Option<Step> {
    let (ticks, what) = text.split_once('*')?;
    let point = |s: &str| {
        let (x, y) = s.split_once(':')?;
        Some(Vec2::new(x.parse().ok()?, y.parse().ok()?))
    };
    let rub = match what.strip_prefix('@') {
        Some(line) => {
            let (a, b) = line.split_once('>').unwrap_or((line, line));
            Some((point(a)?, point(b)?))
        }
        None if what.is_empty() => None,
        None => return None,
    };
    Some(Step {
        ticks: ticks.parse().ok().filter(|t| *t > 0)?,
        rub,
    })
}

impl Script {
    pub fn parse(text: &str) -> Self {
        Self {
            steps: text
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| parse_step(s).unwrap_or_else(|| panic!("NB_SCRIPT: can't read \"{s}\"")))
                .collect(),
            ..default()
        }
    }

    pub fn from_env() -> Self {
        Self::parse(&std::env::var("NB_SCRIPT").unwrap_or_default())
    }

    pub fn active(&self) -> bool {
        !self.steps.is_empty()
    }

    /// Feed in one tick of the script.
    pub fn play(&mut self, input: &mut Input, game: &Game) {
        let Some(step) = self.steps.get(self.step) else {
            input.lift(Pointer::Script);
            return;
        };
        if self.tick == 0 {
            input.lift(Pointer::Script);
        }
        if let Some((a, b)) = step.rub {
            let t = self.tick as f32 / (step.ticks - 1).max(1) as f32;
            input.press(Pointer::Script, a.lerp(b, t), game);
        }
        self.tick += 1;
        if self.tick >= step.ticks {
            self.step += 1;
            self.tick = 0;
        }
    }
}

#[derive(Resource)]
pub struct Dev(pub Shots);

/// Runs last in each fixed tick: screenshots, logging, exit.
pub fn shots_and_exit(
    mut commands: Commands,
    mut dev: ResMut<Dev>,
    game: Res<Game>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(t) = dev.0.tick(&mut commands) {
        let p = game.blob.pos;
        info!(
            "tick {t}: {:?} eaten {}/{} blob at ({:.0},{:.0}){}",
            game.phase,
            game.count_eaten(),
            game.eaten.len(),
            p.x,
            p.y,
            if game.stuck() { " stuck" } else { "" }
        );
    }
    dev.0.exit_if_due(&mut exit);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Phase;
    use crate::level::FIRST;

    fn play(text: &str, ticks: u32) -> Game {
        let mut script = Script::parse(text);
        let mut input = Input::default();
        let mut game = Game::new(&FIRST);
        for _ in 0..ticks {
            script.play(&mut input, &game);
            if std::mem::take(&mut input.restart) {
                game.restart();
            }
            game.tick(&std::mem::take(&mut input.strokes));
        }
        game
    }

    /// The solution in `tools/playtest.sh`, played without a window.
    #[test]
    fn the_level_can_be_finished() {
        let playtest = include_str!("../tools/playtest.sh");
        let line = playtest
            .lines()
            .find_map(|l| l.strip_prefix("SOLUTION=\""))
            .expect("a SOLUTION line")
            .trim_end_matches('"');
        let game = play(line, 900);
        assert_eq!(
            game.phase,
            Phase::Complete,
            "{:?} {:?}",
            game.eaten,
            game.blob
        );
    }

    #[test]
    fn a_tap_on_restart_starts_again_without_rubbing() {
        let game = play("10*@700:450>720:450,5*,3*@896:664>800:500,5*", 40);
        assert!(!game.dug);
    }

    #[test]
    #[should_panic(expected = "can't read")]
    fn a_bad_step_is_an_error() {
        Script::parse("30*@200>1:2");
    }
}
