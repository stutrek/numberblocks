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
use crate::rocket::Rocket;
use crate::say::{Glyph, Pic, Say};
use crate::ui::pics::Pics;
use crate::ui::chooser::{self, mini_piece};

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
    chooser::spawn_panel(
        &mut commands,
        SplitModal,
        SplitTitle,
        SplitCards,
        AlignItems::Default,
    );
}

/// Show the chooser while splitting, rebuild its cards when the choices
/// change, and highlight the one picked.
pub fn update_split_modal(
    mut commands: Commands,
    game: Res<Game>,
    leader: Query<(&Piece, &Body), (With<Leader>, Without<Rocket>)>,
    mut modal: Single<&mut Node, With<SplitModal>>,
    cards_row: Single<Entity, With<SplitCards>>,
    title: Single<Entity, With<SplitTitle>>,
    pics: Option<Res<Pics>>,
    mut cards: Query<(&SplitCard, &mut BorderColor, &mut BackgroundColor)>,
    mut shown: Local<Vec<Choice>>,
) {
    let open = game.split_select.zip(leader.single().ok());
    chooser::show(&mut modal, open.is_some());
    let Some((selected, (piece, body))) = open else {
        shown.clear();
        return;
    };

    let now = choices(&game, piece, body);
    if *shown != now {
        if let Some(pics) = &pics {
            let say = Say::new(
                vec![Glyph::piece(piece.value), Glyph::icon(Pic::Split)],
                format!("Split {}!", piece.value),
            );
            chooser::set_title(&mut commands, *title, &say, pics);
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
        chooser::highlight(card.k == selected, card.fits, &mut border, &mut bg);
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
        chooser::card(6.0, JustifyContent::Default),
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
        card.spawn(chooser::label(format!("{} + {}", c.keep, c.off)));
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
