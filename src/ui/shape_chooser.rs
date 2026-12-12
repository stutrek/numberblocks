//! The shape chooser: while choosing a shape, a panel shows every shape the
//! leader's number can make, each drawn in its blocks, with the ones there's
//! no safe room for here faded (see `piece::actions::reshape_rect`).
//! < > (or the arrow buttons) move between them and Shape or Jump picks one; tapping or clicking a card picks it straight away.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::Game;
use crate::hazards::{FireBar, fireballs};
use crate::input::{Action, Actions};
use crate::piece::actions::reshape_rect;
use crate::piece::shape::{self, Shape};
use crate::piece::{Body, Leader, Piece};
use crate::rocket::Rocket;
use crate::say::{Glyph, Pic, Say};
use crate::ui::pics::Pics;
use crate::ui::chooser::{self, mini_piece};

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
    chooser::spawn_panel(
        &mut commands,
        ShapeModal,
        ShapeTitle,
        ShapeCards,
        AlignItems::FlexEnd,
    );
}

/// Show the chooser while choosing a shape, rebuild its cards when the
/// choices change, and highlight the one picked.
pub fn update_shape_modal(
    mut commands: Commands,
    game: Res<Game>,
    leader: Query<(&Piece, &Body), (With<Leader>, Without<Rocket>)>,
    mut modal: Single<&mut Node, With<ShapeModal>>,
    cards_row: Single<Entity, With<ShapeCards>>,
    title: Single<Entity, With<ShapeTitle>>,
    pics: Option<Res<Pics>>,
    mut cards: Query<(&ShapeCard, &mut BorderColor, &mut BackgroundColor)>,
    bars: Query<&FireBar>,
    mut shown: Local<Vec<Choice>>,
) {
    let open = game.shape_select.zip(leader.single().ok());
    chooser::show(&mut modal, open.is_some());
    let Some((selected, (piece, body))) = open else {
        shown.clear();
        return;
    };

    let now = choices(&game, piece, body, &fireballs(&bars));
    if *shown != now {
        if let Some(pics) = &pics {
            let say = Say::new(
                vec![Glyph::piece(piece.value), Glyph::icon(Pic::Shape)],
                format!("Shape {}!", piece.value),
            );
            chooser::set_title(&mut commands, *title, &say, pics);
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
        chooser::highlight(card.shape == selected, card.fits, &mut border, &mut bg);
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
        chooser::card(6.0, JustifyContent::FlexEnd),
    ))
    .with_children(|card| {
        mini_piece(card, value, s, block, false);
        card.spawn(chooser::label(format!("{} x {}", s.cols, s.rows)));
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
