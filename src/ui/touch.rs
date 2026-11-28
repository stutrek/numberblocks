//! Big on-screen buttons for tablets. Touches are hit-tested by hand, not by
//! Bevy UI, so several fingers can press different buttons at once (run and
//! jump together).

use bevy::prelude::*;

use crate::input::{Action, Actions};

#[derive(Resource, Default)]
pub struct TouchUi {
    pub enabled: bool,
}

#[derive(Clone, Copy)]
enum Corner {
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Copy)]
pub struct TouchButton {
    action: Action,
    label: &'static str,
    corner: Corner,
    /// Distance from the corner's side edge, then from the bottom, in logical px.
    offset: Vec2,
    size: f32,
}

#[derive(Resource)]
pub struct TouchButtons(Vec<TouchButton>);

impl Default for TouchButtons {
    fn default() -> Self {
        use Action::*;
        use Corner::*;
        let b = |action, label, corner, x, y, size| TouchButton {
            action,
            label,
            corner,
            offset: Vec2::new(x, y),
            size,
        };
        Self(vec![
            b(Left, "<", BottomLeft, 20.0, 20.0, 120.0),
            b(Right, ">", BottomLeft, 160.0, 20.0, 120.0),
            b(Jump, "JUMP", BottomRight, 20.0, 20.0, 130.0),
            b(Reshape, "SHAPE", BottomRight, 170.0, 20.0, 95.0),
            b(Merge, "JOIN", BottomRight, 285.0, 20.0, 95.0),
            b(Split, "SPLIT", BottomRight, 170.0, 135.0, 95.0),
            b(Switch, "SWAP", BottomRight, 285.0, 135.0, 95.0),
            b(Wait, "WAIT", BottomRight, 20.0, 170.0, 95.0),
            b(Rays, "RAYS", BottomLeft, 90.0, 160.0, 95.0),
        ])
    }
}

impl TouchButtons {
    /// Which button, if any, is at `p` (logical px from the top-left).
    pub fn hit(&self, p: Vec2, window: Vec2) -> Option<Action> {
        // A little slack around each button so near-misses still count.
        const SLACK: f32 = 8.0;
        self.0.iter().find_map(|b| {
            let left = match b.corner {
                Corner::BottomLeft => b.offset.x,
                Corner::BottomRight => window.x - b.offset.x - b.size,
            };
            let top = window.y - b.offset.y - b.size;
            let inside = p.x >= left - SLACK
                && p.x <= left + b.size + SLACK
                && p.y >= top - SLACK
                && p.y <= top + b.size + SLACK;
            inside.then_some(b.action)
        })
    }
}

#[derive(Component)]
pub struct TouchRoot;

#[derive(Component)]
pub struct TouchButtonNode(Action);

pub fn spawn_touch_ui(mut commands: Commands, buttons: Res<TouchButtons>) {
    let root = commands
        .spawn((
            TouchRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Visibility::Hidden,
            GlobalZIndex(10),
        ))
        .id();
    for b in &buttons.0 {
        let mut node = Node {
            position_type: PositionType::Absolute,
            bottom: px(b.offset.y),
            width: px(b.size),
            height: px(b.size),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(b.size / 2.0)),
            border: UiRect::all(px(3)),
            ..default()
        };
        match b.corner {
            Corner::BottomLeft => node.left = px(b.offset.x),
            Corner::BottomRight => node.right = px(b.offset.x),
        }
        let font = if b.label.len() == 1 { 48.0 } else { 20.0 };
        commands.entity(root).with_child((
            TouchButtonNode(b.action),
            node,
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.25)),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.6)),
            children![(
                Text::new(b.label),
                TextFont::from_font_size(font),
                TextColor(Color::srgba(0.1, 0.1, 0.2, 0.85)),
            )],
        ));
    }
}

pub fn update_touch_ui(
    touch_ui: Res<TouchUi>,
    actions: Res<Actions>,
    mut root: Single<&mut Visibility, With<TouchRoot>>,
    mut nodes: Query<(&TouchButtonNode, &mut BackgroundColor)>,
) {
    **root = if touch_ui.enabled {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for (b, mut bg) in &mut nodes {
        let a = if actions.held(b.0) { 0.55 } else { 0.25 };
        bg.0 = Color::srgba(1.0, 1.0, 1.0, a);
    }
}
