//! Developer helpers for running a game without a person at the keyboard.
//! All are off unless the environment variables are set (native builds only).
//!
//! - `NB_SHOTS="60,200"` saves screenshots at those ticks into `NB_SHOT_DIR`
//!   (default: current directory).
//! - `NB_EXIT=400` quits at that tick.
//! - `NB_SPEED=10` runs the game clock 10 times faster. Gameplay runs in
//!   fixed ticks, so a script plays out the same, just sooner.
//! - `NB_WINDOW=844x390` sets the window's size.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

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

/// `NB_WINDOW=844x390`: the window's size in logical px, to see the game as
/// a phone would.
pub fn window_size() -> Option<(u32, u32)> {
    let text = std::env::var("NB_WINDOW").ok()?;
    let (w, h) = text.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

/// Counts fixed ticks, and takes screenshots and quits at the ticks asked for.
#[derive(Default)]
pub struct Shots {
    tick: u32,
    shots: Vec<u32>,
    dir: String,
    exit_at: Option<u32>,
}

impl Shots {
    pub fn from_env() -> Self {
        Self {
            tick: 0,
            shots: std::env::var("NB_SHOTS").map_or_else(
                |_| Vec::new(),
                |text| {
                    text.split(',')
                        .filter_map(|t| t.trim().parse().ok())
                        .collect()
                },
            ),
            dir: std::env::var("NB_SHOT_DIR").unwrap_or_else(|_| ".".into()),
            exit_at: std::env::var("NB_EXIT").ok().and_then(|t| t.parse().ok()),
        }
    }

    /// True when screenshots or an exit were asked for.
    pub fn active(&self) -> bool {
        !self.shots.is_empty() || self.exit_at.is_some()
    }

    /// Call once at the end of each fixed tick. Takes a screenshot if one is
    /// due, and then returns the tick so the game can log what's going on.
    pub fn tick(&mut self, commands: &mut Commands) -> Option<u32> {
        self.tick += 1;
        let t = self.tick;
        if !self.shots.contains(&t) {
            return None;
        }
        let path = format!("{}/shot-{t:05}.png", self.dir);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        Some(t)
    }

    /// Quit if this is the tick to. Call after `tick` and any logging.
    pub fn exit_if_due(&self, exit: &mut MessageWriter<AppExit>) {
        if self.exit_at != Some(self.tick) {
            return;
        }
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
