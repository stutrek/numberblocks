//! Puzzle pieces: weight plates and the gates they open, checkpoints, the
//! exit, and respawning when every piece is lost.

use bevy::prelude::*;

use crate::game::{Checkpoint, Game, Phase};
use crate::level::spawn::{LevelEntity, spawn_at_checkpoint};
use crate::numbers::DoorRule;
use crate::physics::{Aabb, Solid, TILE};
use crate::piece::{Body, Leader, Piece, bottom_center};
use crate::render::{INK, Paint, WHITE, block, cloth, pic, pole, rounded};

#[derive(Component)]
pub struct Plate {
    pub rect: Aabb,
    pub weight: u32,
    pub target: String,
    /// Balance pans: every plate with the same group is pressed together,
    /// when they all hold the same weight. Empty for an ordinary plate.
    pub group: String,
    /// The weight on it right now.
    pub load: u32,
    pub pressed: bool,
}

impl Plate {
    pub const HEIGHT: f32 = 8.0;
    pub const COLOR: Color = Color::srgb(0.18, 0.72, 0.91);
    pub const PAN_COLOR: Color = Color::srgb(0.95, 0.62, 0.2);
    pub const LEVEL_COLOR: Color = Color::srgb(0.24, 0.71, 0.29);

    pub fn spawn(commands: &mut Commands, rect: Aabb, weight: u32, target: String, group: String) {
        let w = rect.size().x;
        let pan = !group.is_empty();
        // Any follower landing on a pan falls asleep there (see
        // `sleep_on_plates`), whatever it weighs.
        let weight = if pan { 1 } else { weight };
        let (color, label) = if pan {
            (Self::PAN_COLOR, "0".to_string())
        } else {
            (Self::COLOR, weight.to_string())
        };
        commands.spawn((
            LevelEntity,
            Plate {
                rect,
                weight,
                target,
                group,
                load: 0,
                pressed: false,
            },
            rounded(color, Vec2::new(w, Self::HEIGHT), Self::HEIGHT / 2.0),
            Transform::from_translation(
                Vec2::new(rect.center().x, rect.min.y + Self::HEIGHT / 2.0).extend(1.0),
            ),
            // A pan's number goes below it, on the ground, where the piece
            // standing on it can't hide it.
            children![(
                PlateLabel,
                Text2d::new(label),
                TextFont::from_font_size(if pan { 22.0 } else { 16.0 }),
                TextColor(if pan { Color::WHITE } else { INK }),
                Transform::from_xyz(0.0, if pan { -18.0 } else { 14.0 }, 0.1),
            )],
        ));
    }
}

/// The number over a plate: the weight it needs, or on a balance pan, the
/// weight it holds.
#[derive(Component)]
pub struct PlateLabel;

#[derive(Component)]
pub struct Gate {
    pub rect: Aabb,
    pub id: String,
    pub open: bool,
}

impl Gate {
    pub const COLOR: Color = Color::srgb(0.42, 0.29, 0.64);

    /// A closed gate, opened by plates whose "Target" is `id`.
    pub fn spawn(commands: &mut Commands, rect: Aabb, id: String) {
        commands.spawn((
            crate::level::spawn::LevelEntity,
            Gate {
                rect,
                id,
                open: false,
            },
            rounded(Gate::COLOR, rect.size(), 7.0),
            Transform::from_translation(rect.center().extend(1.0)),
            children![
                // Lit down one side, like a toy gate.
                (
                    rounded(
                        WHITE.with_alpha(0.22),
                        Vec2::new(5.0, rect.size().y - 12.0),
                        2.5,
                    ),
                    Transform::from_xyz(-rect.size().x / 2.0 + 8.0, 0.0, 0.01),
                ),
                (
                    rounded(
                        Color::BLACK.with_alpha(0.2),
                        Vec2::new(5.0, rect.size().y - 12.0),
                        2.5,
                    ),
                    Transform::from_xyz(rect.size().x / 2.0 - 8.0, 0.0, 0.01),
                ),
            ],
        ));
    }
}

/// A door with a number on it: only pieces its rule admits can walk through
/// ("= 7", or "2s club" for 2, 4, 6...). It's solid for everyone else.
#[derive(Component)]
pub struct NumberDoor {
    pub rect: Aabb,
    pub rule: DoorRule,
}

