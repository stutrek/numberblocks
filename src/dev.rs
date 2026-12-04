//! Developer helpers for testing levels without playing by hand. All are off
//! unless the environment variables are set (native builds only).
//!
//! - `NB_LEVEL=3` starts on level 3 (1-based); `NB_LEVEL="Trail 17"` or
//!   `NB_LEVEL="Stair Builder"` starts on the level with that name.
//! - `NB_SCRIPT="40*R,1*r,30*RJ,..."` plays scripted input, one step per
//!   item, as `ticks*keys`. Held keys: `L` left, `R` right, `J` jump,
//!   `F` rays.
//!   One-shot presses: `j` jump, `<` `>` left/right, `r` reshape, `s` split, `m` merge,
//!   `e` actions menu, `t` switch, `z` sleep, `c` cancel. Real input is ignored while it runs.
//!   `N*@x:y` steers toward tile (x, y) for N ticks (rockets).
//! - `NB_SHOTS="60,200"` saves screenshots at those ticks into `NB_SHOT_DIR`
//!   (default: current directory) and logs the pieces.
//! - `NB_EXIT=400` quits at that tick.
//! - `NB_MENU=1` keeps the level menu open (to screenshot it).
//! - `NB_TOUCH=1` starts with the on-screen touch buttons showing.
//! - `NB_SPEED=10` runs the game clock 10 times faster. Gameplay runs in
//!   fixed ticks, so a script plays out the same, just sooner.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::game::Game;
use crate::input::{Action, Actions};
use crate::piece::{Body, Leader, Piece};

/// One scripted step: hold some keys, press some once, or steer toward a
/// tile position (`@x:y`, for testing rocket and ray flight).
#[derive(Clone, Debug)]
struct Step {
    ticks: u32,
    held: Vec<Action>,
    press: Vec<Action>,
    toward: Option<Vec2>,
}

#[derive(Resource, Default)]
pub struct DevScript {
    steps: Vec<Step>,
    step: usize,
    step_tick: u32,
    tick: u32,
    shots: Vec<u32>,
    shot_dir: String,
    exit_at: Option<u32>,
}

/// Speed up the game clock for scripted runs (`NB_SPEED`).
pub fn set_speed(mut time: ResMut<Time<Virtual>>) {
    let Some(speed) = std::env::var("NB_SPEED")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|s| *s > 0.0)
    else {
        return;
    };
    time.set_relative_speed(speed);
    // Let a slow frame catch up on all its ticks instead of dropping them.
    time.set_max_delta(std::time::Duration::from_secs_f32(0.25 * speed.max(1.0)));
}

/// `NB_LEVEL`: a level's name or number (see `Levels::find`).
pub fn start_level() -> Option<String> {
    std::env::var("NB_LEVEL").ok()
}

