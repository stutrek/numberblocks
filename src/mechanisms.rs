//! Puzzle pieces: weight plates and the gates they open, checkpoints, the
//! exit, and respawning when every piece is lost.

use bevy::prelude::*;

use crate::game::{Checkpoint, Game, Phase};
use crate::level::spawn::{LevelEntity, spawn_at_checkpoint};
use crate::numbers::DoorRule;
use crate::physics::{Aabb, Solid, TILE};
use crate::piece::{Body, Leader, Piece, bottom_center};
use crate::render::INK;

#[derive(Component)]
pub struct Plate {
    pub rect: Aabb,
    pub weight: u32,
    pub target: String,
    pub pressed: bool,
}

impl Plate {
    pub const HEIGHT: f32 = 8.0;
    pub const COLOR: Color = Color::srgb(0.18, 0.72, 0.91);
}

#[derive(Component)]
pub struct Gate {
    pub rect: Aabb,
    pub id: String,
    pub open: bool,
}

impl Gate {
    pub const COLOR: Color = Color::srgb(0.42, 0.29, 0.64);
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
                    Sprite::from_color(color.with_alpha(0.8), size),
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
                        Sprite::from_color(
                            crate::render::darker(color, 0.55),
                            Vec2::new(5.0, size.y),
                        ),
                        Transform::from_xyz(side * (size.x / 2.0 - 2.5), 0.0, 0.015),
                    ));
                }
                // The sign, at head height so it's on screen.
                let sign_y = -size.y / 2.0 + TILE * 2.6;
                c.spawn((
                    Sprite::from_color(Color::WHITE, plaque),
                    Transform::from_xyz(0.0, sign_y, 0.02),
                    children![(
                        Text2d::new(label),
                        TextFont::from_font_size(18.0),
                        TextColor(INK),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    )],
                ));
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
        commands.spawn((
            LevelEntity,
            CheckpointFlag {
                rect: Aabb::new(rect.min, Vec2::new(TILE, TILE * 2.0)),
                active: false,
            },
            Transform::from_translation(base.extend(1.0)),
            Visibility::default(),
            children![
                (
                    Sprite::from_color(INK, Vec2::new(4.0, TILE * 1.6)),
                    Transform::from_xyz(-8.0, TILE * 0.8, 0.0)
                ),
                (
                    FlagCloth,
                    Sprite::from_color(Color::srgb(0.6, 0.6, 0.6), Vec2::new(18.0, 13.0)),
                    Transform::from_xyz(3.0, TILE * 1.4, 0.0),
                ),
            ],
        ));
    }
}

#[derive(Component)]
pub struct ExitFlag(Aabb);

impl ExitFlag {
    pub fn spawn(commands: &mut Commands, rect: Aabb) {
        let base = Vec2::new(rect.center().x, rect.min.y);
        let h = rect.size().y.max(TILE * 2.0);
        commands.spawn((
            LevelEntity,
            // The trigger reaches above the flag, so jumping over it still counts.
            ExitFlag(Aabb::new(
                rect.min,
                Vec2::new(rect.size().x, h + TILE * 3.0),
            )),
            Transform::from_translation(base.extend(1.0)),
            Visibility::default(),
            children![
                (
                    Sprite::from_color(INK, Vec2::new(5.0, h)),
                    Transform::from_xyz(-10.0, h / 2.0, 0.0)
                ),
                (
                    Sprite::from_color(Color::srgb(1.0, 0.82, 0.12), Vec2::new(26.0, 18.0)),
                    Transform::from_xyz(5.0, h - 11.0, 0.0),
                ),
                (
                    Sprite::from_color(Color::WHITE, Vec2::new(8.0, 8.0)),
                    Transform::from_xyz(5.0, h - 11.0, 0.1),
                ),
            ],
        ));
    }
}

/// Plates are pressed by the total value standing on them, including pieces
/// stacked on top of pieces. Gates are open while any plate targeting them is
/// pressed, and won't close on a piece.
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

    for (mut plate, mut sprite, mut tf) in &mut plates {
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
        let total: u32 = on.iter().map(|&i| bodies[i].0).sum();
        let pressed = total >= plate.weight;
        if pressed && !plate.pressed {
            sfx.play(crate::sound::Sound::Plate);
        }
        plate.pressed = pressed;
        let h = if plate.pressed {
            Plate::HEIGHT / 2.0
        } else {
            Plate::HEIGHT
        };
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
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut leader: Query<(&mut Piece, &Body, &crate::piece::Intent), With<Leader>>,
    mut cooldown: Local<f32>,
) {
    *cooldown -= time.delta_secs();
    let Ok((mut piece, body, intent)) = leader.single_mut() else {
        return;
    };
    if intent.dir == 0.0 || !body.blocked_x || *cooldown > 0.0 {
        return;
    }
    let front = if intent.dir > 0.0 {
        body.rect.max.x
    } else {
        body.rect.min.x
    };
    let probe = front + intent.dir * 4.0;
    let Some(rule) = game.door_between(piece.value, front, probe, body.rect.min.y) else {
        return;
    };
    game.toast(rule.refusal(piece.value));
    piece.wobble = 0.3;
    sfx.play(crate::sound::Sound::Nope);
    *cooldown = 2.5;
}

/// Doors look open to a leader they'd let through.
pub fn show_doors(
    leader: Query<&Piece, With<Leader>>,
    doors: Query<(&NumberDoor, &Children)>,
    mut panels: Query<&mut Sprite, With<DoorPanel>>,
) {
    let value = leader.single().map(|p| p.value).ok();
    for (door, children) in &doors {
        let open = value.is_some_and(|v| door.rule.admits(v));
        for c in children.iter() {
            if let Ok(mut s) = panels.get_mut(c) {
                s.color.set_alpha(if open { 0.3 } else { 0.8 });
            }
        }
    }
}

pub fn checkpoints(
    mut game: ResMut<Game>,
    mut flags: Query<(&mut CheckpointFlag, &Children)>,
    mut cloth: Query<&mut Sprite, With<FlagCloth>>,
    pieces: Query<(&Piece, &Body)>,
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

pub fn reach_exit(
    mut game: ResMut<Game>,
    mut sfx: ResMut<crate::sound::Sfx>,
    mut fx: ResMut<crate::fx::Fx>,
    exits: Query<&ExitFlag>,
    leader: Query<&Body, With<Leader>>,
) {
    if game.phase != Phase::Playing {
        return;
    }
    for body in &leader {
        if exits.iter().any(|x| x.0.overlaps(&body.rect)) {
            game.phase = Phase::Complete;
            sfx.play(crate::sound::Sound::Complete);
            fx.add(crate::fx::Burst::confetti(body.rect.center()));
            game.split_select = None;
            game.action_menu = None;
        }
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
    if !leaders.is_empty() || game.pending_load.is_some() {
        return;
    }
    let next = pieces.iter_mut().min_by_key(|(_, p)| (p.parked, p.order));
    match next {
        Some((e, mut p)) => {
            p.parked = false;
            commands.entity(e).insert(Leader);
        }
        None => {
            game.split_select = None;
            game.action_menu = None;
            spawn_at_checkpoint(&mut commands, &mut game);
        }
    }
}
