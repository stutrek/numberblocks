//! Spawning a level's tiles and entities into the Bevy world.

use bevy::prelude::*;

use crate::game::{Checkpoint, Game, Levels, Phase};
use crate::hazards::{FireBar, Fireball};
use crate::input::{Action, Actions};
use crate::mechanisms::{CheckpointFlag, ExitFlag, Gate, Plate};
use crate::physics::TILE;
use crate::piece::{first_fit, shape, spawn_piece};
use crate::pickups::Pickup;
use crate::render::{Art, INK, spawn_tiles};

/// Everything that belongs to the current level; despawned on reload.
#[derive(Component)]
pub struct LevelEntity;

/// Dev keys: F5 reloads the project from disk, N skips a level.
pub fn dev_keys(mut actions: ResMut<Actions>, mut game: ResMut<Game>, mut levels: ResMut<Levels>) {
    if actions.take(Action::Reload) {
        levels.0 = crate::level::load_project();
        game.pending_load = Some(game.index.min(levels.0.len() - 1));
        info!("reloaded {} levels", levels.0.len());
    }
    if actions.take(Action::SkipLevel) {
        game.pending_load = Some((game.index + 1) % levels.0.len());
    }
}

pub fn load_pending_level(
    mut commands: Commands,
    mut game: ResMut<Game>,
    levels: Res<Levels>,
    art: Res<Art>,
    old: Query<Entity, With<LevelEntity>>,
) {
    let Some(index) = game.pending_load.take() else { return };
    for e in &old {
        commands.entity(e).despawn();
    }
    let level = levels.0[index].clone();
    game.level = level.clone();
    game.index = index;
    game.phase = Phase::Playing;
    game.split_select = None;
    game.next_order = 1;

    commands
        .spawn((LevelEntity, Transform::default(), Visibility::default()))
        .with_children(|c| spawn_tiles(c, &level.grid, &art));

    for e in &level.entities {
        let rect = e.rect();
        match e.kind.as_str() {
            "Block" => {
                let value = e.int("Value", 1).max(1) as u32;
                Pickup::spawn(&mut commands, value, rect.min, None);
            }
            "FireBar" => {
                let center = rect.center();
                let length = e.int("Length", 4).clamp(1, 12) as u32;
                let bar = commands
                    .spawn((
                        LevelEntity,
                        FireBar { center, length, speed: e.float("Speed", 90.0) as f32, angle: 0.0 },
                        Mesh2d(art.circle.clone()),
                        MeshMaterial2d(art.pivot_mat.clone()),
                        Transform::from_translation(center.extend(2.0)).with_scale(Vec3::splat(7.0)),
                    ))
                    .id();
                for i in 1..=length {
                    commands.spawn((
                        LevelEntity,
                        Fireball { bar, index: i },
                        Mesh2d(art.circle.clone()),
                        MeshMaterial2d(art.fire_mat.clone()),
                        Transform::from_translation(center.extend(3.0)).with_scale(Vec3::splat(Fireball::RADIUS)),
                        children![(
                            Mesh2d(art.circle.clone()),
                            MeshMaterial2d(art.fire_core_mat.clone()),
                            Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::splat(0.55)),
                        )],
                    ));
                }
            }
            "Plate" => {
                let weight = e.int("Weight", 2).max(1) as u32;
                let w = rect.size().x;
                commands.spawn((
                    LevelEntity,
                    Plate { rect, weight, target: e.string("Target"), pressed: false },
                    Sprite::from_color(Plate::COLOR, Vec2::new(w, Plate::HEIGHT)),
                    Transform::from_translation(Vec2::new(rect.center().x, rect.min.y + Plate::HEIGHT / 2.0).extend(1.0)),
                    children![(
                        Text2d::new(weight.to_string()),
                        TextFont::from_font_size(16.0),
                        TextColor(INK),
                        Transform::from_xyz(0.0, 14.0, 0.1),
                    )],
                ));
            }
            "Gate" => {
                commands.spawn((
                    LevelEntity,
                    Gate { rect, id: e.string("Id"), open: false },
                    Sprite::from_color(Gate::COLOR, rect.size()),
                    Transform::from_translation(rect.center().extend(1.0)),
                ));
            }
            "Checkpoint" => CheckpointFlag::spawn(&mut commands, rect),
            "Exit" => ExitFlag::spawn(&mut commands, rect),
            _ => {}
        }
    }

    // The player.
    let start = level.first("Start");
    let value = start.map(|s| s.int("Value", 1).max(1) as u32).unwrap_or(1);
    let anchor = start
        .map(|s| s.rect().min + Vec2::new(TILE / 2.0, 0.0))
        .unwrap_or(Vec2::new(TILE * 2.5, TILE));
    game.checkpoint = Checkpoint { anchor, value };
    spawn_at_checkpoint(&mut commands, &mut game);
}

/// Spawn a fresh leader at the last checkpoint.
pub fn spawn_at_checkpoint(commands: &mut Commands, game: &mut Game) {
    let Checkpoint { anchor, value } = game.checkpoint;
    let candidates = shape::fresh_candidates(value);
    let (s, rect) = first_fit(&game.level.grid, anchor, &candidates, &[])
        .unwrap_or_else(|| (candidates[0], crate::piece::rect_at(anchor, candidates[0])));
    let order = game.take_order();
    spawn_piece(commands, value, s, rect, order, true, 1.0);
}
