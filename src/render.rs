//! Drawing: block colours per number, piece visuals, and level art.

use bevy::prelude::*;

use crate::game::Game;
use crate::piece::shape::Shape;
use crate::piece::{Body, Leader, Piece};
use crate::physics::{TILE, Tile, TileGrid};

// ------------------------------------------------------------------ colours

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

pub const RED: Color = rgb(232, 38, 43);
const ORANGE: Color = rgb(247, 147, 30);
const YELLOW: Color = rgb(255, 210, 31);
const GREEN: Color = rgb(61, 181, 74);
const CYAN: Color = rgb(46, 183, 232);
const INDIGO: Color = rgb(106, 75, 163);
const MAGENTA: Color = rgb(229, 0, 126);
const WHITE: Color = rgb(255, 255, 255);
const RAINBOW: [Color; 7] = [
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    rgb(46, 150, 232),
    rgb(59, 75, 168),
    rgb(142, 68, 173),
];
const GREYS: [Color; 3] = [rgb(94, 96, 100), rgb(142, 144, 148), rgb(191, 193, 196)];

pub const SKY: Color = rgb(159, 216, 245);
pub const INK: Color = rgb(30, 30, 50);

fn darker(c: Color, f: f32) -> Color {
    let s = c.to_srgba();
    Color::srgb(s.red * f, s.green * f, s.blue * f)
}

/// Colour of the `j`th block (counting from the bottom-left, row by row) of
/// a number below 10.
fn small_number_color(n: u32, j: u32) -> Color {
    match n {
        1 => RED,
        2 => ORANGE,
        3 => YELLOW,
        4 => GREEN,
        5 => CYAN,
        6 => INDIGO,
        7 => RAINBOW[(j % 7) as usize],
        8 => MAGENTA,
        9 => GREYS[((j / 3) % 3) as usize],
        _ => WHITE,
    }
}

/// (fill, border) for block `i` of a piece worth `value`. Numbers above 10
/// are tens in the 10 style (white with red borders) plus the remainder in
/// its own colours.
pub fn block_style(value: u32, i: u32) -> (Color, Color) {
    let tens = value / 10 * 10;
    if i < tens {
        return (WHITE, RED);
    }
    let rem = value - tens;
    let fill = small_number_color(rem, i - tens);
    (fill, darker(fill, 0.72))
}

// ------------------------------------------------------------------ pieces

#[derive(Clone, Copy, PartialEq, Debug)]
struct VisualKey {
    value: u32,
    shape: Shape,
    parked: bool,
    facing_right: bool,
    split_k: Option<u32>,
    marker: bool,
}

/// What a piece's children were last built for; rebuilt when it changes.
#[derive(Component, Default)]
pub struct PieceVisual(Option<VisualKey>);

pub fn rebuild_piece_visuals(
    mut commands: Commands,
    game: Res<Game>,
    mut pieces: Query<(Entity, &Piece, &mut PieceVisual, Has<Leader>)>,
) {
    let count = pieces.iter().count();
    for (e, p, mut vis, leader) in &mut pieces {
        let key = VisualKey {
            value: p.value,
            shape: p.shape,
            parked: p.parked,
            facing_right: p.facing >= 0.0,
            split_k: if leader { game.split_select } else { None },
            marker: leader && count > 1,
        };
        if vis.0 == Some(key) {
            continue;
        }
        vis.0 = Some(key);
        commands.entity(e).despawn_children();
        commands.entity(e).with_children(|c| build_piece(c, key));
    }
}

