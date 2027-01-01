//! Level art: the ground, with grass, sand or dust on top, flowers, lava,
//! spikes and platforms.

use bevy::prelude::*;

use super::art::{
    FLOWERS, GRASS_H, GRASS_SPILL, PEBBLES, Paint, WAVE_H, grass_tint, pic, rounded, tinted,
};
use super::colors::{RED, WHITE, darker, rgb, scenery};
use crate::level::LevelKind;
use crate::physics::{TILE, Tile, TileGrid};

const LAVA: Color = rgb(244, 81, 30);
/// How many tiles the ground goes on for past the level's bottom and sides,
/// where the camera can look.
const BEYOND: f32 = 14.0;

/// The body of a lava tile, whose colour throbs.
#[derive(Component)]
pub struct LavaTile;
/// The waves on top of a lava tile, which slide along.
#[derive(Component)]
pub struct LavaWaves;
/// A bubble rising in lava: where it starts, and how far through its rise.
#[derive(Component)]
pub struct LavaBubble {
    from: Vec2,
    phase: f32,
}

/// A number that looks random but is always the same for a tile.
fn scatter(x: i32, y: i32, salt: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1)
        ^ (y as u32).wrapping_mul(0x85eb_ca77)
        ^ salt.wrapping_mul(0xc2b2_ae3d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^ h >> 13
}

/// Spawn sprites for every non-empty tile, as children of `c`. Tiles in
/// `bare` (up to but not including its max) are drawn by someone else.
pub fn spawn_tiles(c: &mut ChildSpawnerCommands, grid: &TileGrid, kind: LevelKind, bare: IRect) {
    let look = scenery(kind);
    let size = Vec2::splat(TILE);
    let solid = |x: i32, y: i32| grid.get(x, y) == Tile::Solid;
    let mut put = |sprite: Sprite, at: Vec2, z: f32| {
        c.spawn((sprite, Transform::from_translation(at.extend(z))));
    };

    // Past the edges: the bottom row goes on down, and the sides go on out.
    for x in 0..grid.width {
        let below = match grid.get(x, 0) {
            Tile::Solid => look.earth,
            Tile::Lava => LAVA,
            _ => continue,
        };
        let at = Vec2::new((x as f32 + 0.5) * TILE, -BEYOND * TILE / 2.0);
        put(
            Sprite::from_color(below, Vec2::new(TILE, BEYOND * TILE)),
            at,
            0.0,
        );
    }
    for (x, side) in [(0, -1.0), (grid.width - 1, 1.0)] {
        // From the ground up to the first gap.
        let rows = (0..grid.height).take_while(|&y| solid(x, y)).count() as f32;
        if rows == 0.0 {
            continue;
        }
        let edge = if side < 0.0 { 0.0 } else { grid.size_px().x };
        let w = BEYOND * TILE;
        put(
            Sprite::from_color(look.earth, Vec2::new(w, (rows + BEYOND) * TILE)),
            Vec2::new(edge + side * w / 2.0, (rows - BEYOND) * TILE / 2.0),
            0.0,
        );
        for i in 0..BEYOND as i32 {
            put(
                tinted(
                    Paint::Grass(0),
                    Vec2::new(TILE + 2.0 * GRASS_SPILL, GRASS_H),
                    grass_tint(look.top),
                ),
                Vec2::new(
                    edge + side * (i as f32 + 0.5) * TILE,
                    rows * TILE + 0.5 - GRASS_H / 2.0,
                ),
                0.018 + (i % 2) as f32 * 0.001,
            );
        }
    }

    for y in 0..grid.height {
        for x in 0..grid.width {
            let base = Vec2::new(x as f32, y as f32) * TILE;
            let center = base + size / 2.0;
            match grid.get(x, y) {
                Tile::Solid => {
                    let p = IVec2::new(x, y);
                    if p.cmpge(bare.min).all() && p.cmplt(bare.max).all() {
                        continue;
                    }
                    let (l, r) = (solid(x - 1, y), solid(x + 1, y));
                    let (up, down) = (grid.get(x, y + 1), y == 0 || solid(x, y - 1));
                    // Lava runs right up to the ground beside it.
                    let wet = |x: i32| grid.get(x, y) == Tile::Lava;
                    let capped = up != Tile::Solid;
                    let corner = |bit: u8, on: bool| if on { bit } else { 0 };
                    let corners = corner(1, capped && !l && !wet(x - 1))
                        | corner(2, capped && !r && !wet(x + 1))
                        | corner(4, !down && !r)
                        | corner(8, !down && !l);
                    put(
                        tinted(Paint::Ground(corners), size, look.earth),
                        center,
                        0.0,
                    );
                    let n = scatter(x, y, 1);
                    if kind != LevelKind::Race && n % 5 < 3 {
                        let p = Paint::Pebbles((n / 7 % PEBBLES as u32) as u8);
                        let mut stones = pic(p, size);
                        stones.flip_x = n & 1 == 0;
                        put(stones, center, 0.01);
                    }
                    // Nothing grows under lava.
                    if !capped || up == Tile::Lava {
                        continue;
                    }
                    if kind == LevelKind::Race {
                        // A toy racetrack's kerb.
                        let stripe = if x.rem_euclid(2) == 0 { WHITE } else { RED };
                        let h = 7.0;
                        let at = Vec2::new(center.x, base.y + TILE - h / 2.0);
                        put(Sprite::from_color(stripe, Vec2::new(TILE, h)), at, 0.02);
                        continue;
                    }
                    // Grass rounds off at a drop, and runs on past the sides.
                    let ends = corner(1, !l && x > 0) | corner(2, !r && x + 1 < grid.width);
                    put(
                        tinted(
                            Paint::Grass(ends),
                            Vec2::new(TILE + 2.0 * GRASS_SPILL, GRASS_H),
                            grass_tint(look.top),
                        ),
                        Vec2::new(center.x, base.y + TILE + 0.5 - GRASS_H / 2.0),
                        // Each a little nearer, so neighbours don't flicker.
                        0.02 + (x % 2) as f32 * 0.001,
                    );
                    let n = scatter(x, y, 2);
                    if kind == LevelKind::Land && up == Tile::Empty && n % 7 < 2 {
                        let p = Paint::Flower((n / 11 % FLOWERS as u32) as u8);
                        let dx = (n / 50 % 18) as f32 - 9.0;
                        put(
                            pic(p, Vec2::new(14.0, 18.0)),
                            Vec2::new(center.x + dx, base.y + TILE + 7.0),
                            -0.01,
                        );
                    }
                }
                Tile::Spikes => {
                    let h = 24.0;
                    put(
                        pic(Paint::Spikes, Vec2::new(TILE, h)),
                        Vec2::new(center.x, base.y + h / 2.0),
                        0.0,
                    );
                }
                Tile::OneWay => {
                    // One plank for the whole run.
                    let plank = |x: i32| grid.get(x, y) == Tile::OneWay;
                    if plank(x - 1) {
                        continue;
                    }
                    let run = (x..grid.width).take_while(|&x| plank(x)).count() as f32;
                    let (w, h) = (run * TILE, 11.0);
                    let at = Vec2::new(base.x + w / 2.0, base.y + TILE - h / 2.0);
                    let wood = rgb(214, 158, 92);
                    put(rounded(darker(wood, 0.66), Vec2::new(w, h), 5.0), at, 0.0);
                    put(
                        rounded(wood, Vec2::new(w - 4.0, h - 4.5), 3.0),
                        at + Vec2::new(0.0, 0.8),
                        0.01,
                    );
                    put(
                        rounded(rgb(243, 203, 146), Vec2::new(w - 9.0, 2.4), 1.0),
                        at + Vec2::new(0.0, 2.2),
                        0.02,
                    );
                }
                Tile::Lava | Tile::Empty => {}
            }
        }
    }

    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get(x, y) != Tile::Lava {
                continue;
            }
            let base = Vec2::new(x as f32, y as f32) * TILE;
            let deep = grid.get(x, y + 1) == Tile::Lava;
            let h = if deep { TILE } else { TILE - 8.0 };
            let body = Vec2::new(base.x + TILE / 2.0, base.y + h / 2.0);
            c.spawn((
                LavaTile,
                Sprite::from_color(LAVA, Vec2::new(TILE, h)),
                Transform::from_translation(body.extend(0.0)),
            ));
            if deep {
                continue;
            }
            c.spawn((
                LavaWaves,
                pic(Paint::Waves, Vec2::new(TILE, WAVE_H)),
                Transform::from_xyz(base.x + TILE / 2.0, base.y + TILE - 5.5, 0.012),
            ));
            let n = scatter(x, y, 3);
            c.spawn((
                LavaBubble {
                    from: base + Vec2::new(6.0 + (n % 20) as f32, 3.0),
                    phase: (n / 32 % 100) as f32 / 100.0,
                },
                tinted(Paint::Dot, Vec2::splat(7.0), rgb(255, 190, 80)),
                Transform::from_xyz(base.x, base.y, 0.011),
            ));
        }
    }
}

