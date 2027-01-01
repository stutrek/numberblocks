//! On-screen text: level name and hint, pieces, goal (all in the toolbar),
//! and the banner: a bubble that pops up with a picture sentence (see
//! `say`) for toasts, the rocket countdown and level complete.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::game::{Game, Levels, Phase};
use crate::input::{Action, Actions};
use crate::piece::{Leader, Piece};
use crate::rocket::Countdown;
use crate::say::{Glyph, Pic, Say};
use crate::ui::pics::{Pics, caption, spawn_say};
use kit::theme::INK;

/// Which line of HUD text this is.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudText {
    Title,
    Hint,
    Pieces,
}

/// The banner bubble, which pops in when its message changes.
#[derive(Component, Default)]
pub struct Banner {
    shown: Say,
    /// Seconds since the message changed.
    age: f32,
}

/// The row the banner's picture sentence goes in.
#[derive(Component)]
pub struct BannerRow;

/// The banner's words, for grown-ups.
#[derive(Component)]
pub struct BannerCaption;

/// The level's name, hint and goal in the toolbar (see `ui::toolbar`); the
/// moving tip goes at its end.
#[derive(Component)]
pub struct HudColumn;

/// The banner for toasts and level complete, at the top of the screen so
/// it doesn't hide the pieces.
pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(18),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Banner::default(),
            Node {
                display: Display::None,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(8),
                padding: UiRect::axes(px(24), px(14)),
                border_radius: BorderRadius::all(px(24)),
                border: UiRect::all(px(4)),
                max_width: percent(92),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.92)),
            BorderColor::all(Color::srgb(1.0, 0.8, 0.1)),
            UiTransform::default(),
            children![(BannerRow, Node::default()), (BannerCaption, caption(""))],
        )],
    ));
}

/// How big the banner is `age` seconds after its message changed: it pops
/// past full size and settles.
fn pop(age: f32) -> f32 {
    let t = (age / 0.35).min(1.0);
    let overshoot = (t * std::f32::consts::PI).sin() * 0.15 * (1.0 - t);
    0.6 + 0.4 * (1.0 - (1.0 - t).powi(3)) + overshoot
}

#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<Game>,
    levels: Res<Levels>,
    pics: Res<Pics>,
    countdown: Query<&Countdown>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut texts: Query<(&HudText, &mut Text), Without<BannerCaption>>,
    banner: Single<(&mut Banner, &mut Node, &mut UiTransform)>,
    row: Single<Entity, With<BannerRow>>,
    mut words: Single<&mut Text, With<BannerCaption>>,
) {
    if let Some((_, t)) = &mut game.toast {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            game.toast = None;
        }
    }
    let picking = game.split_select.is_some() || game.shape_select.is_some();
    let msg = match (game.phase, picking) {
        // The party has its own panel (see `ui::party`).
        (Phase::Complete, _) => Say::default(),
        // The split and shape choosers show themselves (see `ui::split`
        // and `ui::shape_chooser`).
        (_, true) => Say::default(),
        _ => match (countdown.iter().next(), &game.toast) {
            (Some(c), _) => Say::new(
                vec![Glyph::icon(Pic::Rocket), Glyph::Num(c.n)],
                format!("{}...", c.n),
            ),
            (None, Some((toast, _))) => toast.clone(),
            _ => Say::default(),
        },
    };
    let (mut banner, mut node, mut scale) = banner.into_inner();
    // An exact race's goal sign is at the top: the bubble goes under it.
    let drop = if game.level.kind == crate::level::LevelKind::Race && game.level.goal > 0 {
        px(160)
    } else {
        px(0)
    };
    if node.margin.top != drop {
        node.margin.top = drop;
    }
    if banner.shown != msg {
        // The pictures stay on one line, so they're smaller on a narrow screen.
        let size = (window.width() * 0.125).clamp(36.0, 64.0);
        commands.entity(*row).despawn_related::<Children>();
        commands
            .entity(*row)
            .with_children(|c| spawn_say(c, &msg, &pics, size));
        words.0.clone_from(&msg.caption);
        banner.age = 0.0;
        node.display = if msg.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        banner.shown = msg;
    }
    banner.age += time.delta_secs();
    let s = pop(banner.age);
    if scale.scale.x != s {
        scale.scale = Vec2::splat(s);
    }
    for (slot, mut text) in &mut texts {
        let new = match slot {
            // Trail levels are numbered in their name already.
            HudText::Title if game.level.world == crate::level::endless::WORLD => {
                game.level.name.clone()
            }
            HudText::Title => format!("{}. {}", levels.place(game.index), game.level.name),
            HudText::Hint => game.level.hint.clone(),
            // A row of pictures (see `update_team`).
            HudText::Pieces => continue,
        };
        if text.0 != new {
            text.0 = new;
        }
    }
}

/// What the team row was last drawn for: each piece's number, shape,
/// whether it's the leader and whether it's asleep.
type TeamKey = Vec<(u32, crate::piece::shape::Shape, bool, bool)>;

/// The team in the toolbar, as pictures: each piece small, in follow order,
/// the one you control marked with a diamond and sleeping ones with Zs.
pub fn update_team(
    mut commands: Commands,
    pics: Option<Res<Pics>>,
    pieces: Query<(&Piece, Has<Leader>)>,
    layout: Res<crate::ui::toolbar::ScreenLayout>,
    slots: Query<(Entity, &HudText)>,
    mut nodes: Query<&mut Node>,
    mut shown: Local<Option<TeamKey>>,
) {
    // A team brings more buttons, which leave the bar no room for the hint.
    let hint = layout.details && (layout.compact || pieces.iter().count() < 2);
    let display = if hint { Display::Flex } else { Display::None };
    for (e, _) in slots.iter().filter(|(_, t)| **t == HudText::Hint) {
        if let Ok(mut n) = nodes.get_mut(e)
            && n.display != display
        {
            n.display = display;
        }
    }
    let Some(pics) = pics else { return };
    let Some((row, _)) = slots.iter().find(|(_, t)| **t == HudText::Pieces) else {
        return;
    };
    let mut list: Vec<_> = pieces.iter().collect();
    list.sort_by_key(|(p, _)| p.order);
    let key: TeamKey = list
        .iter()
        .map(|(p, l)| (p.value, p.shape, *l, p.parked))
        .collect();
    if shown.as_ref() == Some(&key) {
        return;
    }
    let (zzz, _) = pics.get(Pic::Zzz);
    commands.entity(row).despawn_children();
    commands.entity(row).with_children(|c| {
        let several = key.len() > 1;
        for &(value, shape, leader, parked) in &key {
            // Small enough to fit under the name and hint.
            let block = (24.0 / shape.rows as f32)
                .min(40.0 / shape.cols as f32)
                .clamp(1.7, 7.0);
            c.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|one| {
                crate::ui::chooser::mini_piece(one, value, shape, block, leader && several);
                if parked {
                    one.spawn((
                        ImageNode::new(zzz.clone()),
                        Node {
                            width: px(20),
                            height: px(20),
                            ..default()
                        },
                    ));
                }
            });
        }
    });
    *shown = Some(key);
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
    pics: Option<Res<Pics>>,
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
    let Some(pics) = pics else { return };
    if *shown == Some(goal) {
        return;
    }
    let (flag, _) = pics.get(Pic::Flag);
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
            // The flag the goal number is for.
            label.spawn((
                ImageNode::new(flag.clone()),
                Node {
                    width: px(30),
                    height: px(30),
                    ..default()
                },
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
                                    border_radius: BorderRadius::all(px(block * 0.2)),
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