fn build_piece(c: &mut ChildSpawnerCommands, k: VisualKey) {
    let (cols, rows) = (k.shape.cols, k.shape.rows);
    let size = Vec2::new(cols as f32, rows as f32) * TILE;
    for r in 0..rows {
        for col in 0..cols {
            let i = r * cols + col;
            let (fill, border) = block_style(k.value, i);
            let center = Vec2::new(col as f32 + 0.5, r as f32 + 0.5) * TILE;
            c.spawn((Sprite::from_color(border, Vec2::splat(TILE)), Transform::from_translation(center.extend(0.0))));
            c.spawn((
                Sprite::from_color(fill, Vec2::splat(TILE - 6.0)),
                Transform::from_translation(center.extend(0.01)),
            ));
            if let Some(split) = k.split_k
                && i >= k.value - split
            {
                c.spawn((
                    Sprite::from_color(Color::srgba(1.0, 1.0, 1.0, 0.55), Vec2::splat(TILE - 6.0)),
                    Transform::from_translation(center.extend(0.02)),
                ));
            }
        }
    }

    // Face, centred on the top row.
    let face_y = size.y - TILE * 0.42;
    let look = if k.facing_right { 2.0 } else { -2.0 };
    for side in [-1.0, 1.0] {
        let eye = Vec2::new(size.x / 2.0 + side * 7.0, face_y);
        if k.parked {
            c.spawn((Sprite::from_color(INK, Vec2::new(9.0, 2.5)), Transform::from_translation(eye.extend(0.1))));
        } else {
            c.spawn((Sprite::from_color(WHITE, Vec2::new(9.0, 11.0)), Transform::from_translation(eye.extend(0.1))));
            c.spawn((
                Sprite::from_color(INK, Vec2::new(4.5, 6.0)),
                Transform::from_translation((eye + Vec2::new(look, -1.0)).extend(0.11)),
            ));
        }
    }
    c.spawn((
        Sprite::from_color(INK, Vec2::new(10.0, 3.0)),
        Transform::from_translation(Vec2::new(size.x / 2.0, size.y - TILE * 0.75).extend(0.1)),
    ));

    // Number label above the piece.
    c.spawn((
        Text2d::new(k.value.to_string()),
        TextFont::from_font_size(20.0),
        TextColor(INK),
        Transform::from_translation(Vec2::new(size.x / 2.0, size.y + 14.0).extend(0.2)),
    ));
    if k.marker {
        c.spawn((
            Sprite::from_color(WHITE, Vec2::splat(10.0)),
            Transform::from_translation(Vec2::new(size.x / 2.0, size.y + 34.0).extend(0.2))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
        ));
    }
}

pub fn sync_piece_transforms(time: Res<Time>, mut q: Query<(&Body, &Piece, &mut Transform, &mut Visibility)>) {
    let t = time.elapsed_secs();
    for (body, p, mut tf, mut vis) in &mut q {
        let wobble = if p.wobble > 0.0 { (t * 60.0).sin() * 3.0 } else { 0.0 };
        tf.translation = (body.rect.min + Vec2::new(wobble, 0.0)).extend(10.0);
        let blink = p.invulnerable > 0.0 && (t * 12.0).sin() < 0.0;
        *vis = if blink { Visibility::Hidden } else { Visibility::Inherited };
    }
}

// ------------------------------------------------------------------ level art

#[derive(Resource)]
pub struct Art {
    pub circle: Handle<Mesh>,
    pub spike: Handle<Mesh>,
    pub spike_mat: Handle<ColorMaterial>,
    pub fire_mat: Handle<ColorMaterial>,
    pub fire_core_mat: Handle<ColorMaterial>,
    pub pivot_mat: Handle<ColorMaterial>,
}

pub fn setup_art(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<ColorMaterial>>) {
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
    });
}

#[derive(Component)]
pub struct LavaTile;

/// Spawn sprites for every non-empty tile, as children of `parent`.
pub fn spawn_tiles(c: &mut ChildSpawnerCommands, grid: &TileGrid, art: &Art) {
    let earth = rgb(122, 82, 48);
    let grass = rgb(88, 178, 72);
    for y in 0..grid.height {
        for x in 0..grid.width {
            let t = grid.get(x, y);
            let base = Vec2::new(x as f32, y as f32) * TILE;
            let center = base + Vec2::splat(TILE / 2.0);
            match t {
                Tile::Solid => {
                    let shade = if (x + y) % 2 == 0 { earth } else { darker(earth, 0.92) };
                    c.spawn((Sprite::from_color(shade, Vec2::splat(TILE)), Transform::from_translation(center.extend(0.0))));
                    if grid.get(x, y + 1) != Tile::Solid {
                        c.spawn((
                            Sprite::from_color(grass, Vec2::new(TILE, 8.0)),
                            Transform::from_translation(Vec2::new(center.x, base.y + TILE - 4.0).extend(0.01)),
                        ));
                    }
                }
                Tile::Lava => {
                    c.spawn((
                        LavaTile,
                        Sprite::from_color(rgb(255, 90, 31), Vec2::new(TILE, TILE - 6.0)),
                        Transform::from_translation(Vec2::new(center.x, base.y + (TILE - 6.0) / 2.0).extend(0.0)),
                    ));
                    c.spawn((
                        Sprite::from_color(rgb(255, 180, 60), Vec2::new(TILE, 5.0)),
                        Transform::from_translation(Vec2::new(center.x, base.y + TILE - 8.0).extend(0.01)),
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
                        Transform::from_translation(Vec2::new(center.x, base.y + TILE - 4.0).extend(0.0)),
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
