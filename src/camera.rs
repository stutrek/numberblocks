//! A camera that follows the leader and stays inside the level.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::game::Game;
use crate::physics::TILE;
use crate::piece::{Body, Leader};

/// How many tiles tall the view is, whatever the screen size.
const VIEW_TILES: f32 = 14.0;

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: VIEW_TILES * TILE,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

pub fn follow_camera(
    time: Res<Time>,
    game: Res<Game>,
    window: Single<&Window, With<PrimaryWindow>>,
    leader: Query<&Body, With<Leader>>,
    mut cam: Single<&mut Transform, With<Camera2d>>,
) {
    let Ok(body) = leader.single() else { return };
    let view_h = VIEW_TILES * TILE;
    let view = Vec2::new(view_h * window.width() / window.height().max(1.0), view_h);
    let level = game.level.size_px();
    let mut target = body.rect.center() + Vec2::new(0.0, TILE * 1.5);
    for axis in 0..2 {
        target[axis] = if level[axis] <= view[axis] {
            level[axis] / 2.0
        } else {
            target[axis].clamp(view[axis] / 2.0, level[axis] - view[axis] / 2.0)
        };
    }
    let current = cam.translation.truncate();
    // Jump straight there when far away (new level, respawn).
    let next = if current.distance(target) > view.x {
        target
    } else {
        current.lerp(target, 1.0 - (-6.0 * time.delta_secs()).exp())
    };
    cam.translation = next.extend(cam.translation.z);
}