/// The coloured panel of a number door (its alpha shows open or shut).
#[derive(Component)]
pub struct DoorPanel;

impl NumberDoor {
    pub fn spawn(commands: &mut Commands, rect: Aabb, rule: DoorRule) {
        let color = crate::render::ray_color(rule.number());
        let size = rect.size();
        let label = rule.label();
        let plaque = Vec2::new(label.len() as f32 * 11.0 + 16.0, 26.0);
        commands
            .spawn((
                LevelEntity,
                NumberDoor { rect, rule },
                Transform::from_translation(rect.center().extend(1.5)),
                Visibility::default(),
            ))
            .with_children(|c| {
                c.spawn((
                    DoorPanel,
                    rounded(color.with_alpha(0.8), size, 9.0),
                    Transform::default(),
                ));
                // Bars across the door, so it reads as a door and not a block.
                let bars = (size.y / TILE).floor() as i32;
                for i in 0..bars {
                    c.spawn((
                        Sprite::from_color(
                            crate::render::darker(color, 0.7).with_alpha(0.6),
                            Vec2::new(size.x, 3.0),
                        ),
                        Transform::from_xyz(0.0, -size.y / 2.0 + (i as f32 + 0.5) * TILE, 0.01),
                    ));
                }
                // A solid frame down each side, so it shows against any sky.
                for side in [-1.0, 1.0] {
                    c.spawn((
                        rounded(
                            crate::render::darker(color, 0.55),
                            Vec2::new(6.0, size.y),
                            3.0,
                        ),
                        Transform::from_xyz(side * (size.x / 2.0 - 2.5), 0.0, 0.015),
                    ));
                }
                // The sign, at head height so it's on screen.
                let sign_y = -size.y / 2.0 + TILE * 2.6;
                c.spawn((
                    rounded(INK, plaque + 4.0, 11.0),
                    Transform::from_xyz(0.0, sign_y, 0.02),
                    children![
                        (
                            rounded(WHITE, plaque, 9.0),
                            Transform::from_xyz(0.0, 0.0, 0.005),
                        ),
                        (
                            Text2d::new(label),
                            TextFont::from_font_size(18.0),
                            TextColor(INK),
                            Transform::from_xyz(0.0, 0.0, 0.01),
                        )
                    ],
                ));
                // An array door shows the rectangle it wants above its sign,
                // in that number's colours; the Square Club shows a 3 x 3.
                let grid = match rule {
                    DoorRule::Array { cols, rows } => Some((cols, rows)),
                    DoorRule::Square => Some((3, 3)),
                    _ => None,
                };
                if let Some((cols, rows)) = grid {
                    let cell = (40.0 / cols.max(rows) as f32).min(9.0);
                    let card = Vec2::new(cols as f32, rows as f32) * cell + 8.0;
                    let card_y = sign_y + plaque.y / 2.0 + card.y / 2.0 + 4.0;
                    c.spawn((
                        rounded(WHITE, card, 4.0),
                        Transform::from_xyz(0.0, card_y, 0.02),
                    ))
                    .with_children(|g| {
                        for r in 0..rows {
                            for col in 0..cols {
                                let at = Vec2::new(
                                    (col as f32 - (cols as f32 - 1.0) / 2.0) * cell,
                                    (r as f32 - (rows as f32 - 1.0) / 2.0) * cell,
                                );
                                g.spawn((
                                    block(cols * rows, r * cols + col, cell - 0.5),
                                    Transform::from_translation(at.extend(0.01)),
                                ));
                            }
                        }
                    });
                }
            });
    }
}

#[derive(Component)]
pub struct CheckpointFlag {
    rect: Aabb,
    active: bool,
}

#[derive(Component)]
pub struct FlagCloth;

impl CheckpointFlag {
    pub fn spawn(commands: &mut Commands, rect: Aabb) {
        let base = Vec2::new(rect.center().x, rect.min.y);
        let mut flag = commands.spawn((
            LevelEntity,
            CheckpointFlag {
                rect: Aabb::new(rect.min, Vec2::new(TILE, TILE * 2.0)),
                active: false,
            },
            Transform::from_translation(base.extend(1.0)),
            Visibility::default(),
        ));
        flag.with_children(|c| {
            let h = TILE * 1.75;
            pole(c, -8.0, h);
            let at = Vec3::new(-5.5, h - 12.0, 0.005);
            let grey = Color::srgb(0.72, 0.73, 0.77);
            c.spawn((FlagCloth, cloth(grey, Vec2::new(28.0, 20.5), at)));
        });
    }
}

