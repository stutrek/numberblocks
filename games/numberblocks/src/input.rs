//! Turns keyboard, gamepad and touch into one set of game actions, so the
//! game logic never cares which device was used.

use std::collections::HashSet;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::ui::toolbar::{self, ButtonLayout};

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

/// Whether the player is using touch: key badges are hidden then. The first
/// touch turns it on, F1 toggles it, and `NB_TOUCH` starts with it on.
#[derive(Resource, Default)]
pub struct TouchUi {
    pub enabled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Device {
    #[default]
    Keyboard,
    Gamepad,
}

/// The device used last, keyboard or gamepad, so badges can show its keys.
#[derive(Resource, Default)]
pub struct LastDevice(pub Device);

/// How far the left stick goes before it counts as Left or Right.
const STICK: f32 = 0.4;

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

/// What the player can do on the level menu. The menu runs every frame,
/// not on the game's fixed tick, so these are read straight from this
/// frame's presses (`MenuInput`) rather than latched like `Actions`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuAction {
    PrevWorld,
    NextWorld,
    ScrollUp,
    ScrollDown,
    /// The nth level on this page (0-based), from the number keys.
    Pick(usize),
    /// Carry on playing.
    Play,
    /// Leave for the site's front page, to choose another game.
    Leave,
    /// Open the menu from a level.
    Open,
    /// Open the menu from a level, unless a chooser is open: then it
    /// cancels the choice instead (as `Action::Cancel`).
    Back,
}

const MENU_KEYS: &[(KeyCode, MenuAction)] = &[
    (KeyCode::ArrowLeft, MenuAction::PrevWorld),
    (KeyCode::ArrowRight, MenuAction::NextWorld),
    (KeyCode::ArrowUp, MenuAction::ScrollUp),
    (KeyCode::ArrowDown, MenuAction::ScrollDown),
    (KeyCode::Digit1, MenuAction::Pick(0)),
    (KeyCode::Digit2, MenuAction::Pick(1)),
    (KeyCode::Digit3, MenuAction::Pick(2)),
    (KeyCode::Digit4, MenuAction::Pick(3)),
    (KeyCode::Digit5, MenuAction::Pick(4)),
    (KeyCode::Digit6, MenuAction::Pick(5)),
    (KeyCode::Digit7, MenuAction::Pick(6)),
    (KeyCode::Digit8, MenuAction::Pick(7)),
    (KeyCode::Digit9, MenuAction::Pick(8)),
    (KeyCode::Enter, MenuAction::Play),
    (KeyCode::Space, MenuAction::Play),
    (KeyCode::Escape, MenuAction::Back),
    (KeyCode::Backspace, MenuAction::Leave),
];

const MENU_PAD: &[(GamepadButton, MenuAction)] = &[
    (GamepadButton::DPadLeft, MenuAction::PrevWorld),
    (GamepadButton::DPadRight, MenuAction::NextWorld),
    (GamepadButton::DPadUp, MenuAction::ScrollUp),
    (GamepadButton::DPadDown, MenuAction::ScrollDown),
    (GamepadButton::South, MenuAction::Play),
    (GamepadButton::Start, MenuAction::Open),
    (GamepadButton::Select, MenuAction::Leave),
];

/// The menu actions pressed this frame.
#[derive(Resource, Default)]
pub struct MenuInput(HashSet<MenuAction>);

impl MenuInput {
    pub fn pressed(&self, a: MenuAction) -> bool {
        self.0.contains(&a)
    }
}

/// The main key for an action (its first in `KEYS`), for badges.
pub fn key_for(a: Action) -> Option<KeyCode> {
    KEYS.iter().find(|k| k.1 == a).map(|k| k.0)
}

/// The main gamepad button for an action (its first in `PAD`), for badges.
pub fn pad_for(a: Action) -> Option<GamepadButton> {
    PAD.iter().find(|p| p.1 == a).map(|p| p.0)
}

pub fn gather_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut touch_ui: ResMut<TouchUi>,
    buttons: ButtonLayout,
    menu: Res<crate::ui::menu::MenuOpen>,
    mut actions: ResMut<Actions>,
    mut menu_input: ResMut<MenuInput>,
    mut last: ResMut<LastDevice>,
) {
    if keys.get_just_pressed().next().is_some() {
        last.0 = Device::Keyboard;
    }
    if gamepads
        .iter()
        .any(|p| p.get_just_pressed().next().is_some() || p.left_stick().x.abs() > STICK)
    {
        last.0 = Device::Gamepad;
    }
    menu_input.0 = MENU_KEYS
        .iter()
        .filter(|(k, _)| keys.just_pressed(*k))
        .map(|(_, a)| *a)
        .chain(gamepads.iter().flat_map(|pad| {
            MENU_PAD
                .iter()
                .filter(|(b, _)| pad.just_pressed(*b))
                .map(|(_, a)| *a)
        }))
        .collect();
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
        if x < -STICK {
            held.insert(Action::Left);
        }
        if x > STICK {
            held.insert(Action::Right);
        }
    }

    // Touches and the mouse press the toolbar buttons. The first touch
    // hides the key badges on them.
    if touches.iter().next().is_some() {
        touch_ui.enabled = true;
    }
    if keys.just_pressed(KeyCode::F1) {
        touch_ui.enabled = !touch_ui.enabled;
    }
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
        if let Some(a) = toolbar::hit(&buttons, p) {
            held.insert(a);
            if just {
                pressed.insert(a);
            }
        }
    }

    actions.held = held;
    actions.pressed.extend(pressed);
}

pub fn clear_presses(mut actions: ResMut<Actions>) {
    actions.clear_presses();
}
