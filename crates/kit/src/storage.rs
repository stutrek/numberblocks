//! Small saved texts, kept between plays: a file in the home folder on
//! desktop, browser storage on the web. Each has a name, such as
//! "numberblocks-progress", which must be different for each game: games on
//! one site share the browser's storage. Changing a name loses what players
//! have saved under it.

pub use imp::{read, write};

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::path::PathBuf;

    /// `~/.<name>`. NB_SAVE overrides the location (the playtest uses this
    /// so it doesn't touch real progress).
    fn path(name: &str) -> Option<PathBuf> {
        if let Ok(p) = std::env::var("NB_SAVE") {
            return Some(PathBuf::from(p));
        }
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
        Some(PathBuf::from(home).join(format!(".{name}")))
    }

    pub fn read(name: &str) -> Option<String> {
        std::fs::read_to_string(path(name)?).ok()
    }

    pub fn write(name: &str, text: &str) {
        if let Some(p) = path(name)
            && let Err(e) = std::fs::write(&p, text)
        {
            bevy::log::warn!("couldn't save progress to {}: {e}", p.display());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    fn store() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn read(name: &str) -> Option<String> {
        store()?.get_item(name).ok()?
    }

    pub fn write(name: &str, text: &str) {
        if let Some(s) = store() {
            let _ = s.set_item(name, text);
        }
    }
}
