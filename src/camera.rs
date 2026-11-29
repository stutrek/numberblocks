//! A camera that follows the leader and stays inside the level, or on a
//! single-screen level, shows the whole level without moving.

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
    cam: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (mut cam, mut projection) = cam.into_inner();
    let level = game.level.size_px();
    let aspect = window.width() / window.height().max(1.0);
    // A fixed level is zoomed to fit the window, whatever its shape.
    let view_h = if game.level.fixed_camera {
        level.y.max(level.x / aspect)
    } else {
        VIEW_TILES * TILE
    };
    if let Projection::Orthographic(o) = projection.as_mut()
        && !matches!(o.scaling_mode, ScalingMode::FixedVertical { viewport_height } if viewport_height == view_h)
    {
        o.scaling_mode = ScalingMode::FixedVertical {
            viewport_height: view_h,
        };
    }
    if game.level.fixed_camera {
        cam.translation = (level / 2.0).extend(cam.translation.z);
        return;
    }
    let Ok(body) = leader.single() else { return };
    let view = Vec2::new(view_h * aspect, view_h);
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
