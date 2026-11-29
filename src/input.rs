//! Turns keyboard, gamepad and touch into one set of game actions, so the
//! game logic never cares which device was used.

use std::collections::HashSet;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::ui::touch::{TouchButtons, TouchUi};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Left,
    Right,
    Jump,
    Reshape,
    Split,
    Merge,
    /// Open the menu of things the piece you control can do.
    Menu,
    /// Hand control to the next piece.
    Switch,
    /// Make the piece you control fall asleep where it is.
    Sleep,
    /// Hold to fly on your own rays (rays levels).
    Rays,
    Cancel,
    /// Native only: reload levels from disk (F5).
    Reload,
    /// Debug: skip to the next level (N).
    SkipLevel,
}

/// What the player is doing this frame. `held` is the live state; presses
/// are latched until a fixed-timestep tick consumes them with `take`.
#[derive(Resource, Default)]
pub struct Actions {
    held: HashSet<Action>,
    pressed: HashSet<Action>,
}

impl Actions {
    pub fn held(&self, a: Action) -> bool {
        self.held.contains(&a)
    }

    /// True once per press.
    pub fn take(&mut self, a: Action) -> bool {
        self.pressed.remove(&a)
    }

    /// Horizontal direction: -1, 0 or 1.
    pub fn dir(&self) -> f32 {
        (self.held(Action::Right) as i32 - self.held(Action::Left) as i32) as f32
    }

    /// Replace input with scripted input (see `dev.rs`).
    pub fn set_scripted(&mut self, held: &[Action], pressed: &[Action]) {
        self.held = held.iter().copied().collect();
        self.pressed = pressed.iter().copied().collect();
    }

    /// Was `a` pressed and not yet taken (without taking it).
    pub fn is_pressed(&self, a: Action) -> bool {
        self.pressed.contains(&a)
    }

    /// Press an action from on-screen UI (a tapped or clicked button).
    pub fn press(&mut self, a: Action) {
        self.pressed.insert(a);
    }

    pub fn clear_presses(&mut self) {
        self.pressed.clear();
    }
}

const KEYS: &[(KeyCode, Action)] = &[
    (KeyCode::ArrowLeft, Action::Left),
    (KeyCode::KeyA, Action::Left),
    (KeyCode::ArrowRight, Action::Right),
    (KeyCode::KeyD, Action::Right),
    (KeyCode::Space, Action::Jump),
    (KeyCode::ArrowUp, Action::Jump),
    (KeyCode::KeyE, Action::Menu),
    (KeyCode::Enter, Action::Menu),
    (KeyCode::Tab, Action::Switch),
    // Shortcuts for what's in the menu.
    (KeyCode::KeyR, Action::Reshape),
    (KeyCode::KeyS, Action::Split),
    (KeyCode::KeyM, Action::Merge),
    (KeyCode::KeyZ, Action::Sleep),
    (KeyCode::KeyF, Action::Rays),
    (KeyCode::ShiftLeft, Action::Rays),
    (KeyCode::Escape, Action::Cancel),
    (KeyCode::F5, Action::Reload),
    (KeyCode::KeyN, Action::SkipLevel),
];

const PAD: &[(GamepadButton, Action)] = &[
    (GamepadButton::DPadLeft, Action::Left),
    (GamepadButton::DPadRight, Action::Right),
    (GamepadButton::South, Action::Jump),
    (GamepadButton::West, Action::Menu),
    (GamepadButton::North, Action::Switch),
    (GamepadButton::RightTrigger, Action::Switch),
    (GamepadButton::East, Action::Cancel),
    (GamepadButton::RightTrigger2, Action::Rays),
    (GamepadButton::Select, Action::Cancel),
];

pub fn gather_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut touch_ui: ResMut<TouchUi>,
    buttons: Res<TouchButtons>,
    menu: Res<crate::ui::menu::MenuOpen>,
    mut actions: ResMut<Actions>,
) {
    if menu.0 {
        actions.held.clear();
        actions.pressed.clear();
        return;
    }
    let mut held = HashSet::new();
    let mut pressed = HashSet::new();

    for &(k, a) in KEYS {
        if keys.pressed(k) {
            held.insert(a);
        }
        if keys.just_pressed(k) {
            pressed.insert(a);
        }
    }

    for pad in &gamepads {
        for &(b, a) in PAD {
            if pad.pressed(b) {
                held.insert(a);
            }
            if pad.just_pressed(b) {
                pressed.insert(a);
            }
        }
        let x = pad.left_stick().x;
        if x < -0.4 {
            held.insert(Action::Left);
        }
        if x > 0.4 {
            held.insert(Action::Right);
        }
    }

    // Touch: the first touch turns the on-screen buttons on. With them on,
    // the mouse acts as a finger too, which helps when testing on desktop.
    if touches.iter().next().is_some() {
        touch_ui.enabled = true;
    }
    if keys.just_pressed(KeyCode::F1) {
        touch_ui.enabled = !touch_ui.enabled;
    }
    if touch_ui.enabled {
        let size = Vec2::new(window.width(), window.height());
        let mut points: Vec<(Vec2, bool)> = touches
            .iter()
            .map(|t| (t.position(), touches.just_pressed(t.id())))
            .collect();
        if mouse.pressed(MouseButton::Left)
            && let Some(p) = window.cursor_position()
        {
            points.push((p, mouse.just_pressed(MouseButton::Left)));
        }
        for (p, just) in points {
            if let Some(a) = buttons.hit(p, size) {
                held.insert(a);
                if just {
                    pressed.insert(a);
                }
            }
        }
    }

    actions.held = held;
    actions.pressed.extend(pressed);
}

pub fn clear_presses(mut actions: ResMut<Actions>) {
    actions.clear_presses();
}
