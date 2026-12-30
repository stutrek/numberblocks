//! The window and Bevy plugins every game starts with.

use bevy::app::PluginGroupBuilder;
use bevy::prelude::*;

/// Bevy's default plugins, with a window called `title`, of `size` logical
/// px if given (native only: on the web the game fills the browser window).
pub fn default_plugins(title: &str, size: Option<(u32, u32)>) -> PluginGroupBuilder {
    DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: title.into(),
            resolution: size.map_or_else(default, |(w, h)| (w, h).into()),
            // On the web, fill the browser window and leave touch to us.
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            ..default()
        }),
        ..default()
    })
}