#[derive(Component)]
pub struct ExitFlag {
    rect: Aabb,
    /// Finish only as exactly this number (0: any number).
    number: u32,
}

impl ExitFlag {
    pub fn spawn(commands: &mut Commands, rect: Aabb, number: u32) {
        let base = Vec2::new(rect.center().x, rect.min.y);
        let h = rect.size().y.max(TILE * 2.0);
        let mut flag = commands.spawn((
            LevelEntity,
            // The trigger reaches above the flag, so jumping over it still counts.
            ExitFlag {
                rect: Aabb::new(rect.min, Vec2::new(rect.size().x, h + TILE * 3.0)),
                number,
            },
            Transform::from_translation(base.extend(1.0)),
            Visibility::default(),
        ));
        flag.with_children(|c| {
            pole(c, -10.0, h);
            let at = Vec3::new(-7.5, h - 15.0, 0.005);
            c.spawn(cloth(
                Color::srgb(0.24, 0.71, 0.29),
                Vec2::new(38.0, 28.0),
                at,
            ))
            .with_child((
                pic(Paint::Star, Vec2::splat(17.0)),
                Transform::from_xyz(19.0, 0.0, 0.01),
            ));
        });
        if number > 0 {
            flag.with_children(|c| goal_sign(c, number, h + 6.0));
        }
    }
}

/// A sign showing a number as a numeral and as a little stack of its blocks,
/// in its colours, with its bottom at `y` above the parent.
pub fn goal_sign(c: &mut ChildSpawnerCommands, n: u32, y: f32) {
    let s = crate::piece::shape::default_shape(n);
    const B: f32 = 9.0;
    let stack = Vec2::new(s.cols as f32, s.rows as f32) * B;
    let plaque = Vec2::new(stack.x.max(30.0) + 40.0, stack.y + 16.0);
    c.spawn((
        rounded(INK, plaque + 5.0, 13.0),
        Transform::from_xyz(0.0, y + plaque.y / 2.0, 0.2),
    ))
    .with_children(|p| {
        p.spawn((
            rounded(WHITE, plaque, 10.5),
            Transform::from_xyz(0.0, 0.0, 0.005),
        ));
        p.spawn((
            Text2d::new(n.to_string()),
            TextFont::from_font_size(22.0),
            TextColor(INK),
            Transform::from_xyz(-plaque.x / 2.0 + 18.0, 0.0, 0.01),
        ));
        let left = plaque.x / 2.0 - 8.0 - stack.x;
        for row in 0..s.rows {
            for col in 0..s.cols {
                let at = Vec2::new(
                    left + (col as f32 + 0.5) * B,
                    -stack.y / 2.0 + (row as f32 + 0.5) * B,
                );
                p.spawn((
                    block(n, row * s.cols + col, B),
                    Transform::from_translation(at.extend(0.01)),
                ));
            }
        }
    });
}

