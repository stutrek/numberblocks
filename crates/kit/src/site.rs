//! The way back to the site's front page, where players choose a game. The
//! front page is one folder up from each game (see `tools/build-site.sh`).
//!
//! There's nowhere to go back to on desktop, or when a game is served by
//! itself at the root (`trunk serve`), so games only show the button if
//! `has_front_page`. `NB_SITE=1` shows it on desktop, for screenshots.

use bevy::prelude::*;

use crate::paint::{Canvas, circle, rbox, v};

pub use imp::{has_front_page, leave};

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    pub fn has_front_page() -> bool {
        std::env::var("NB_SITE").is_ok()
    }

    pub fn leave() {
        bevy::log::info!("back to the front page");
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    pub fn has_front_page() -> bool {
        web_sys::window()
            .and_then(|w| w.location().pathname().ok())
            .is_some_and(|path| super::in_a_folder(&path))
    }

    pub fn leave() {
        if let Some(w) = web_sys::window() {
            let _ = w.location().set_href("../");
        }
    }
}

/// Whether a page's path is inside a folder: "/games/blobs/", not "/".
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn in_a_folder(path: &str) -> bool {
    path.matches('/').count() > 1
}

/// The button's picture, round, for both games: an arrow back to two little
/// game cards.
pub fn button_picture() -> Image {
    const BLUE: Color = Color::srgb(0.2, 0.55, 0.9);
    const INK: Color = crate::theme::INK;
    let mut c = Canvas::new(192, 192);
    let o = v(96.0, 96.0);
    c.fill(Color::WHITE, |p| circle(p, o, 94.0));
    c.fill(BLUE, |p| circle(p, o, 84.0));
    c.arrow(Color::WHITE, v(140.0, 58.0), v(48.0, 58.0), 17.0, 40.0);
    for x in [64.0, 128.0] {
        c.fill(Color::WHITE, |p| rbox(p, v(x, 118.0), v(28.0, 28.0), 9.0));
    }
    c.fill(Color::srgb(0.91, 0.15, 0.17), |p| {
        rbox(p, v(64.0, 118.0), v(19.0, 19.0), 3.0)
    });
    c.fill(Color::srgb(0.93, 0.36, 0.5), |p| {
        circle(p, v(128.0, 118.0), 20.0)
    });
    for x in [57.0, 71.0, 121.0, 135.0] {
        c.fill(Color::WHITE, |p| circle(p, v(x, 114.0), 6.0));
        c.fill(INK, |p| circle(p, v(x, 114.0), 3.0));
    }
    c.into_image()
}

#[cfg(test)]
mod tests {
    use super::in_a_folder;

    #[test]
    fn only_a_game_in_a_folder_has_a_front_page() {
        assert!(in_a_folder("/numberblocks/hungryblobs/"));
        assert!(in_a_folder("/hungryblobs/index.html"));
        assert!(!in_a_folder("/"));
        assert!(!in_a_folder("/index.html"));
    }
}
