//! Which levels have been finished, kept between plays: a small file on
//! desktop, browser storage on the web.

use std::collections::BTreeSet;

use bevy::prelude::*;
use kit::storage;

use crate::game::{Game, Levels, Phase};

/// What progress is saved under (see `kit::storage`): `~/.numberblocks-progress`
/// on desktop. Changing it loses everyone's progress.
const SAVE: &str = "numberblocks-progress";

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
        parse(&storage::read(SAVE).unwrap_or_default())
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
            storage::write(SAVE, &format(self));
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
        let all = game.all_found();
        if !progress.is_done(name) || (all && !progress.found_all(name)) {
            progress.finish(name, all);
        }
        let next = progress.trail_frontier();
        if next > levels.trail_len() {
            levels.extend_trail(next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_names() {
        let p = Progress {
            done: ["Hello One", "Blast Off"].map(String::from).into(),
            all_found: ["Blast Off"].map(String::from).into(),
        };
        let back = parse(&format(&p));
        assert_eq!(back.done, p.done);
        assert_eq!(back.all_found, p.all_found);
        assert!(parse("\n  \n").done.is_empty());
    }
}
