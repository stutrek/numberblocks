//! Turns mouse, touch and scripts into rubs and button presses. They are
//! gathered each frame and used up by the next fixed tick.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::dev::Script;
use crate::game::{Game, Stroke};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pointer {
    Mouse,
    Touch(u64),
    Script,
}

struct Down {
    at: Vec2,
    /// Began on a button, so it doesn't rub until lifted.
    on_button: bool,
}

#[derive(Resource, Default)]
pub struct Input {
    down: HashMap<Pointer, Down>,
    pub strokes: Vec<Stroke>,
    pub restart: bool,
}

impl Input {
    /// A pointer is down at `at` (world units).
    pub fn press(&mut self, who: Pointer, at: Vec2, game: &Game) {
        if let Some(d) = self.down.get_mut(&who) {
            if !d.on_button && d.at != at {
                self.strokes.push((d.at, at));
            }
            d.at = at;
            return;
        }
        let on_button = game.is_button(at);
        if on_button {
            self.restart = true;
        } else {
            self.strokes.push((at, at));
        }
        self.down.insert(who, Down { at, on_button });
    }

    pub fn lift(&mut self, who: Pointer) {
        self.down.remove(&who);
    }
}

pub fn gather_input(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    script: Res<Script>,
    game: Res<Game>,
    mut input: ResMut<Input>,
) {
    if script.active() {
        return;
    }
    let (camera, view) = *camera;
    let world = |p: Vec2| camera.viewport_to_world_2d(view, p).ok();

    if (mouse.pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Left))
        && let Some(p) = window.cursor_position().and_then(world)
    {
        input.press(Pointer::Mouse, p, &game);
    }
    if !mouse.pressed(MouseButton::Left) {
        input.lift(Pointer::Mouse);
    }

    // Just-released ones too, so a tap shorter than a frame still counts.
    for t in touches.iter().chain(touches.iter_just_released()) {
        if let Some(p) = world(t.position()) {
            input.press(Pointer::Touch(t.id()), p, &game);
        }
    }
    input
        .down
        .retain(|who, _| !matches!(who, Pointer::Touch(id) if touches.get_pressed(*id).is_none()));

    if keys.any_just_pressed([KeyCode::KeyR, KeyCode::Space, KeyCode::Enter]) {
        input.restart = true;
    }
}
