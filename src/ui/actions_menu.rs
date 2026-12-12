//! The actions menu: one button opens a row of cards, one for each thing the
//! piece you control can do (change shape, split, join, sleep). Each card is
//! a picture, with no words. < > (or the arrow buttons) move between
//! them and Jump picks one; tapping or clicking a card picks it straight
//! away. Cards for things that won't work right now are faded, and picking
//! one says why.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::Game;
use crate::input::{Action, Actions};
use crate::piece::actions::{JOIN_REACH, MenuItem, item_ready, menu_items};
use crate::piece::{Body, Leader, Piece};
use crate::rocket::Rocket;
use crate::ui::chooser;
use crate::say::{Glyph, Pic, Say};
use crate::ui::controls::ControlIcons;
use crate::ui::pics::Pics;

#[derive(Component)]
pub struct ActionsModal;

#[derive(Component)]
pub struct ActionsCards;

#[derive(Component)]
pub struct ActionsTitle;

#[derive(Component)]
pub struct ActionCard {
    index: usize,
    ready: bool,
}

pub fn spawn_actions_menu(mut commands: Commands) {
    chooser::spawn_panel(
        &mut commands,
        ActionsModal,
        ActionsTitle,
        ActionsCards,
        AlignItems::Default,
    );
}

/// Show the menu while it's open, rebuild its cards when what's on offer
/// changes, and highlight the one picked.
pub fn update_actions_menu(
    mut commands: Commands,
    game: Res<Game>,
    icons: Option<Res<ControlIcons>>,
    pics: Option<Res<Pics>>,
    leader: Query<(Entity, &Piece, &Body), (With<Leader>, Without<Rocket>)>,
    others: Query<(Entity, &Body), With<Piece>>,
    mut modal: Single<&mut Node, With<ActionsModal>>,
    cards_row: Single<Entity, With<ActionsCards>>,
    title: Single<Entity, With<ActionsTitle>>,
    mut cards: Query<(&ActionCard, &mut BorderColor, &mut BackgroundColor)>,
    mut shown: Local<Vec<(MenuItem, bool)>>,
) {
    let open = game.action_menu.zip(leader.single().ok());
    chooser::show(&mut modal, open.is_some());
    let (Some((selected, (me, piece, body))), Some(icons), Some(pics)) = (open, icons, pics) else {
        shown.clear();
        return;
    };

    let count = others.iter().count();
    let riding = piece.riding.is_some();
    let touching = others
        .iter()
        .any(|(e, b)| e != me && b.rect.near(&body.rect, JOIN_REACH));
    let now: Vec<(MenuItem, bool)> = menu_items(piece.value, count)
        .into_iter()
        .map(|m| (m, item_ready(m, riding, touching)))
        .collect();
    if *shown != now {
        let say = Say::new(
            vec![Glyph::piece(piece.value), Glyph::icon(Pic::Think)],
            format!("What can {} do?", piece.value),
        );
        chooser::set_title(&mut commands, *title, &say, &pics);
        commands.entity(*cards_row).despawn_children();
        commands.entity(*cards_row).with_children(|row| {
            for (i, &(item, ready)) in now.iter().enumerate() {
                spawn_card(row, &icons, i, item, ready);
            }
        });
        *shown = now;
    }

    for (card, mut border, mut bg) in &mut cards {
        chooser::highlight(card.index == selected, card.ready, &mut border, &mut bg);
    }
}

fn spawn_card(
    row: &mut ChildSpawnerCommands,
    icons: &ControlIcons,
    index: usize,
    item: MenuItem,
    ready: bool,
) {
    row.spawn((
        ActionCard { index, ready },
        chooser::card(4.0, JustifyContent::Default),
    ))
    .with_children(|card| {
        let mut picture = ImageNode::new(icons.menu_icon(item));
        picture.color = Color::WHITE.with_alpha(if ready { 1.0 } else { 0.4 });
        card.spawn((
            picture,
            Node {
                width: px(72),
                height: px(72),
                ..default()
            },
        ));
    })
    .observe(
        move |_: On<PointerClick>, mut game: ResMut<Game>, mut actions: ResMut<Actions>| {
            if game.action_menu.is_some() {
                game.action_menu = Some(index);
                actions.press(Action::Jump);
            }
        },
    );
}
