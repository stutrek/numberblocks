//! What the choosers (split, shape and the actions menu) share: a panel
//! under the HUD with a title over a wrapping row of cards, cards that fade
//! when they won't work here, and a gold border on the one picked.

use bevy::prelude::*;

use crate::piece::shape::Shape;
use crate::render::block_style;
use crate::say::Say;
use crate::ui::pics::{Pics, caption, spawn_say};
use kit::theme::{GOLD, INK};

/// Spawn a hidden chooser panel. `modal`, `title` and `cards` are the
/// chooser's own markers for the panel, its title (a picture sentence: see
/// `set_title`) and its row of cards; `align` lines the cards up (`FlexEnd`
/// puts their bottoms level).
pub fn spawn_panel(
    commands: &mut Commands,
    modal: impl Bundle,
    title: impl Bundle,
    cards: impl Bundle,
    align: AlignItems,
) {
    commands.spawn((
        modal,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(92),
            justify_content: JustifyContent::Center,
            display: Display::None,
            ..default()
        },
        GlobalZIndex(12),
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(10),
                padding: UiRect::all(px(14)),
                max_width: percent(94),
                border_radius: BorderRadius::all(px(20)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.88)),
            children![
                (
                    title,
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(2),
                        ..default()
                    },
                ),
                (
                    cards,
                    Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        align_items: align,
                        column_gap: px(10),
                        row_gap: px(10),
                        ..default()
                    },
                ),
            ],
        )],
    ));
}

/// Show or hide a panel, touching it only when that changes.
pub fn show(modal: &mut Node, open: bool) {
    let display = if open { Display::Flex } else { Display::None };
    if modal.display != display {
        modal.display = display;
    }
}

/// Set a panel's title: pictures, with the words small underneath.
pub fn set_title(commands: &mut Commands, title: Entity, say: &Say, pics: &Pics) {
    commands.entity(title).despawn_children();
    commands.entity(title).with_children(|c| {
        spawn_say(c, say, pics, 44.0);
        c.spawn(caption(say.caption.clone()));
    });
}

/// A blank card: white, rounded, with room for a gold border. `gap` is the
/// space between the things on it, top to bottom.
pub fn card(gap: f32, justify: JustifyContent) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: justify,
            row_gap: px(gap),
            padding: UiRect::axes(px(12), px(8)),
            border: UiRect::all(px(4)),
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        BorderColor::all(Color::NONE),
    )
}

/// The words under a card's picture.
pub fn label(text: impl Into<String>) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(20.0),
        TextColor(INK),
    )
}

/// The picked card has a gold border; the rest are faded a little, and
/// more if they won't work here (`ready` false).
pub fn highlight(picked: bool, ready: bool, border: &mut BorderColor, bg: &mut BackgroundColor) {
    *border = BorderColor::all(if picked { GOLD } else { Color::NONE });
    let alpha = match (ready, picked) {
        (_, true) => 1.0,
        (true, false) => 0.75,
        (false, false) => 0.35,
    };
    bg.0 = Color::srgba(1.0, 1.0, 1.0, alpha);
}

/// A small drawing of a piece: its blocks in their colours, its number on
/// top, and a diamond over it if it's the one you'll control.
pub fn mini_piece(c: &mut ChildSpawnerCommands, value: u32, s: Shape, block: f32, you: bool) {
    c.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(3),
        ..default()
    })
    .with_children(|col| {
        if you {
            col.spawn((
                Node {
                    width: px(9),
                    height: px(9),
                    ..default()
                },
                BackgroundColor(INK),
                UiTransform::from_rotation(Rot2::degrees(45.0)),
            ));
        }
        col.spawn((
            Text::new(value.to_string()),
            TextFont::from_font_size(16.0),
            TextColor(INK),
        ));
        let border = (block / 6.0).max(1.0);
        col.spawn(Node {
            width: px(s.cols as f32 * block),
            height: px(s.rows as f32 * block),
            ..default()
        })
        .with_children(|grid| {
            for r in 0..s.rows {
                for x in 0..s.cols {
                    // Blocks count from the bottom-left, row by row.
                    let (fill, edge) = block_style(value, r * s.cols + x);
                    grid.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(x as f32 * block),
                            top: px((s.rows - 1 - r) as f32 * block),
                            width: px(block),
                            height: px(block),
                            border: UiRect::all(px(border)),
                            border_radius: BorderRadius::all(px(block * 0.2)),
                            ..default()
                        },
                        BackgroundColor(fill),
                        BorderColor::all(edge),
                    ));
                }
            }
        });
    });
}
