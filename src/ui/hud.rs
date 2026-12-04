//! On-screen text: level name and hint, pieces, goal (all in the toolbar),
//! and the banner for toasts and level complete.

use bevy::prelude::*;

use crate::game::{Game, Levels, Phase};
use crate::input::{Action, Actions};
use crate::piece::{Leader, Piece};
use crate::rocket::Countdown;

/// Which line of HUD text this is.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudText {
    Title,
    Hint,
    Pieces,
    Banner,
}

const INK: Color = Color::srgb(0.12, 0.12, 0.2);

/// The level's name, hint and goal in the toolbar (see `ui::toolbar`); the
/// moving tip goes at its end.
#[derive(Component)]
pub struct HudColumn;

/// The banner for toasts and level complete, centred over the open area.
pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: percent(38),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            HudText::Banner,
            Text::new(""),
            TextFont::from_font_size(34.0),
            TextColor(INK),
            TextLayout::default().with_justify(Justify::Center),
            Node {
                padding: UiRect::axes(px(24), px(14)),
                border_radius: BorderRadius::all(px(16)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        )],
    ));
}

pub fn update_hud(
    time: Res<Time>,
    mut game: ResMut<Game>,
    levels: Res<Levels>,
    pieces: Query<(&Piece, Has<Leader>)>,
    countdown: Query<&Countdown>,
    mut texts: Query<(&HudText, &mut Text, Option<&mut BackgroundColor>)>,
) {
    if let Some((_, t)) = &mut game.toast {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            game.toast = None;
        }
    }
    let mut list: Vec<_> = pieces.iter().collect();
    list.sort_by_key(|(p, _)| p.order);
    let total: u32 = list.iter().map(|(p, _)| p.value).sum();
    let pieces_line = if list.len() > 1 {
        let parts: Vec<String> = list
            .iter()
            .map(|(p, leader)| {
                let mut s = p.value.to_string();
                if *leader {
                    s = format!("[{s}]");
                } else if p.parked {
                    s.push_str(" (asleep)");
                }
                s
            })
            .collect();
        format!("Blocks: {total}   Pieces: {}", parts.join(", "))
    } else {
        format!("Blocks: {total}")
    };
    // A race finish sets `found` to the number you finished as, and `hidden`
    // to the number for a gold star (see `race::run_race`).
    let found = if game.level.kind == crate::level::LevelKind::Race {
        match (game.hidden, game.found) {
            (0, n) => format!("You made {n}!\n"),
            (star, n) if n >= star => format!("You made {n}! Gold star!\n"),
            (star, n) => format!("You made {n}. Make {star} for a gold star!\n"),
        }
    } else if game.hidden == 0 {
        String::new()
    } else if game.found >= game.hidden {
        format!("You found all {} blocks!\n", game.hidden)
    } else {
        format!("You found {} of {} blocks.\n", game.found, game.hidden)
    };
    let picking = game.split_select.is_some() || game.shape_select.is_some();
    let msg = match (game.phase, picking) {
        (Phase::Complete, _) if game.is_last_level(&levels) => {
            format!("You finished every level!\n{found}Press Jump to play again")
        }
        (Phase::Complete, _) => format!("Level complete!\n{found}Press Jump for the next one"),
        // The split and shape choosers show themselves (see `ui::split`
        // and `ui::shape_chooser`).
        (_, true) => String::new(),
        _ => match (countdown.iter().next(), &game.toast) {
            (Some(c), _) => format!("{}...", c.n),
            (None, Some((toast, _))) => toast.clone(),
            _ => String::new(),
        },
    };
    for (slot, mut text, bg) in &mut texts {
        let new = match slot {
            // Trail levels are numbered in their name already.
            HudText::Title if game.level.world == crate::level::endless::WORLD => {
                game.level.name.clone()
            }
            HudText::Title => format!("{}. {}", levels.place(game.index), game.level.name),
            HudText::Hint => game.level.hint.clone(),
            HudText::Pieces => pieces_line.clone(),
            HudText::Banner => msg.clone(),
        };
        if text.0 != new {
            text.0 = new;
        }
        if *slot == HudText::Banner
            && let Some(mut bg) = bg
        {
            bg.0 = if msg.is_empty() {
                Color::NONE
            } else {
                Color::srgba(1.0, 1.0, 1.0, 0.8)
            };
        }
    }
}

/// On the level-complete screen, Jump moves on.
pub fn complete_screen(mut actions: ResMut<Actions>, mut game: ResMut<Game>, levels: Res<Levels>) {
    if game.phase == Phase::Complete
        && (actions.take(Action::Jump) || actions.take(Action::Split) || actions.take(Action::Menu))
    {
        game.pending_load = Some((game.index + 1) % levels.0.len());
    }
}

/// The level's goal number in the toolbar, as a numeral and a stack of its
/// blocks. Its border goes green while the leader is that number. The
/// toolbar spawns the (empty) panel.
#[derive(Component)]
pub struct GoalPanel;

pub fn update_goal(
    mut commands: Commands,
    game: Res<Game>,
    leader: Query<&Piece, With<Leader>>,
    panel: Single<(Entity, &mut Node, &mut BorderColor), With<GoalPanel>>,
    mut shown: Local<Option<u32>>,
) {
    let goal = game.level.goal;
    let (e, mut node, mut border) = panel.into_inner();
    let at_goal = leader.single().is_ok_and(|p| p.value == goal);
    *border = BorderColor::all(if at_goal {
        Color::srgb(0.24, 0.71, 0.29)
    } else {
        Color::WHITE
    });
    if *shown == Some(goal) {
        return;
    }
    *shown = Some(goal);
    commands.entity(e).despawn_related::<Children>();
    node.display = if goal == 0 {
        Display::None
    } else {
        Display::Flex
    };
    if goal == 0 {
        return;
    }
    let s = crate::piece::shape::default_shape(goal);
    // Smaller blocks for big numbers, so the stack fits the toolbar.
    let block = if s.rows > 5 { 10.0 } else { 14.0 };
    commands.entity(e).with_children(|c| {
        c.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|label| {
            label.spawn((
                Text::new("Goal"),
                TextFont::from_font_size(15.0),
                TextColor(INK),
            ));
            label.spawn((
                Text::new(goal.to_string()),
                TextFont::from_font_size(34.0),
                TextColor(INK),
            ));
        });
        // Rows from the top down, so block 0 ends up bottom-left as on a piece.
        c.spawn(Node {
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .with_children(|stack| {
            for row in (0..s.rows).rev() {
                stack
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|r| {
                        for col in 0..s.cols {
                            let (fill, edge) = crate::render::block_style(goal, row * s.cols + col);
                            r.spawn((
                                Node {
                                    width: px(block),
                                    height: px(block),
                                    border: UiRect::all(px(2)),
                                    ..default()
                                },
                                BackgroundColor(fill),
                                BorderColor::all(edge),
                            ));
                        }
                    });
            }
        });
    });
}
