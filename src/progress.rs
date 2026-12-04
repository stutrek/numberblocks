//! Which levels have been finished, kept between plays: a small file on
//! desktop, browser storage on the web.

use std::collections::BTreeSet;

use bevy::prelude::*;

use crate::game::{Game, Levels, Phase};

/// Level names that have been completed. Names, not numbers, so adding
/// or reordering levels keeps old progress.
#[derive(Resource, Default)]
pub struct Progress {
    pub done: BTreeSet<String>,
    /// Levels finished after collecting every block placed in them.
    pub all_found: BTreeSet<String>,
}

impl Progress {
    pub fn load() -> Self {
        parse(&storage::read().unwrap_or_default())
    }

    pub fn is_done(&self, name: &str) -> bool {
        self.done.contains(name)
    }

    /// The first Number Trail level not yet finished.
    pub fn trail_frontier(&self) -> u32 {
        crate::level::endless::frontier(|n| self.is_done(n))
    }

    pub fn found_all(&self, name: &str) -> bool {
        self.all_found.contains(name)
    }

    /// Mark a level finished; saves only if something is new.
    pub fn finish(&mut self, name: &str, found_all: bool) {
        let new_done = self.done.insert(name.to_string());
        let new_all = found_all && self.all_found.insert(name.to_string());
        if new_done || new_all {
            storage::write(&format(self));
        }
    }
}

/// One level name per line; a leading `*` means every block was found.
fn parse(text: &str) -> Progress {
    let mut p = Progress::default();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(name) = line.strip_prefix('*') {
            p.all_found.insert(name.to_string());
            p.done.insert(name.to_string());
        } else {
            p.done.insert(line.to_string());
        }
    }
    p
}

fn format(p: &Progress) -> String {
    p.done
        .iter()
        .map(|n| {
            let star = if p.all_found.contains(n) { "*" } else { "" };
            format!("{star}{n}\n")
        })
        .collect()
}

/// Records a level as done the moment it is completed. Finishing the newest
/// Number Trail level makes the next one.
pub fn record_completion(
    game: Res<Game>,
    mut levels: ResMut<Levels>,
    mut progress: ResMut<Progress>,
) {
    if game.is_changed() && game.phase == Phase::Complete {
        let name = &levels.0[game.index].name;
        let all = game.hidden > 0 && game.found >= game.hidden;
        if !progress.is_done(name) || (all && !progress.found_all(name)) {
            progress.finish(name, all);
        }
        let next = progress.trail_frontier();
        if next > levels.trail_len() {
            levels.extend_trail(next);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::path::PathBuf;

    /// NB_SAVE overrides the location (the playtest uses this so it
    /// doesn't touch real progress).
    fn path() -> Option<PathBuf> {
        if let Ok(p) = std::env::var("NB_SAVE") {
            return Some(PathBuf::from(p));
        }
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
        Some(PathBuf::from(home).join(".numberblocks-progress"))
    }

    pub fn read() -> Option<String> {
        std::fs::read_to_string(path()?).ok()
    }

    pub fn write(text: &str) {
        if let Some(p) = path()
            && let Err(e) = std::fs::write(&p, text)
        {
            bevy::log::warn!("couldn't save progress to {}: {e}", p.display());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    const KEY: &str = "numberblocks-progress";

    fn store() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn read() -> Option<String> {
        store()?.get_item(KEY).ok()?
    }

    pub fn write(text: &str) {
        if let Some(s) = store() {
            let _ = s.set_item(KEY, text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_names() {
        let mut p = Progress::default();
        p.done = ["Hello One", "Blast Off"].map(String::from).into();
        p.all_found = ["Blast Off"].map(String::from).into();
        let back = parse(&format(&p));
        assert_eq!(back.done, p.done);
        assert_eq!(back.all_found, p.all_found);
        assert!(parse("\n  \n").done.is_empty());
    }
}
