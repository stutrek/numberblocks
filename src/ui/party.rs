//! The party when a level is done: confetti cannons from the bottom
//! corners, fireworks, a cheer, every piece dancing (see
//! `render::sync_piece_transforms`), and a panel that pops in with a big
//! tick, the hidden blocks found filling in one by one, a gold star if they
//! were all found, and a big green arrow to go on. No words: a small
//! caption is there for grown-ups.

use bevy::prelude::*;

use crate::fx::{Burst, Fx};
use crate::game::{Game, Levels, Phase};
use crate::input::Action;
use crate::render::{block_style, ray_color};
use crate::sound::{Sfx, Sound};
use crate::ui::chooser::mini_piece;
use crate::ui::controls::{Do, paint_action};
use crate::ui::pics::caption;
use crate::ui::theme::FAINT;
use crate::ui::toolbar::Tap;
use crate::util::XorShift;

/// When the panel pops in, after the level is done.
const PANEL_AT: f32 = 0.25;
/// When the first found block fills its slot, and the time between slots.
const SLOTS_AT: f32 = 0.8;
const SLOT_EVERY: f32 = 0.16;
/// The most slots shown (a level with more hidden blocks shows a part).
const MAX_SLOTS: u32 = 20;
/// Fireworks in the first few seconds; after that, one every `LATER`.
const FIREWORKS: [f32; 5] = [0.6, 1.0, 1.5, 2.1, 2.8];
const LATER: f32 = 1.6;

#[derive(Resource)]
pub struct PartyArt {
    tick: Handle<Image>,
    star: Handle<Image>,
    next: Handle<Image>,
}

pub fn paint_party(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(PartyArt {
        tick: images.add(crate::ui::preview::paint_tick()),
        star: images.add(crate::ui::preview::paint_star()),
        next: images.add(paint_action(Do::Next).into_image()),
    });
}

/// The panel, hidden until a level is done.
#[derive(Component)]
pub struct PartyPanel;

/// Something on the panel that pops in `at` seconds into the party.
#[derive(Component)]
pub struct PopIn {
    at: f32,
    /// Spins as it grows.
    spin: bool,
    /// A sound and sparkle when it appears.
    sound: Option<Sound>,
    done: bool,
}

/// The Next arrow, which keeps pulsing.
#[derive(Component)]
pub struct NextArrow;

/// How the party is going: seconds since the level was done, and how many
/// fireworks have gone off.
#[derive(Resource, Default)]
pub struct Party {
    t: Option<f32>,
    fireworks: usize,
    built: bool,
}

pub fn spawn_party(mut commands: Commands) {
    commands.spawn((
        PartyPanel,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(16),
            justify_content: JustifyContent::Center,
            display: Display::None,
            ..default()
        },
        GlobalZIndex(14),
    ));
}

/// Run the party while the level is done.
#[allow(clippy::too_many_arguments)]
pub fn run_party(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    levels: Res<Levels>,
    art: Option<Res<PartyArt>>,
    mut party: ResMut<Party>,
    mut fx: ResMut<Fx>,
    mut sfx: ResMut<Sfx>,
    mut rng: Local<XorShift>,
    cam: Single<(&Transform, &Projection), With<Camera2d>>,
    panel: Single<(Entity, &mut Node), With<PartyPanel>>,
) {
    let (panel, mut node) = panel.into_inner();
    if game.phase != Phase::Complete {
        if party.t.is_some() {
            *party = Party::default();
            commands.entity(panel).despawn_related::<Children>();
            node.display = Display::None;
        }
        return;
    }
    let Some(art) = art else { return };
    let before = party.t.unwrap_or(0.0);
    let t = before + time.delta_secs();
    party.t = Some(t);

    // Where the camera is looking, in world units.
    let (tf, projection) = cam.into_inner();
    let Projection::Orthographic(o) = projection else {
        return;
    };
    let view = Rect::from_center_size(tf.translation.truncate(), o.area.size());
    let crossed = |at: f32| before < at && t >= at || (before == 0.0 && at == 0.0);

    // Confetti cannons from the bottom corners, twice.
    for at in [0.0, 0.3] {
        if crossed(at) {
            let y = view.min.y + view.height() * 0.3;
            fx.add(Burst::cannon(
                Vec2::new(view.min.x + 20.0, y),
                Vec2::new(0.5, 0.86),
            ));
            fx.add(Burst::cannon(
                Vec2::new(view.max.x - 20.0, y),
                Vec2::new(-0.5, 0.86),
            ));
        }
    }
    if crossed(0.7) {
        sfx.play(Sound::Cheer);
    }
    // Fireworks over the top half, each in the colour of a number.
    let next = FIREWORKS.get(party.fireworks).copied().unwrap_or_else(|| {
        let later = party.fireworks + 1 - FIREWORKS.len();
        FIREWORKS[FIREWORKS.len() - 1] + LATER * later as f32
    });
    if t >= next {
        party.fireworks += 1;
        let at = Vec2::new(
            view.min.x + view.width() * (0.15 + 0.7 * rng.unit()),
            view.min.y + view.height() * (0.6 + 0.25 * rng.unit()),
        );
        // 1 to 8: nine's greys and ten's white don't show up on the sky.
        let n = 1 + (rng.unit() * 8.0) as u32;
        fx.add(Burst::firework(at, ray_color(n)));
        fx.add(Burst::sparkle(at, Color::WHITE));
        sfx.play(Sound::Pop);
    }

    if !party.built && t >= PANEL_AT {
        party.built = true;
        node.display = Display::Flex;
        let last = game.is_last_level(&levels);
        commands
            .entity(panel)
            .with_children(|c| build_panel(c, &game, &art, last));
    }
}