pub fn animate_lava(
    time: Res<Time>,
    mut tiles: Query<&mut Sprite, (With<LavaTile>, Without<LavaWaves>)>,
    mut waves: Query<&mut Sprite, With<LavaWaves>>,
    mut bubbles: Query<(&LavaBubble, &mut Transform), Without<LavaTile>>,
) {
    let t = time.elapsed_secs();
    // All together, or the edges between the tiles show.
    let k = 0.5 + 0.5 * (t * 2.0).sin();
    for mut s in &mut tiles {
        s.color = Color::srgb(0.95, 0.3 + 0.07 * k, 0.11);
    }
    // Slide a tile-wide window along the picture, which is two tiles wide
    // and repeats every tile.
    let w = TILE * 3.0;
    let x = (t * 0.35).fract() * w;
    for mut s in &mut waves {
        s.rect = Some(Rect::new(x, 0.0, x + w, WAVE_H * 3.0));
    }
    for (b, mut tf) in &mut bubbles {
        let k = (t * 0.45 + b.phase).fract();
        tf.translation.x = b.from.x + (k * 9.0 + b.phase * 6.0).sin() * 1.5;
        tf.translation.y = b.from.y + k * (TILE - 13.0);
        tf.scale = Vec3::splat((k * std::f32::consts::PI).sin().max(0.01));
    }
}
