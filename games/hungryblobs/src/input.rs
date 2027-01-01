//! Turns mouse, touch and scripts into rubs and button presses. They are
//! gathered each frame and used up by the next fixed tick.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::dev::Script;
use crate::game::{Game, Phase, Stroke};
use crate::session::{Press, Session};

/// A finger that moves less than this is only tapping.
const STEADY: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pointer {
    Mouse,
    Touch(u64),
    Script,
}

struct Down {
    stroke: Stroke,
    /// Where it went down, until it has moved away.
    tap: Option<Vec2>,
    /// Began on a button or the menu, so it doesn't rub until lifted.
    on_button: bool,
}

#[derive(Resource, Default)]
pub struct Input {
    down: HashMap<Pointer, Down>,
    pub strokes: Vec<Stroke>,
    pub pressed: Option<Press>,
}

impl Input {
    /// A pointer is down at `at` (world units).
    pub fn press(&mut self, who: Pointer, at: Vec2, session: &Session, game: &Game) {
        if let Some(d) = self.down.get_mut(&who) {
            if d.stroke.to != at {
                d.stroke = d.stroke.on_to(at);
                d.tap = d.tap.filter(|t| t.distance(at) < STEADY);
                if !d.on_button {
                    self.strokes.push(d.stroke);
                }
            }
            return;
        }
        let button = session.button_at(at, game);
        let on_button = button.is_some() || session.menu;
        if button.is_some() {
            self.pressed = button;
        }
        let stroke = Stroke::start(at);
        if !on_button {
            self.strokes.push(stroke);
        }
        let tap = (!on_button).then_some(at);
        self.down.insert(
            who,
            Down {
                stroke,
                tap,
                on_button,
            },
        );
    }

    pub fn lift(&mut self, who: Pointer) {
        if let Some(at) = self.down.remove(&who).and_then(|d| d.tap) {
            self.strokes.push(Stroke::tap(at));
        }
    }
}

pub fn gather_input(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    script: Res<Script>,
    session: Res<Session>,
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
        input.press(Pointer::Mouse, p, &session, &game);
    }
    if !mouse.pressed(MouseButton::Left) {
        input.lift(Pointer::Mouse);
    }

    // Just-released ones too, so a tap shorter than a frame still counts.
    for t in touches.iter().chain(touches.iter_just_released()) {
        if let Some(p) = world(t.position()) {
            input.press(Pointer::Touch(t.id()), p, &session, &game);
        }
    }
    let gone: Vec<Pointer> = input
        .down
        .keys()
        .filter(|who| matches!(who, Pointer::Touch(id) if touches.get_pressed(*id).is_none()))
        .copied()
        .collect();
    for who in gone {
        input.lift(who);
    }

    let go = keys.any_just_pressed([KeyCode::Space, KeyCode::Enter]);
    if keys.just_pressed(KeyCode::Escape) {
        input.pressed = Some(Press::Menu);
    } else if session.menu && session.can_leave && keys.just_pressed(KeyCode::Backspace) {
        input.pressed = Some(Press::Leave);
    } else if session.menu && keys.just_pressed(KeyCode::ArrowLeft) {
        input.pressed = session.page_back().map(Press::Page);
    } else if session.menu && keys.just_pressed(KeyCode::ArrowRight) {
        input.pressed = session.page_on().map(Press::Page);
    } else if session.menu && go {
        input.pressed = Some(Press::Level(session.next_up().unwrap_or(0)));
    } else if !session.menu && keys.just_pressed(KeyCode::KeyR) {
        input.pressed = Some(Press::Restart);
    } else if !session.menu && go && game.phase == Phase::Complete {
        input.pressed = Some(Press::Next);
    }
}
