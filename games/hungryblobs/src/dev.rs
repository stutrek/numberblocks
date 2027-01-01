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
//!
//! `NB_LEVEL=Boing` (or `NB_LEVEL=2`) starts on that level. With a script,
//! screenshots or a level set, the menu starts closed; `NB_MENU=1` keeps it
//! open.

use bevy::prelude::*;
use kit::dev::Shots;

use crate::game::Game;
use crate::input::{Input, Pointer};
use crate::level::LEVELS;
use crate::session::Session;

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
    pub fn play(&mut self, input: &mut Input, session: &Session, game: &Game) {
        let Some(step) = self.steps.get(self.step) else {
            input.lift(Pointer::Script);
            return;
        };
        if self.tick == 0 {
            input.lift(Pointer::Script);
        }
        if let Some((a, b)) = step.rub {
            let t = self.tick as f32 / (step.ticks - 1).max(1) as f32;
            input.press(Pointer::Script, a.lerp(b, t), session, game);
        }
        self.tick += 1;
        if self.tick >= step.ticks {
            self.step += 1;
            self.tick = 0;
        }
    }
}

/// `NB_LEVEL`: a level's name or its number, from 1.
pub fn start_level() -> Option<usize> {
    let want = std::env::var("NB_LEVEL").ok()?;
    let found = LEVELS
        .iter()
        .enumerate()
        .position(|(i, l)| l.name.eq_ignore_ascii_case(&want) || (i + 1).to_string() == want);
    Some(found.unwrap_or_else(|| panic!("NB_LEVEL={want}: no level by that name or number")))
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
        let p = game.blob.pos;
        info!(
            "tick {t}: {}{}: {:?} eaten {}/{} blob at ({:.0},{:.0}){}",
            game.level.name,
            if session.menu { " (menu open)" } else { "" },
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

    fn play(level: usize, text: &str, ticks: u32) -> (Session, Game) {
        run(level, Script::parse(text), ticks)
    }

    fn run(level: usize, script: Script, ticks: u32) -> (Session, Game) {
        run_with(level, script, ticks, |_| {})
    }

    /// `change` alters the level before it starts.
    fn run_with(
        level: usize,
        mut script: Script,
        ticks: u32,
        change: impl Fn(&mut Game),
    ) -> (Session, Game) {
        let mut input = Input::default();
        let mut session = Session::default();
        let mut game = Game::new(&LEVELS[0]);
        session.open(level, &mut game);
        change(&mut game);
        for _ in 0..ticks {
            script.play(&mut input, &session, &game);
            if let Some(p) = input.pressed.take() {
                session.press(p, &mut game);
            }
            let strokes = std::mem::take(&mut input.strokes);
            if !session.menu {
                game.tick(&strokes);
            }
        }
        (session, game)
    }

    /// A level's name, ticks and script from `tools/playtest.sh`.
    fn solution(name: &str) -> [&'static str; 3] {
        include_str!("../tools/playtest.sh")
            .lines()
            .filter_map(|l| l.strip_prefix("  \"")?.strip_suffix('"'))
            .filter_map(|l| <[&str; 3]>::try_from(l.split('|').collect::<Vec<_>>()).ok())
            .find(|l| l[0] == name)
            .unwrap_or_else(|| panic!("{name} has no solution in tools/playtest.sh"))
    }

    #[test]
    fn every_level_can_be_finished() {
        let mut lost = Vec::new();
        for (i, level) in LEVELS.iter().enumerate() {
            let [_, ticks, script] = solution(level.name);
            let (_, game) = play(i, script, ticks.parse().unwrap());
            if game.phase != Phase::Complete {
                lost.push(format!(
                    "{} {:?} {:?}",
                    level.name, game.eaten, game.blob.pos
                ));
            }
        }
        assert!(lost.is_empty(), "{lost:#?}");
    }

    #[test]
    fn a_tap_on_restart_starts_again_without_rubbing() {
        let (_, game) = play(0, "10*@700:450>720:450,5*,3*@896:664>800:500,5*", 40);
        assert!(!game.dug);
    }

    #[test]
    fn a_tap_on_the_menu_opens_a_level_without_rubbing() {
        let (session, game) = play(0, "2*@64:664,5*,10*@825:618>300:300,5*", 40);
        assert_eq!((session.index, session.menu), (3, false));
        assert!(!game.dug);
    }

    #[test]
    #[should_panic(expected = "can't read")]
    fn a_bad_step_is_an_error() {
        Script::parse("30*@200>1:2");
    }

    /// A picture file, 480 x 360.
    fn map(game: &Game, way: &[Vec2]) -> Vec<u8> {
        let mut data = b"P6 480 360 255\n".to_vec();
        for i in 0..480 * 360 {
            let p = Vec2::new((i % 480) as f32 + 0.5, 360.0 - (i / 480) as f32 - 0.5) * 2.0;
            let wet = game.water.as_ref().map_or(0.0, |w| w.at(p));
            let ball = |b: &crate::physics::Body| b.pos.distance(p) < b.r;
            let food = game.left().any(|c| c.distance(p) < crate::game::CRITTER_R);
            let bones = |d: &crate::dino::Sleeper| {
                let bones = d.dino.bones(d.awake.is_some());
                bones(d.dino.local(p - d.pos() + d.dino.at)) < 1.0
            };
            data.extend(if way.iter().any(|w| w.distance(p) < 2.0) {
                [255, 255, 255]
            } else if ball(&game.blob) {
                [230, 60, 110]
            } else if food {
                [60, 190, 60]
            } else if game.boulders.iter().any(|b| ball(&b.body)) {
                [150, 140, 150]
            } else if game
                .worms
                .iter()
                .any(|w| w.parts().iter().any(|q| q.distance(p) < 13.0))
            {
                [255, 150, 200]
            } else if game.dinos.iter().any(bones) {
                [255, 245, 200]
            } else if game.ground.clay_at(p).is_some() {
                [130, 60, 50]
            } else if game.ground.is_rock(p) {
                [100, 100, 150]
            } else if game.ground.sand.sample(p) > 0.5 {
                [230, 190, 110]
            } else if wet > 0.4 {
                [70, 140, 230]
            } else {
                [90, 55, 55]
            });
        }
        data
    }

    /// For designing levels: plays a script without a window and prints what
    /// happens. Uses the level's own solution without `NB_SCRIPT`.
    ///
    /// `NB_MAP=boing.ppm` paints a rough map of how it ends, with the blob's
    /// way through the level, and `NB_MAP_AT=300` one of that tick instead.
    ///
    /// NB_LEVEL=Boing cargo test -p hungryblobs trace -- --ignored --nocapture
    #[test]
    #[ignore = "prints, and checks nothing"]
    fn trace() {
        let i = start_level().unwrap_or(0);
        let text =
            std::env::var("NB_SCRIPT").unwrap_or_else(|_| solution(LEVELS[i].name)[2].to_string());
        let ticks: u32 = std::env::var("NB_TICKS").map_or(900, |t| t.parse().unwrap());
        let mut script = Script::parse(&text);
        let mut input = Input::default();
        let mut session = Session::default();
        let mut game = Game::new(&LEVELS[i]);
        session.open(i, &mut game);
        let mut way = Vec::new();
        let started = std::time::Instant::now();
        for t in 0..ticks {
            script.play(&mut input, &session, &game);
            let strokes = std::mem::take(&mut input.strokes);
            for e in game.tick(&strokes) {
                if !matches!(e, crate::game::Event::Rub(_)) {
                    println!("{t}: {e:?}");
                }
            }
            if t % 6 == 0 {
                way.push(game.blob.pos);
            }
            if std::env::var("NB_MAP_AT").is_ok_and(|at| at == t.to_string())
                && let Ok(path) = std::env::var("NB_MAP")
            {
                std::fs::write(path, map(&game, &way)).unwrap();
            }
            if t % 30 == 0 {
                let at: Vec<_> = game.left().map(|p| format!("{p:.0}")).collect();
                let wet = game.water.as_ref().map_or(0.0, |w| w.moved());
                println!(
                    "{t}: blob {:.0} left {} water {wet:.0}",
                    game.blob.pos,
                    at.join(" ")
                );
            }
        }
        if let Ok(path) = std::env::var("NB_MAP")
            && std::env::var("NB_MAP_AT").is_err()
        {
            std::fs::write(path, map(&game, &way)).unwrap();
        }
        println!("{:?}, {:?} a tick", game.phase, started.elapsed() / ticks);
    }

    /// Nothing in a level is just for show: without its trampolines, boulders,
    /// water, worms or dinosaurs, the same rubs don't finish the level.
    #[test]
    fn every_gimmick_is_needed() {
        for (i, level) in LEVELS.iter().enumerate() {
            let [_, ticks, text] = solution(level.name);
            let without = |change: &dyn Fn(&mut Game)| {
                let (_, game) = run_with(i, Script::parse(text), ticks.parse().unwrap(), change);
                assert_eq!(game.phase, Phase::Playing, "{}", level.name);
            };
            if !level.water.is_empty() {
                without(&|g| g.water = None);
            }
            if !level.worms.is_empty() {
                without(&|g| g.worms.clear());
            }
            if !level.dinos.is_empty() {
                without(&|g| g.dinos.clear());
            }
            if !level.boulders.is_empty() {
                without(&|g| g.boulders.clear());
            }
            if !level.trampolines.is_empty() {
                without(&|g| {
                    g.level = Box::leak(Box::new(crate::level::Level {
                        trampolines: &[],
                        ..*g.level
                    }));
                });
            }
        }
    }

    /// Small children don't rub exact lines: a level must still work, without
    /// putting anything right, when every rub is a bit off.
    #[test]
    fn solutions_forgive_wobbly_rubs() {
        const TRIES: u32 = 20;
        let try_level = |i: usize| {
            let level = &LEVELS[i];
            let [_, ticks, text] = solution(level.name);
            // By name, so moving a level in the list changes nothing.
            let seed =
                (level.name.bytes()).fold(7u32, |s, b| s.wrapping_mul(31).wrapping_add(b as u32));
            let mut rng = kit::rng::XorShift::new(seed);
            let mut lost = Vec::new();
            for _ in 0..TRIES {
                let mut script = Script::parse(text);
                for (a, b) in script.steps.iter_mut().filter_map(|s| s.rub.as_mut()) {
                    let tap = a == b;
                    let mut off = || Vec2::new(rng.signed(), rng.signed()) * 8.0;
                    *a += off();
                    // A tap is still a tap: down and up in one place.
                    *b = if tap { *a } else { *b + off() };
                }
                let (_, game) = run(i, script, ticks.parse::<u32>().unwrap() + 300);
                if game.phase != Phase::Complete {
                    lost.push(format!("{:.0} {:?}", game.blob.pos, game.eaten));
                }
            }
            (level.name, lost)
        };
        let results: Vec<_> = std::thread::scope(|s| {
            let runs: Vec<_> = (0..LEVELS.len())
                .map(|i| s.spawn(move || try_level(i)))
                .collect();
            runs.into_iter().map(|r| r.join().unwrap()).collect()
        });
        let bad: Vec<_> = results
            .iter()
            .filter(|(_, lost)| lost.len() as u32 * 10 > TRIES)
            .collect();
        assert!(bad.is_empty(), "lost more than 1 in 10: {bad:#?}");
    }
}
