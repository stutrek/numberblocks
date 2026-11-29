//! The shape chooser: while choosing a shape, a panel shows every shape the
//! leader's number can make, each drawn in its blocks, with the ones there's
//! no safe room for here faded (see `piece::actions::reshape_rect`). < > (or the arrow buttons) move between them and
//! Shape or Jump picks one; tapping or clicking a card picks it straight away.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::Game;
use crate::hazards::{FireBar, fireballs};
use crate::input::{Action, Actions};
use crate::piece::actions::reshape_rect;
use crate::piece::shape::{self, Shape};
use crate::piece::{Body, Leader, Piece};
use crate::rocket::Rocket;
use crate::ui::split::mini_piece;

const INK: Color = Color::srgb(0.12, 0.12, 0.2);
const GOLD: Color = Color::srgb(1.0, 0.8, 0.1);

#[derive(Component)]
pub struct ShapeModal;

/// The row the cards go in.
#[derive(Component)]
pub struct ShapeCards;

#[derive(Component)]
pub struct ShapeTitle;

#[derive(Component)]
pub struct ShapeCard {
    shape: Shape,
    fits: bool,
}

/// One shape, as drawn on a card.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Choice {
    shape: Shape,
    /// There's room for it here, somewhere that won't hurt (always true for
    /// the shape you are now).
    fits: bool,
}

fn choices(game: &Game, piece: &Piece, body: &Body, danger: &[(Vec2, f32)]) -> Vec<Choice> {
    shape::shapes_for(piece.value)
        .into_iter()
        .map(|s| Choice {
            shape: s,
            fits: s == piece.shape || reshape_rect(game, body.rect, s, danger).is_some(),
        })
        .collect()
}

pub fn spawn_shape_modal(mut commands: Commands) {
    commands.spawn((
        ShapeModal,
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
                    ShapeTitle,
                    Text::new(""),
                    TextFont::from_font_size(24.0),
                    TextColor(INK),
                ),
                (
                    ShapeCards,
                    Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::FlexEnd,
                        column_gap: px(10),
                        row_gap: px(10),
                        ..default()
                    },
                ),
            ],
        )],
    ));
}

/// Show the chooser while choosing a shape, rebuild its cards when the
/// choices change, and highlight the one picked.
pub fn update_shape_modal(
    mut commands: Commands,
    game: Res<Game>,
    leader: Query<(&Piece, &Body), (With<Leader>, Without<Rocket>)>,
    mut modal: Single<&mut Node, With<ShapeModal>>,
    cards_row: Single<Entity, With<ShapeCards>>,
    mut title: Single<&mut Text, With<ShapeTitle>>,
    mut cards: Query<(&ShapeCard, &mut BorderColor, &mut BackgroundColor)>,
    bars: Query<&FireBar>,
    mut shown: Local<Vec<Choice>>,
) {
    let open = game.shape_select.zip(leader.single().ok());
    let display = if open.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if modal.display != display {
        modal.display = display;
    }
    let Some((selected, (piece, body))) = open else {
        shown.clear();
        return;
    };

    let now = choices(&game, piece, body, &fireballs(&bars));
    if *shown != now {
        let want = format!("Shape {}!", piece.value);
        if title.0 != want {
            title.0 = want;
        }
        commands.entity(*cards_row).despawn_children();
        let block = block_size(piece.value);
        let value = piece.value;
        commands.entity(*cards_row).with_children(|row| {
            for c in &now {
                spawn_card(row, value, c, block);
            }
        });
        *shown = now;
    }

    for (card, mut border, mut bg) in &mut cards {
        let picked = card.shape == selected;
        *border = BorderColor::all(if picked { GOLD } else { Color::NONE });
        let alpha = match (card.fits, picked) {
            (_, true) => 1.0,
            (true, false) => 0.75,
            (false, false) => 0.35,
        };
        bg.0 = Color::srgba(1.0, 1.0, 1.0, alpha);
    }
}

/// Blocks small enough that the tallest (1 x n) and widest (n x 1) shapes fit.
fn block_size(value: u32) -> f32 {
    (110.0 / value as f32).clamp(6.0, 18.0).floor()
}

fn spawn_card(row: &mut ChildSpawnerCommands, value: u32, c: &Choice, block: f32) {
    let s = c.shape;
    row.spawn((
        ShapeCard {
            shape: s,
            fits: c.fits,
        },
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::FlexEnd,
            row_gap: px(6),
            padding: UiRect::axes(px(12), px(8)),
            border: UiRect::all(px(4)),
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        BorderColor::all(Color::NONE),
    ))
    .with_children(|card| {
        mini_piece(card, value, s, block, false);
        card.spawn((
            Text::new(format!("{} x {}", s.cols, s.rows)),
            TextFont::from_font_size(20.0),
            TextColor(INK),
        ));
    })
    .observe(
        move |_: On<PointerClick>, mut game: ResMut<Game>, mut actions: ResMut<Actions>| {
            if game.shape_select.is_some() {
                game.shape_select = Some(s);
                actions.press(Action::Reshape);
            }
        },
    );
}
