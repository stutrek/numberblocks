//! Turns mouse, touch and scripts into what the pen does, and button presses.
//! They are gathered each frame and used up by the next fixed tick. One finger
//! or pen writes at a time, so a resting hand does nothing.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::dev::Script;
use crate::game::{Game, Pen, Phase};
use crate::session::{Press, Session};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pointer {
    Mouse,
    Touch(u64),
    Script,
}

#[derive(Resource, Default)]
pub struct Input {
    /// Who is writing. A press that began on a button never writes.
    writer: Option<(Pointer, bool)>,
    pub pens: Vec<Pen>,
    pub pressed: Option<Press>,
}

impl Input {
    /// A pointer is down at `at` (world units).
    pub fn press(&mut self, who: Pointer, at: Vec2, session: &Session, game: &Game) {
        match self.writer {
            Some((writer, true)) if writer == who => self.pens.push(Pen::Move(at)),
            Some(_) => {}
            None => {
                let button = session.button_at(at, game);
                let writes = button.is_none() && !session.menu;
                self.writer = Some((who, writes));
                if button.is_some() {
                    self.pressed = button;
                }
                if writes {
                    self.pens.push(Pen::Down(at));
                }
            }
        }
    }

    pub fn lift(&mut self, who: Pointer) {
        if let Some((_, writes)) = self.writer.filter(|(w, _)| *w == who) {
            self.writer = None;
            if writes {
                self.pens.push(Pen::Up);
            }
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

    // A finger that was lifted and put down again within a frame is a new one.
    if let Some((Pointer::Touch(id), _)) = input.writer
        && touches.get_pressed(id).is_none()
    {
        if let Some(p) = touches.get_released(id).and_then(|t| world(t.position())) {
            input.press(Pointer::Touch(id), p, &session, &game);
        }
        input.lift(Pointer::Touch(id));
    }
    // A tap shorter than a frame still counts: it makes the dot on an i.
    for t in touches.iter_just_released() {
        if touches.just_pressed(t.id())
            && let Some(p) = world(t.position())
        {
            input.press(Pointer::Touch(t.id()), p, &session, &game);
            input.lift(Pointer::Touch(t.id()));
        }
    }
    for t in touches.iter() {
        if let Some(p) = world(t.position()) {
            input.press(Pointer::Touch(t.id()), p, &session, &game);
        }
    }

    let go = keys.any_just_pressed([KeyCode::Space, KeyCode::Enter]);
    if keys.just_pressed(KeyCode::Escape) {
        input.pressed = Some(Press::Menu);
    } else if session.menu && session.can_leave && keys.just_pressed(KeyCode::Backspace) {
        input.pressed = Some(Press::Leave);
    } else if session.menu && go {
        input.pressed = Some(Press::Level(session.next_up().unwrap_or(0)));
    } else if !session.menu && keys.just_pressed(KeyCode::KeyR) {
        input.pressed = Some(Press::Again);
    } else if !session.menu && go && game.phase == Phase::Complete {
        input.pressed = Some(Press::Next);
    } else if !session.menu && go && game.can_go() {
        input.pressed = Some(Press::Go);
    }
}
