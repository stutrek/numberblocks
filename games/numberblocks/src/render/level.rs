//! Level art: tiles themed per level kind, starry space, shared meshes.

use bevy::prelude::*;

use super::colors::{darker, rgb};
use crate::level::LevelKind;
use crate::physics::{TILE, Tile, TileGrid};
use crate::util::XorShift;

#[derive(Resource)]
pub struct Art {
    pub circle: Handle<Mesh>,
    pub spike: Handle<Mesh>,
    pub spike_mat: Handle<ColorMaterial>,
    pub fire_mat: Handle<ColorMaterial>,
    pub fire_core_mat: Handle<ColorMaterial>,
    pub pivot_mat: Handle<ColorMaterial>,
    pub rock_mat: Handle<ColorMaterial>,
    pub crater_mat: Handle<ColorMaterial>,
}

pub fn setup_art(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<ColorMaterial>>,
) {
    let h = TILE * 0.7;
    let w = TILE / 3.0;
    commands.insert_resource(Art {
        circle: meshes.add(Circle::new(1.0)),
        spike: meshes.add(Triangle2d::new(
            Vec2::new(-w / 2.0, 0.0),
            Vec2::new(w / 2.0, 0.0),
            Vec2::new(0.0, h),
        )),
        spike_mat: mats.add(rgb(170, 176, 184)),
        fire_mat: mats.add(rgb(255, 110, 20)),
        fire_core_mat: mats.add(rgb(255, 230, 90)),
        pivot_mat: mats.add(rgb(60, 50, 50)),
        rock_mat: mats.add(rgb(128, 118, 110)),
        crater_mat: mats.add(rgb(96, 88, 82)),
    });
}

#[derive(Component)]
pub struct LavaTile;

/// Spawn sprites for every non-empty tile, as children of `parent`.
pub fn spawn_tiles(c: &mut ChildSpawnerCommands, grid: &TileGrid, art: &Art, kind: LevelKind) {
    let (earth, grass) = match kind {
        LevelKind::Land => (rgb(122, 82, 48), rgb(88, 178, 72)),
        LevelKind::Rays => (rgb(190, 96, 58), rgb(232, 150, 92)),
        LevelKind::Rocket => (rgb(110, 108, 120), rgb(170, 168, 180)),
        LevelKind::Race => (rgb(84, 86, 96), rgb(245, 245, 240)),
    };
    if kind == LevelKind::Rocket {
        // Stars, scattered the same way every time.
        let mut rng = XorShift::new(12345);
        let mut rand = move || rng.unit();
        let size = grid.size_px();
        for _ in 0..(grid.width * grid.height / 10) {
            let p = Vec2::new(rand() * size.x, rand() * size.y);
            let s = 1.5 + rand() * 2.5;
            c.spawn((
                Sprite::from_color(
                    Color::srgba(1.0, 1.0, 1.0, 0.4 + rand() * 0.6),
                    Vec2::splat(s),
                ),
                Transform::from_translation(p.extend(-1.0)),
            ));
        }
    }
    for y in 0..grid.height {
        for x in 0..grid.width {
            let t = grid.get(x, y);
            let base = Vec2::new(x as f32, y as f32) * TILE;
            let center = base + Vec2::splat(TILE / 2.0);
            match t {
                Tile::Solid => {
                    let shade = if (x + y) % 2 == 0 {
                        earth
                    } else {
                        darker(earth, 0.92)
                    };
                    c.spawn((
                        Sprite::from_color(shade, Vec2::splat(TILE)),
                        Transform::from_translation(center.extend(0.0)),
                    ));
                    if grid.get(x, y + 1) != Tile::Solid {
                        c.spawn((
                            Sprite::from_color(grass, Vec2::new(TILE, 8.0)),
                            Transform::from_translation(
                                Vec2::new(center.x, base.y + TILE - 4.0).extend(0.01),
                            ),
                        ));
                    }
                }
                Tile::Lava => {
                    c.spawn((
                        LavaTile,
                        Sprite::from_color(rgb(255, 90, 31), Vec2::new(TILE, TILE - 6.0)),
                        Transform::from_translation(
                            Vec2::new(center.x, base.y + (TILE - 6.0) / 2.0).extend(0.0),
                        ),
                    ));
                    c.spawn((
                        Sprite::from_color(rgb(255, 180, 60), Vec2::new(TILE, 5.0)),
                        Transform::from_translation(
                            Vec2::new(center.x, base.y + TILE - 8.0).extend(0.01),
                        ),
                    ));
                }
                Tile::Spikes => {
                    for i in 0..3 {
                        let sx = base.x + TILE / 6.0 + i as f32 * TILE / 3.0;
                        c.spawn((
                            Mesh2d(art.spike.clone()),
                            MeshMaterial2d(art.spike_mat.clone()),
                            Transform::from_translation(Vec3::new(sx, base.y, 0.0)),
                        ));
                    }
                }
                Tile::OneWay => {
                    c.spawn((
                        Sprite::from_color(rgb(200, 163, 106), Vec2::new(TILE, 8.0)),
                        Transform::from_translation(
                            Vec2::new(center.x, base.y + TILE - 4.0).extend(0.0),
                        ),
                    ));
                }
                Tile::Empty => {}
            }
        }
    }
}

pub fn animate_lava(time: Res<Time>, mut q: Query<(&mut Sprite, &Transform), With<LavaTile>>) {
    let t = time.elapsed_secs();
    for (mut s, tf) in &mut q {
        let k = 0.5 + 0.5 * (t * 3.0 + tf.translation.x * 0.05).sin();
        s.color = Color::srgb(1.0, 0.33 + 0.12 * k, 0.1);
    }
}
