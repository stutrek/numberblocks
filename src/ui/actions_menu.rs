//! The actions menu: one button opens a row of cards, one for each thing the
//! piece you control can do (change shape, split, join, sleep). Each card is
//! a picture with a word under it. < > (or the arrow buttons) move between
//! them and Jump picks one; tapping or clicking a card picks it straight
//! away. Cards for things that won't work right now are faded, and picking
//! one says why.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::game::Game;
use crate::input::{Action, Actions};
use crate::piece::actions::{MenuItem, menu_items};
use crate::piece::{Body, Leader, Piece};
use crate::rocket::Rocket;
use crate::ui::controls::ControlIcons;

const INK: Color = Color::srgb(0.12, 0.12, 0.2);
const GOLD: Color = Color::srgb(1.0, 0.8, 0.1);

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
    commands.spawn((
        ActionsModal,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(crate::ui::toolbar::TOOLBAR_W),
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
                    ActionsTitle,
                    Text::new(""),
                    TextFont::from_font_size(24.0),
                    TextColor(INK),
                ),
                (
                    ActionsCards,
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

/// Show the menu while it's open, rebuild its cards when what's on offer
/// changes, and highlight the one picked.
pub fn update_actions_menu(
    mut commands: Commands,
    game: Res<Game>,
    icons: Option<Res<ControlIcons>>,
    leader: Query<(Entity, &Piece, &Body), (With<Leader>, Without<Rocket>)>,
    others: Query<(Entity, &Body), With<Piece>>,
    mut modal: Single<&mut Node, With<ActionsModal>>,
    cards_row: Single<Entity, With<ActionsCards>>,
    mut title: Single<&mut Text, With<ActionsTitle>>,
    mut cards: Query<(&ActionCard, &mut BorderColor, &mut BackgroundColor)>,
    mut shown: Local<Vec<(MenuItem, bool)>>,
) {
    let open = game.action_menu.zip(leader.single().ok());
    let display = if open.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if modal.display != display {
        modal.display = display;
    }
    let (Some((selected, (me, piece, body))), Some(icons)) = (open, icons) else {
        shown.clear();
        return;
    };

    let count = others.iter().count();
    let riding = piece.riding.is_some();
    let touching = others
        .iter()
        .any(|(e, b)| e != me && b.rect.near(&body.rect, 4.0));
    let now: Vec<(MenuItem, bool)> = menu_items(piece.value, count)
        .into_iter()
        .map(|m| {
            let ready = match m {
                MenuItem::Reshape | MenuItem::Split => !riding,
                MenuItem::Join => !riding && touching,
                MenuItem::Sleep => true,
            };
            (m, ready)
        })
        .collect();
    if *shown != now {
        let want = format!("What can {} do?", piece.value);
        if title.0 != want {
            title.0 = want;
        }
        commands.entity(*cards_row).despawn_children();
        commands.entity(*cards_row).with_children(|row| {
            for (i, &(item, ready)) in now.iter().enumerate() {
                spawn_card(row, &icons, i, item, ready);
            }
        });
        *shown = now;
    }

    for (card, mut border, mut bg) in &mut cards {
        let picked = card.index == selected;
        *border = BorderColor::all(if picked { GOLD } else { Color::NONE });
        let alpha = match (card.ready, picked) {
            (_, true) => 1.0,
            (true, false) => 0.75,
            (false, false) => 0.35,
        };
        bg.0 = Color::srgba(1.0, 1.0, 1.0, alpha);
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
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            padding: UiRect::axes(px(12), px(8)),
            border: UiRect::all(px(4)),
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        BorderColor::all(Color::NONE),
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
        card.spawn((
            Text::new(item.label()),
            TextFont::from_font_size(20.0),
            TextColor(INK),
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