/// `NB_WINDOW=844x390`: the window's size in logical px, to see the game as
/// a phone would.
pub fn window_size() -> Option<(u32, u32)> {
    let text = std::env::var("NB_WINDOW").ok()?;
    let (w, h) = text.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

impl DevScript {
    /// True when a script or start level was given, so skip the menu.
    pub fn active(&self) -> bool {
        !self.steps.is_empty() || !self.shots.is_empty() || self.exit_at.is_some()
    }
}

pub fn script_from_env() -> DevScript {
    let mut s = DevScript::default();
    if let Ok(text) = std::env::var("NB_SCRIPT") {
        for item in text.split(',').map(str::trim).filter(|i| !i.is_empty()) {
            let (n, keys) = item.split_once('*').unwrap_or(("1", item));
            let n = n.parse().unwrap_or(1);
            let mut held = Vec::new();
            let toward = keys.strip_prefix('@').and_then(|xy| {
                let (x, y) = xy.split_once(':')?;
                Some(Vec2::new(x.parse().ok()?, y.parse().ok()?))
            });
            let keys = if toward.is_some() { "" } else { keys };
            let mut press = Vec::new();
            for c in keys.chars() {
                match c {
                    'L' => held.push(Action::Left),
                    'R' => held.push(Action::Right),
                    'J' => held.push(Action::Jump),
                    'F' => held.push(Action::Rays),
                    'j' => press.push(Action::Jump),
                    '<' => press.push(Action::Left),
                    '>' => press.push(Action::Right),
                    'r' => press.push(Action::Reshape),
                    's' => press.push(Action::Split),
                    'm' => press.push(Action::Merge),
                    'e' => press.push(Action::Menu),
                    't' => press.push(Action::Switch),
                    'z' => press.push(Action::Sleep),
                    'c' => press.push(Action::Cancel),
                    _ => {}
                }
            }
            s.steps.push(Step {
                ticks: n,
                held,
                press,
                toward,
            });
        }
    }
    if let Ok(text) = std::env::var("NB_SHOTS") {
        s.shots = text
            .split(',')
            .filter_map(|t| t.trim().parse().ok())
            .collect();
    }
    s.shot_dir = std::env::var("NB_SHOT_DIR").unwrap_or_else(|_| ".".into());
    s.exit_at = std::env::var("NB_EXIT").ok().and_then(|t| t.parse().ok());
    s
}

/// Runs first in each fixed tick: feeds scripted input.
pub fn play_script(
    mut script: ResMut<DevScript>,
    mut actions: ResMut<Actions>,
    leader: Query<&Body, With<Leader>>,
) {
    if script.step >= script.steps.len() {
        if !script.steps.is_empty() {
            actions.set_scripted(&[], &[]);
        }
        return;
    }
    let step = script.steps[script.step].clone();
    let first = script.step_tick == 0;
    let mut held = step.held.clone();
    if let (Some(target), Ok(body)) = (step.toward, leader.single()) {
        held.extend(autopilot(body, target * crate::physics::TILE));
    }
    actions.set_scripted(&held, if first { &step.press } else { &[] });
    script.step_tick += 1;
    if script.step_tick >= step.ticks {
        script.step += 1;
        script.step_tick = 0;
    }
}

/// Keys to steer a flying piece's centre toward `target` (pixels): aim for a
/// velocity proportional to the distance and push toward it.
fn autopilot(body: &Body, target: Vec2) -> Vec<Action> {
    let d = target - body.rect.center();
    let want = (d * 2.0).clamp(Vec2::splat(-220.0), Vec2::splat(220.0));
    let mut keys = Vec::new();
    if body.vel.x < want.x - 20.0 {
        keys.push(Action::Right);
    } else if body.vel.x > want.x + 20.0 {
        keys.push(Action::Left);
    }
    if body.vel.y < want.y {
        keys.push(Action::Jump);
    }
    keys
}

/// Runs last in each fixed tick: screenshots, logging, exit.
pub fn shots_and_exit(
    mut commands: Commands,
    mut script: ResMut<DevScript>,
    game: Res<Game>,
    pieces: Query<(&Piece, &Body, Has<Leader>)>,
    planets: Query<&crate::rocket::Planet>,
    octos: Query<&crate::naughty::Octonaughty>,
    twos: Query<&crate::naughty::TerribleTwo>,
    mut exit: MessageWriter<AppExit>,
) {
    script.tick += 1;
    let t = script.tick;
    if script.shots.contains(&t) {
        let path = format!("{}/shot-{t:05}.png", script.shot_dir);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        let mut list: Vec<String> = pieces
            .iter()
            .map(|(p, b, l)| {
                let tile = b.rect.min / crate::physics::TILE;
                format!(
                    "{}{} {}x{} at ({:.1},{:.1}){}",
                    if l { "*" } else { "" },
                    p.value,
                    p.shape.cols,
                    p.shape.rows,
                    tile.x,
                    tile.y,
                    if p.parked { " parked" } else { "" }
                )
            })
            .collect();
        list.sort();
        let visited = planets.iter().filter(|p| p.visited).count();
        let planets = if planets.is_empty() {
            String::new()
        } else {
            format!(" planets {visited}/{}", planets.iter().count())
        };
        // Octonaughty (his number) and his Terrible Twos (where they are).
        let mut naughty: Vec<String> = octos
            .iter()
            .map(|o| format!("octo {}", o.twos * 2))
            .collect();
        naughty.extend(twos.iter().map(|w| {
            let tile = w.rect.min / crate::physics::TILE;
            format!("two at ({:.1},{:.1})", tile.x, tile.y)
        }));
        let naughty = if naughty.is_empty() {
            String::new()
        } else {
            format!(" [{}]", naughty.join(", "))
        };
        // A race's result reads like found blocks: made / star number.
        let (found, hidden) = game
            .race
            .map_or((game.found, game.hidden), |r| (r.made, r.star));
        info!(
            "tick {t}: level {} {:?}{planets} found {found}/{hidden} pieces: {}{naughty}",
            game.index + 1,
            game.phase,
            list.join(" | ")
        );
    }
    if script.exit_at == Some(t) {
        exit.write(AppExit::Success);
        // On macOS a clean shutdown sometimes hangs (window, GPU or audio
        // teardown), leaving a "not responding" app that a script waits on
        // forever. Give it a moment to save screenshots and close, then go.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(3));
            std::process::exit(0);
        });
    }
}
