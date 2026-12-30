//! The marker for things that go away with the level.

use bevy::prelude::*;

/// Everything that belongs to the current level; a game despawns these when
/// it loads another.
#[derive(Component)]
pub struct LevelEntity;
