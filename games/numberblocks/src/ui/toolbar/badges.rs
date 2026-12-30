//! The little key and gamepad-button badges on the toolbar's buttons.

use super::*;

pub(super) fn keycap(g: &mut ChildSpawnerCommands, width: f32) -> Entity {
    g.spawn((
        Node {
            min_width: px(width),
            height: px(CAP),
            padding: UiRect::horizontal(px(3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        BorderColor::all(INK),
    ))
    .id()
}

pub(super) fn key_letter(g: &mut ChildSpawnerCommands, s: &'static str) {
    let cap = keycap(g, CAP);
    g.commands().entity(cap).with_child((
        Text::new(s),
        TextFont::from_font_size(15.0),
        TextColor(INK),
    ));
}

pub(super) fn key_image(g: &mut ChildSpawnerCommands, img: Handle<Image>, w: f32, flip: bool) {
    let cap = keycap(g, w);
    let mut node = ImageNode::new(img);
    node.flip_x = flip;
    g.commands().entity(cap).with_child((
        node,
        Node {
            width: px(w - 8.0),
            height: px(CAP - 8.0),
            ..default()
        },
    ));
}

/// The key for a button, from the key map in `input`. Menu also cancels a
/// choice, and Jump confirms one.
pub(super) fn keyboard_badge(g: &mut ChildSpawnerCommands, icons: &ControlIcons, a: Action) {
    let Some(key) = crate::input::key_for(a) else {
        return;
    };
    match key {
        KeyCode::ArrowLeft => key_image(g, icons.arrow.clone(), CAP, false),
        KeyCode::ArrowRight => key_image(g, icons.arrow.clone(), CAP, true),
        KeyCode::Space => key_image(g, icons.space.clone(), 50.0, false),
        KeyCode::Tab => key_image(g, icons.tab.clone(), 38.0, false),
        k => {
            if let Some(letter) = letter(k) {
                key_letter(g, letter);
            }
        }
    }
}

/// The letter on a letter key.
fn letter(k: KeyCode) -> Option<&'static str> {
    use KeyCode::*;
    const LETTERS: [(KeyCode, &str); 26] = [
        (KeyA, "A"),
        (KeyB, "B"),
        (KeyC, "C"),
        (KeyD, "D"),
        (KeyE, "E"),
        (KeyF, "F"),
        (KeyG, "G"),
        (KeyH, "H"),
        (KeyI, "I"),
        (KeyJ, "J"),
        (KeyK, "K"),
        (KeyL, "L"),
        (KeyM, "M"),
        (KeyN, "N"),
        (KeyO, "O"),
        (KeyP, "P"),
        (KeyQ, "Q"),
        (KeyR, "R"),
        (KeyS, "S"),
        (KeyT, "T"),
        (KeyU, "U"),
        (KeyV, "V"),
        (KeyW, "W"),
        (KeyX, "X"),
        (KeyY, "Y"),
        (KeyZ, "Z"),
    ];
    LETTERS.iter().find(|l| l.0 == k).map(|l| l.1)
}

/// The gamepad button for a button, from the button map in `input`.
pub(super) fn gamepad_badge(g: &mut ChildSpawnerCommands, icons: &ControlIcons, a: Action) {
    let img = match crate::input::pad_for(a) {
        Some(GamepadButton::DPadLeft | GamepadButton::DPadRight) => icons.dpad.clone(),
        Some(GamepadButton::South) => icons.face[0].clone(),
        Some(GamepadButton::East) => icons.face[1].clone(),
        Some(GamepadButton::West) => icons.face[2].clone(),
        Some(GamepadButton::North) => icons.face[3].clone(),
        Some(GamepadButton::RightTrigger2) => icons.trigger.clone(),
        _ => return,
    };
    g.spawn((
        ImageNode::new(img),
        Node {
            width: px(CAP + 6.0),
            height: px(CAP + 6.0),
            border_radius: BorderRadius::all(px((CAP + 6.0) / 2.0)),
            ..default()
        },
        BackgroundColor(Color::WHITE),
    ));
}
