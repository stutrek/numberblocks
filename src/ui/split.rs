//! The split chooser: while choosing how to split, a panel shows every way
//! the leader can split in two, each drawn as the two pieces it makes. < >
//! (or the arrow buttons) move between them and Split or Jump picks one;
//! tapping or clicking a card picks it straight away.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::Game;
use crate::input::{Action, Actions};
use crate::piece::actions::plan_split;
use crate::piece::shape::{self, Shape};
use crate::piece::{Body, Leader, Piece};
use crate::render::block_style;
use crate::rocket::Rocket;

const INK: Color = Color::srgb(0.12, 0.12, 0.2);
const GOLD: Color = Color::srgb(1.0, 0.8, 0.1);

#[derive(Component)]
pub struct SplitModal;

/// The row the cards go in.
#[derive(Component)]
pub struct SplitCards;

#[derive(Component)]
pub struct SplitTitle;

/// One way to split: `k` blocks split off.
#[derive(Component)]
pub struct SplitCard {
    k: u32,
    fits: bool,
}

/// One way to split, as drawn on a card.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Choice {
    keep: u32,
    keep_shape: Shape,
    off: u32,
    off_shape: Shape,
    /// There's room for it here.
    fits: bool,
}

/// Every way a piece worth `value` can split in two, splitting off 1, then 2,
/// and so on. Shapes are the ones the split would give here, if it fits.
fn choices(game: &Game, piece: &Piece, body: &Body) -> Vec<Choice> {
    (1..piece.value)
        .map(|k| {
            let keep = piece.value - k;
            match plan_split(game, piece, body.rect, k) {
                Some(plan) => Choice {
                    keep,
                    keep_shape: plan.leader_shape,
                    off: k,
                    off_shape: plan.new_shape,
                    fits: true,
                },
                None => Choice {
                    keep,
                    keep_shape: shape::resize_candidates(piece.shape, keep)[0],
                    off: k,
                    off_shape: shape::fresh_candidates(k)[0],
                    fits: false,
                },
            }
        })
        .collect()
}

pub fn spawn_split_modal(mut commands: Commands) {
    commands.spawn((
        SplitModal,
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
                    SplitTitle,
                    Text::new(""),
                    TextFont::from_font_size(24.0),
                    TextColor(INK),
                ),
                (
                    SplitCards,
                    Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: px(10),
                        row_gap: px(10),
                        ..default()
                    },
                ),
            ],
        )],
    ));
}

/// Show the chooser while splitting, rebuild its cards when the choices
/// change, and highlight the one picked.
pub fn update_split_modal(
    mut commands: Commands,
    game: Res<Game>,
    leader: Query<(&Piece, &Body), (With<Leader>, Without<Rocket>)>,
    mut modal: Single<&mut Node, With<SplitModal>>,
    cards_row: Single<Entity, With<SplitCards>>,
    mut title: Single<&mut Text, With<SplitTitle>>,
    mut cards: Query<(&SplitCard, &mut BorderColor, &mut BackgroundColor)>,
    mut shown: Local<Vec<Choice>>,
) {
    let open = game.split_select.zip(leader.single().ok());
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

    let now = choices(&game, piece, body);
    if *shown != now {
        let want = format!("Split {}!", piece.value);
        if title.0 != want {
            title.0 = want;
        }
        commands.entity(*cards_row).despawn_children();
        let block = block_size(&now);
        commands.entity(*cards_row).with_children(|row| {
            for c in &now {
                spawn_card(row, c, block);
            }
        });
        *shown = now;
    }

    for (card, mut border, mut bg) in &mut cards {
        let picked = card.k == selected;
        *border = BorderColor::all(if picked { GOLD } else { Color::NONE });
        let alpha = match (card.fits, picked) {
            (_, true) => 1.0,
            (true, false) => 0.75,
            (false, false) => 0.35,
        };
        bg.0 = Color::srgba(1.0, 1.0, 1.0, alpha);
    }
}

/// Blocks small enough that the tallest piece and the widest card fit.
fn block_size(choices: &[Choice]) -> f32 {
    let tallest = choices
        .iter()
        .map(|c| c.keep_shape.rows.max(c.off_shape.rows))
        .max()
        .unwrap_or(1);
    let widest = choices
        .iter()
        .map(|c| c.keep_shape.cols + c.off_shape.cols)
        .max()
        .unwrap_or(1);
    (84.0 / tallest as f32)
        .min(110.0 / widest as f32)
        .clamp(6.0, 18.0)
        .floor()
}

fn spawn_card(row: &mut ChildSpawnerCommands, c: &Choice, block: f32) {
    let k = c.off;
    row.spawn((
        SplitCard { k, fits: c.fits },
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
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
        // The two pieces standing side by side; the one you keep has the
        // leader's diamond over it.
        card.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::FlexEnd,
            column_gap: px(block.max(8.0)),
            ..default()
        })
        .with_children(|pair| {
            mini_piece(pair, c.keep, c.keep_shape, block, true);
            mini_piece(pair, c.off, c.off_shape, block, false);
        });
        card.spawn((
            Text::new(format!("{} + {}", c.keep, c.off)),
            TextFont::from_font_size(20.0),
            TextColor(INK),
        ));
    })
    .observe(
        move |_: On<PointerClick>, mut game: ResMut<Game>, mut actions: ResMut<Actions>| {
            if game.split_select.is_some() {
                game.split_select = Some(k);
                actions.press(Action::Split);
            }
        },
    );
}

/// A small drawing of a piece: its blocks in their colours, its number on
/// top, and a diamond over it if it's the one you'll control.
pub(crate) fn mini_piece(
    c: &mut ChildSpawnerCommands,
    value: u32,
    s: Shape,
    block: f32,
    you: bool,
) {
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