/// The panel: tick, found blocks (or a race's number), star, Next arrow.
fn build_panel(c: &mut ChildSpawnerCommands, game: &Game, art: &PartyArt, last: bool) {
    let pop = |at: f32, spin: bool, sound: Option<Sound>| PopIn {
        at,
        spin,
        sound,
        done: false,
    };
    let image = |h: &Handle<Image>, size: f32| {
        (
            ImageNode::new(h.clone()),
            Node {
                width: px(size),
                height: px(size),
                ..default()
            },
            UiTransform::from_scale(Vec2::ZERO),
        )
    };
    // How many slots, and when the star (if earned) and the arrow come.
    let slots = if game.race.is_some() {
        0
    } else {
        game.hidden.min(MAX_SLOTS)
    };
    let found = game.found.min(slots);
    let after_slots = SLOTS_AT + SLOT_EVERY * found as f32 + 0.25;
    let star = game.all_found();

    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            padding: UiRect::axes(px(24), px(12)),
            border: UiRect::all(px(5)),
            border_radius: BorderRadius::all(px(32)),
            max_width: percent(92),
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.94)),
        BorderColor::all(Color::srgb(1.0, 0.8, 0.1)),
    ))
    .with_children(|card| {
        // One row, so the dancing pieces below stay in sight: the tick, the
        // blocks found, the star if it's earned, and the arrow.
        card.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(18),
            ..default()
        })
        .with_children(|card| {
            card.spawn((image(&art.tick, 96.0), pop(0.0, true, None)));

            // The hidden blocks: each slot fills as its block is counted.
            if slots > 0 {
                card.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: px(8),
                    row_gap: px(8),
                    max_width: px(10.0 * 44.0),
                    ..default()
                })
                .with_children(|row| {
                    for i in 0..slots {
                        let (fill, edge) = block_style(1, 0);
                        row.spawn((
                            Node {
                                width: px(36),
                                height: px(36),
                                border: UiRect::all(px(3)),
                                border_radius: BorderRadius::all(px(6)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderColor::all(FAINT),
                        ))
                        .with_children(|slot| {
                            if i < found {
                                let at = SLOTS_AT + SLOT_EVERY * i as f32;
                                slot.spawn((
                                    Node {
                                        width: px(36),
                                        height: px(36),
                                        border: UiRect::all(px(5)),
                                        border_radius: BorderRadius::all(px(6)),
                                        ..default()
                                    },
                                    BackgroundColor(fill),
                                    BorderColor::all(edge),
                                    UiTransform::from_scale(Vec2::ZERO),
                                    pop(at, false, Some(Sound::Collect(i + 1))),
                                ));
                            }
                        });
                    }
                });
            }

            // A race: the number you made.
            if let Some(r) = game.race {
                card.spawn((
                    Node::default(),
                    UiTransform::from_scale(Vec2::ZERO),
                    pop(SLOTS_AT, false, Some(Sound::Collect(1))),
                ))
                .with_children(|p| {
                    let s = crate::piece::shape::default_shape(r.made.max(1));
                    let block = (110.0 / s.rows as f32)
                        .min(160.0 / s.cols as f32)
                        .clamp(6.0, 26.0);
                    mini_piece(p, r.made, s, block, false);
                });
            }

            if star {
                card.spawn((
                    image(&art.star, 96.0),
                    pop(after_slots, true, Some(Sound::Star)),
                ));
            }

            // On to the next level: tap it, or press Jump.
            card.spawn((
                NextArrow,
                Tap(Action::Jump),
                image(&art.next, 96.0),
                pop(after_slots + if star { 0.5 } else { 0.2 }, false, None),
            ));
        });

        card.spawn(caption(complete_words(game, last)));
    });
}

/// Pop things in on time, and keep the Next arrow pulsing.
pub fn animate_party(
    party: Res<Party>,
    time: Res<Time>,
    mut sfx: ResMut<Sfx>,
    mut items: Query<(&mut PopIn, &mut UiTransform, Has<NextArrow>)>,
) {
    let Some(t) = party.t else { return };
    for (mut item, mut tf, next) in &mut items {
        let age = t - PANEL_AT - item.at;
        if age < 0.0 {
            continue;
        }
        if !item.done {
            item.done = true;
            if let Some(s) = item.sound {
                sfx.play(s);
            }
        }
        let grow = (age / 0.35).min(1.0);
        let overshoot = (grow * std::f32::consts::PI).sin() * 0.25 * (1.0 - grow * 0.5);
        let mut scale = (1.0 - (1.0 - grow).powi(3)) + overshoot * (1.0 - grow);
        if next && grow >= 1.0 {
            scale = 1.0 + 0.08 * (time.elapsed_secs() * 5.0).sin();
        }
        tf.scale = Vec2::splat(scale);
        if item.spin {
            tf.rotation = Rot2::radians((1.0 - grow) * -2.5);
        }
    }
}

/// The caption for grown-ups.
fn complete_words(game: &Game, last: bool) -> String {
    let head = if last {
        "You finished every level!"
    } else {
        "Level complete!"
    };
    let found = if let Some(r) = game.race {
        match (r.star, r.made) {
            (0, n) => format!(" You made {n}!"),
            (_, n) if game.all_found() => format!(" You made {n}! Gold star!"),
            (star, n) => format!(" You made {n}. Make {star} for a gold star!"),
        }
    } else if game.hidden == 0 {
        String::new()
    } else if game.all_found() {
        format!(" You found all {} blocks!", game.hidden)
    } else {
        format!(" You found {} of {} blocks.", game.found, game.hidden)
    };
    format!("{head}{found}")
}
