//! Spawning a level's tiles and entities into the Bevy world.

use bevy::prelude::*;

use crate::game::{Checkpoint, Game, Levels, Phase};
use crate::hazards::{FireBar, Fireball};
use crate::input::{Action, Actions};
use crate::mechanisms::{CheckpointFlag, ExitFlag, Gate, Plate};
use crate::physics::TILE;
use crate::pickups::Pickup;
use crate::piece::{first_fit, shape, spawn_piece};
use crate::render::{Art, spawn_tiles};

/// Everything that belongs to the current level; despawned on reload.
#[derive(Component)]
pub struct LevelEntity;

/// Dev keys: F5 reloads the project from disk, N skips a level.
pub fn dev_keys(
    mut actions: ResMut<Actions>,
    mut game: ResMut<Game>,
    mut levels: ResMut<Levels>,
    progress: Res<crate::progress::Progress>,
) {
    if actions.take(Action::Reload) {
        let trail = levels.trail_len().max(progress.trail_frontier());
        levels.0 = crate::level::load_project();
        levels.extend_trail(trail);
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
    mut mats: ResMut<Assets<ColorMaterial>>,
    mut clear: ResMut<ClearColor>,
    old: Query<Entity, With<LevelEntity>>,
) {
    let Some(index) = game.pending_load.take() else {
        return;
    };
    for e in &old {
        commands.entity(e).despawn();
    }
    let level = levels.0[index].clone();
    game.level = level.clone();
    game.index = index;
    game.phase = Phase::Playing;
    game.close_choosers();
    game.next_order = 1;
    game.toast = None;
    game.found = 0;
    game.race = None;
    game.hidden = level
        .entities
        .iter()
        // Doublers and staircase blocks (which come back every round) don't count.
        .filter(|e| {
            e.kind == "Block"
                && !e.string("Op").eq_ignore_ascii_case("double")
                && e.int("Round", 0) == 0
        })
        .map(|e| e.int("Value", 1).max(1) as u32)
        .sum();
    clear.0 = crate::render::sky_for(level.kind);

    commands
        .spawn((
            LevelEntity,
            crate::stairs::TileLayer,
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|c| spawn_tiles(c, &level.grid, &art, level.kind));

    for e in &level.entities {
        let rect = e.rect();
        match e.kind.as_str() {
            // Staircase rounds put these out themselves (see `stairs`).
            "Block" | "Scenery" if e.int("Round", 0) > 0 => {}
            "Race" => crate::race::spawn_race(&mut commands, &level, rect),
            "Stairs" => {
                crate::stairs::spawn_staircase(&mut commands, &level, rect, e.size.x.max(1) as u32)
            }
            "Block" if e.string("Op").eq_ignore_ascii_case("double") => {
                Pickup::spawn_double(&mut commands, rect.min);
            }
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
                        FireBar {
                            center,
                            length,
                            speed: e.float("Speed", 90.0) as f32,
                            angle: 0.0,
                        },
                        Mesh2d(art.circle.clone()),
                        MeshMaterial2d(art.pivot_mat.clone()),
                        Transform::from_translation(center.extend(2.0))
                            .with_scale(Vec3::splat(7.0)),
                    ))
                    .id();
                for i in 1..=length {
                    commands.spawn((
                        LevelEntity,
                        Fireball { bar, index: i },
                        Mesh2d(art.circle.clone()),
                        MeshMaterial2d(art.fire_mat.clone()),
                        Transform::from_translation(center.extend(3.0))
                            .with_scale(Vec3::splat(Fireball::RADIUS)),
                        children![(
                            Mesh2d(art.circle.clone()),
                            MeshMaterial2d(art.fire_core_mat.clone()),
                            Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::splat(0.55)),
                        )],
                    ));
                }
            }
            "Plate" => Plate::spawn(
                &mut commands,
                rect,
                e.int("Weight", 2).max(1) as u32,
                e.string("Target"),
                e.string("Group"),
            ),
            "Gate" => {
                commands.spawn((
                    LevelEntity,
                    Gate {
                        rect,
                        id: e.string("Id"),
                        open: false,
                    },
                    Sprite::from_color(Gate::COLOR, rect.size()),
                    Transform::from_translation(rect.center().extend(1.0)),
                ));
            }
            "Ray" => {
                let k = e.int("K", 2).clamp(1, 20) as u32;
                crate::rays::spawn_ray(
                    &mut commands,
                    rect,
                    k,
                    crate::rays::parse_dir(&e.string("Dir")),
                );
            }
            "LaunchPad" => crate::rocket::spawn_launch_pad(&mut commands, rect),
            "Planet" => {
                let n = e.int("Number", 11).max(1) as u32;
                crate::rocket::spawn_planet(&mut commands, &art, &mut mats, rect, n);
            }
            "Asteroid" => {
                let offset = Vec2::new(e.float("DX", 0.0) as f32, e.float("DY", 0.0) as f32);
                crate::rocket::spawn_asteroid(
                    &mut commands,
                    &art,
                    rect,
                    offset,
                    e.float("Speed", 2.0) as f32,
                );
            }
            "NumberDoor" => {
                let rule = crate::numbers::DoorRule::parse(
                    &e.string("Rule"),
                    e.int("Number", 2).max(1) as u32,
                );
                crate::mechanisms::NumberDoor::spawn(&mut commands, rect, rule);
            }
            "Octonaughty" => crate::naughty::spawn_octonaughty(
                &mut commands,
                rect,
                e.float("Range", 12.0) as f32,
                e.float("Interval", 1.8) as f32,
            ),
            "Checkpoint" => CheckpointFlag::spawn(&mut commands, rect),
            "Exit" => ExitFlag::spawn(&mut commands, rect, e.int("Number", 0).max(0) as u32),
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
