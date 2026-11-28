//! On-screen text: level name and hint, pieces, split chooser, level complete.

use bevy::prelude::*;

use crate::game::{Game, Levels, Phase};
use crate::input::{Action, Actions};
use crate::piece::{Leader, Piece};

/// Which line of HUD text this is.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudText {
    Title,
    Hint,
    Pieces,
    Banner,
}

const INK: Color = Color::srgb(0.12, 0.12, 0.2);

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(16),
            right: px(16),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            ..default()
        },
        children![
            (HudText::Title, Text::new(""), TextFont::from_font_size(26.0), TextColor(INK)),
            (HudText::Hint, Text::new(""), TextFont::from_font_size(18.0), TextColor(INK)),
            (HudText::Pieces, Text::new(""), TextFont::from_font_size(20.0), TextColor(INK)),
        ],
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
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
            Node { padding: UiRect::axes(px(24), px(14)), border_radius: BorderRadius::all(px(16)), ..default() },
            BackgroundColor(Color::NONE),
        )],
    ));
}

pub fn update_hud(
    game: Res<Game>,
    levels: Res<Levels>,
    pieces: Query<(&Piece, Has<Leader>)>,
    mut texts: Query<(&HudText, &mut Text, Option<&mut BackgroundColor>)>,
) {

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
                    s.push_str(" (waiting)");
                }
                s
            })
            .collect();
        format!("Blocks: {total}   Pieces: {}", parts.join(", "))
    } else {
        format!("Blocks: {total}")
    };

    let msg = match (game.phase, game.split_select) {
        (Phase::Complete, _) if game.is_last_level(&levels) => {
            "You finished every level!\nPress Jump to play again".to_string()
        }
        (Phase::Complete, _) => "Level complete!\nPress Jump for the next one".to_string(),
        (_, Some(k)) => {
            let value = list.iter().find(|(_, l)| *l).map(|(p, _)| p.value).unwrap_or(0);
            format!("Split off {k}, keep {}\n< > to choose, Split or Jump to do it", value.saturating_sub(k))
        }
        _ => String::new(),
    };

    for (slot, mut text, bg) in &mut texts {
        let new = match slot {
            HudText::Title => format!("{}. {}", game.index + 1, game.level.name),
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
            bg.0 = if msg.is_empty() { Color::NONE } else { Color::srgba(1.0, 1.0, 1.0, 0.8) };
        }
    }
}

/// On the level-complete screen, Jump moves on.
pub fn complete_screen(mut actions: ResMut<Actions>, mut game: ResMut<Game>, levels: Res<Levels>) {
    if game.phase == Phase::Complete && (actions.take(Action::Jump) || actions.take(Action::Split)) {
        game.pending_load = Some((game.index + 1) % levels.0.len());
    }
}