/// Plates are pressed by the total value standing on them, including pieces
/// stacked on top of pieces. Balance pans (plates sharing a group) are
/// pressed together while they all hold the same weight. Gates are open
/// while any plate targeting them is pressed, and won't close on a piece.
pub fn plates_and_gates(
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut plates: Query<(&mut Plate, &mut Sprite, &mut Transform), Without<Gate>>,
    mut gates: Query<(&mut Gate, &mut Sprite), Without<Plate>>,
    doors: Query<&NumberDoor>,
    pieces: Query<(&Piece, &Body)>,
) {
    let bodies: Vec<(u32, Aabb)> = pieces.iter().map(|(p, b)| (p.value, b.rect)).collect();
    const NEAR: f32 = 3.0;
    let x_overlap = |a: &Aabb, b: &Aabb| a.min.x < b.max.x - 1.0 && a.max.x > b.min.x + 1.0;

    for (mut plate, ..) in &mut plates {
        let mut on: Vec<usize> = bodies
            .iter()
            .enumerate()
            .filter(|(_, (_, r))| {
                (r.min.y - plate.rect.min.y).abs() < NEAR && x_overlap(r, &plate.rect)
            })
            .map(|(i, _)| i)
            .collect();
        // Add pieces standing on pieces already counted.
        let mut i = 0;
        while i < on.len() {
            let below = bodies[on[i]].1;
            for (j, (_, r)) in bodies.iter().enumerate() {
                if !on.contains(&j) && (r.min.y - below.max.y).abs() < NEAR && x_overlap(r, &below)
                {
                    on.push(j);
                }
            }
            i += 1;
        }
        plate.load = on.iter().map(|&i| bodies[i].0).sum();
    }

    // Each balance group's loads, and the heaviest.
    let mut groups: std::collections::HashMap<String, Vec<u32>> = Default::default();
    for (plate, ..) in &plates {
        if !plate.group.is_empty() {
            groups
                .entry(plate.group.clone())
                .or_default()
                .push(plate.load);
        }
    }
    for (mut plate, mut sprite, mut tf) in &mut plates {
        let (pressed, h) = match groups.get(&plate.group) {
            Some(loads) => {
                let level = crate::numbers::balanced(loads);
                let heaviest = loads.iter().copied().max().unwrap_or(0);
                // Tip toward the heavier side, so you can see which it is.
                let h = if level {
                    Plate::HEIGHT / 2.0
                } else if plate.load == heaviest && heaviest > 0 {
                    1.0
                } else {
                    Plate::HEIGHT
                };
                sprite.color = if level {
                    Plate::LEVEL_COLOR
                } else {
                    Plate::PAN_COLOR
                };
                (level, h)
            }
            None => {
                let pressed = plate.load >= plate.weight;
                let h = if pressed {
                    Plate::HEIGHT / 2.0
                } else {
                    Plate::HEIGHT
                };
                (pressed, h)
            }
        };
        if pressed && !plate.pressed {
            sfx.play(crate::sound::Sound::Plate);
        }
        plate.pressed = pressed;
        sprite.custom_size = Some(Vec2::new(plate.rect.size().x, h));
        tf.translation.y = plate.rect.min.y + h / 2.0;
    }

    let pressed: Vec<String> = plates
        .iter()
        .filter(|(p, ..)| p.pressed)
        .map(|(p, ..)| p.target.clone())
        .collect();
    game.gate_solids.clear();
    for (mut gate, mut sprite) in &mut gates {
        let blocked = bodies.iter().any(|(_, r)| r.overlaps(&gate.rect));
        gate.open = pressed.contains(&gate.id) || (gate.open && blocked);
        sprite.color = Gate::COLOR.with_alpha(if gate.open { 0.18 } else { 1.0 });
        if !gate.open {
            game.gate_solids.push(Solid {
                rect: gate.rect,
                one_way: false,
            });
        }
    }
    game.doors.clear();
    for door in &doors {
        game.doors.push((door.rect, door.rule));
        game.gate_solids.push(Solid {
            rect: door.rect,
            one_way: false,
        });
    }
}

/// When the leader walks into a door that won't have it, say why.
pub fn door_refusals(
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut leader: Query<(&mut Piece, &Body, &crate::piece::Intent), With<Leader>>,
) {
    let Ok((mut piece, body, intent)) = leader.single_mut() else {
        return;
    };
    if intent.dir == 0.0 || !body.blocked_x {
        return;
    }
    let front = if intent.dir > 0.0 {
        body.rect.max.x
    } else {
        body.rect.min.x
    };
    let probe = front + intent.dir * 4.0;
    let Some(rule) = game.door_between(piece.shape, front, probe, body.rect.min.y) else {
        return;
    };
    let why = rule.refusal(piece.shape);
    game.refuse_once(&mut sfx, &mut piece, why);
}

/// Doors look open to a leader they'd let through.
pub fn show_doors(
    leader: Query<&Piece, With<Leader>>,
    doors: Query<(&NumberDoor, &Children)>,
    mut panels: Query<&mut Sprite, With<DoorPanel>>,
) {
    let shape = leader.single().map(|p| p.shape).ok();
    for (door, children) in &doors {
        let open = shape.is_some_and(|s| door.rule.admits(s));
        for c in children.iter() {
            if let Ok(mut s) = panels.get_mut(c) {
                s.color.set_alpha(if open { 0.3 } else { 0.8 });
            }
        }
    }
}

