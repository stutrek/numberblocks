//! A camera that follows the leader and stays inside the level, or on a
//! single-screen level, shows the whole level without moving. Either way it
//! frames the open area above the toolbar, which covers the bottom.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::game::Game;
use crate::physics::TILE;
use crate::piece::{Body, Leader};
use crate::ui::toolbar::ScreenLayout;

/// How many tiles tall the open area is, whatever the screen size.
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
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    layout: Res<ScreenLayout>,
    window: Single<&Window, With<PrimaryWindow>>,
    leader: Query<&Body, With<Leader>>,
    cam: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (mut cam, mut projection) = cam.into_inner();
    let level = game.level.size_px();
    let height = window.height().max(1.0);
    let open_w = window.width().max(1.0);
    // The compact layout has no bar: the buttons float over the game.
    let toolbar_h = layout.reserved_bottom();
    let open_h = (height - toolbar_h).max(1.0);
    let aspect = open_w / open_h;
    // The compact buttons stand at the sides; the level's ends may scroll in
    // under them, so a piece at either end isn't hidden behind them.
    let side = layout.side_margin();
    // How much of the world the open area shows: a fixed level is zoomed to
    // fit between the side buttons, whatever its shape.
    let view_h = if game.level.fixed_camera {
        let fit_aspect = (open_w - 2.0 * side).max(1.0) / open_h;
        level.y.max(level.x / fit_aspect)
    } else {
        VIEW_TILES * TILE
    };
    // World units per logical px; the projection covers the whole window.
    let scale = view_h / open_h;
    let window_h = height * scale;
    if let Projection::Orthographic(o) = projection.as_mut()
        && !matches!(o.scaling_mode, ScalingMode::FixedVertical { viewport_height } if viewport_height == window_h)
    {
        o.scaling_mode = ScalingMode::FixedVertical {
            viewport_height: window_h,
        };
    }
    // The open area's centre is above the window's by half the toolbar, so
    // the camera sits that much below it.
    let shift = Vec2::new(0.0, -toolbar_h / 2.0 * scale);
    if game.level.fixed_camera {
        cam.translation = (level / 2.0 + shift).extend(cam.translation.z);
        return;
    }
    let Ok(body) = leader.single() else { return };
    let view = Vec2::new(view_h * aspect, view_h);
    // Follow where the leader is drawn, not where the last tick put it, so
    // the camera glides as smoothly as the piece does.
    let drawn = body.drawn_min(fixed.overstep_fraction());
    let size = body.rect.size();
    let mut target = drawn + size / 2.0 + Vec2::new(0.0, TILE * 1.5);
    // A racer needs to see the gates coming, so look ahead.
    if game.level.kind == crate::level::LevelKind::Race {
        target.x = drawn.x + size.x + view.x * 0.15;
    }
    // How far past each end of the level the camera may look, in world units.
    let past = Vec2::new(side * scale, 0.0);
    for axis in 0..2 {
        let (lo, hi) = (-past[axis], level[axis] + past[axis]);
        target[axis] = if hi - lo <= view[axis] {
            level[axis] / 2.0
        } else {
            target[axis].clamp(lo + view[axis] / 2.0, hi - view[axis] / 2.0)
        };
    }
    let current = cam.translation.truncate() - shift;
    // Jump straight there when far away (new level, respawn).
    let next = if current.distance(target) > view.x {
        target
    } else {
        current.lerp(target, 1.0 - (-6.0 * time.delta_secs()).exp())
    };
    cam.translation = (next + shift).extend(cam.translation.z);
}