/// Touching a checkpoint flag saves your place there. It turns green with a
/// chime and a sparkle, and whoever touched it smiles.
pub fn checkpoints(
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<kit::fx::Fx>,
    mut flags: Query<(&mut CheckpointFlag, &Children)>,
    mut cloth: Query<&mut Sprite, With<FlagCloth>>,
    mut pieces: Query<(&mut Piece, &Body)>,
) {
    let total: u32 = pieces.iter().map(|(p, _)| p.value).sum();
    let mut activated = None;
    for (i, (flag, _)) in flags.iter().enumerate() {
        if !flag.active && pieces.iter().any(|(_, b)| b.rect.overlaps(&flag.rect)) {
            activated = Some(i);
        }
    }
    let Some(on) = activated else { return };
    for (i, (mut flag, children)) in flags.iter_mut().enumerate() {
        flag.active = i == on;
        if flag.active {
            game.checkpoint = Checkpoint {
                anchor: bottom_center(&flag.rect),
                value: total.max(1),
            };
            sfx.play(crate::sound::Sound::Chime);
            let top = Vec2::new(flag.rect.center().x, flag.rect.max.y);
            fx.add(kit::fx::Burst::sparkle(top, Color::srgb(0.24, 0.71, 0.29)));
            fx.add(kit::fx::Burst::sparkle(top, Color::srgb(1.0, 0.8, 0.1)));
            for (mut p, b) in &mut pieces {
                if b.rect.overlaps(&flag.rect) {
                    p.feel(crate::piece::Mood::Happy, 1.0);
                }
            }
        }
        for c in children.iter() {
            if let Ok(mut s) = cloth.get_mut(c) {
                s.color = if flag.active {
                    Color::srgb(0.24, 0.71, 0.29)
                } else {
                    Color::srgb(0.6, 0.6, 0.6)
                };
            }
        }
    }
}

/// Balance pans show the weight on them; ordinary plates the weight they need.
pub fn show_plates(
    plates: Query<(&Plate, &Children)>,
    mut labels: Query<(&mut Text2d, &mut TextColor), With<PlateLabel>>,
) {
    for (plate, children) in &plates {
        if plate.group.is_empty() {
            continue;
        }
        for c in children.iter() {
            if let Ok((mut text, mut color)) = labels.get_mut(c) {
                let new = plate.load.to_string();
                if text.0 != new {
                    text.0 = new;
                }
                color.0 = if plate.pressed {
                    Color::srgb(0.65, 1.0, 0.6)
                } else {
                    Color::WHITE
                };
            }
        }
    }
}

pub fn reach_exit(
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<kit::fx::Fx>,
    exits: Query<&ExitFlag>,
    mut leader: Query<(&mut Piece, &Body), With<Leader>>,
) {
    if game.phase != Phase::Playing {
        return;
    }
    for (mut piece, body) in &mut leader {
        let Some(exit) = exits.iter().find(|x| x.rect.overlaps(&body.rect)) else {
            continue;
        };
        if exit.number > 0 && piece.value != exit.number {
            let why = crate::numbers::goal_refusal(exit.number, piece.value);
            game.refuse_once(&mut sfx, &mut piece, why);
            continue;
        }
        game.phase = Phase::Complete;
        sfx.play(crate::sound::Sound::Complete);
        fx.add(kit::fx::Burst::confetti(body.rect.center()));
        game.close_choosers();
    }
}

/// Pieces that fall out of the level are lost.
pub fn fall_out(mut commands: Commands, pieces: Query<(Entity, &Body), With<Piece>>) {
    for (e, body) in &pieces {
        if body.rect.max.y < -TILE * 2.0 {
            commands.entity(e).despawn();
        }
    }
}

/// Make sure someone is in charge: promote a follower if the leader was lost,
/// or respawn at the checkpoint if every piece was.
pub fn ensure_leader(
    mut commands: Commands,
    mut game: ResMut<Game>,
    leaders: Query<(), With<Leader>>,
    mut pieces: Query<(Entity, &mut Piece)>,
) {
    // Nobody comes back once the level is done (a staircase's last step
    // uses up the player).
    if !leaders.is_empty() || game.pending_load.is_some() || game.phase == Phase::Complete {
        return;
    }
    let next = pieces.iter_mut().min_by_key(|(_, p)| (p.parked, p.order));
    match next {
        Some((e, mut p)) => {
            p.parked = false;
            commands.entity(e).insert(Leader);
        }
        None => {
            game.close_choosers();
            spawn_at_checkpoint(&mut commands, &mut game);
        }
    }
}
