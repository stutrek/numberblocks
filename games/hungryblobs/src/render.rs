//! Pictures, all painted at startup, and the systems that move them to match
//! the `Game`. Only the sand's picture changes as you play.

use bevy::asset::RenderAssetUsages;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use kit::paint::{Canvas, arc, circle, rbox, segment, v};
use kit::theme::{GOLD, INK};

use crate::game::{AGAIN, CRITTER_R, Game, Phase, RESTART};
use crate::level;
use crate::sand::{Area, Grid, WORLD};

pub const SKY: Color = Color::srgb(0.66, 0.88, 0.97);
pub const SAND: Color = Color::srgb(0.96, 0.8, 0.47);
const SAND_EDGE: Color = Color::srgb(0.84, 0.62, 0.3);
/// The back of a tunnel.
const HOLLOW: Color = Color::srgb(0.6, 0.42, 0.27);
const ROCK: Color = Color::srgb(0.45, 0.47, 0.56);
const ROCK_EDGE: Color = Color::srgb(0.3, 0.31, 0.4);
pub const ROCK_LIGHT: Color = Color::srgb(0.7, 0.72, 0.8);
const BLOB: Color = Color::srgb(0.93, 0.36, 0.5);
const BLOB_DARK: Color = Color::srgb(0.8, 0.25, 0.41);
pub const CRITTER: Color = Color::srgb(0.35, 0.78, 0.33);
const BUTTON: Color = Color::srgb(0.2, 0.55, 0.9);

/// The ground's pictures have this many world units to a pixel.
const PIXEL: f32 = 2.0;

/// The blob and the bubbles wobble by flipping through pictures of a soft,
/// uneven outline, painted at startup. The last leads back to the first.
const WOBBLES: usize = 32;
const WOBBLES_PER_SECOND: f32 = 14.0;

/// Pictures to flip through, starting part way in.
#[derive(Component, Clone)]
pub struct Wobble(Vec<Handle<Image>>, usize);

/// Distance to an uneven circle. Slow waves run around the edge, some each
/// way, so it looks alive rather than spinning.
fn soft_circle(p: Vec2, c: Vec2, r: f32, turn: f32) -> f32 {
    let d = p - c;
    let a = d.to_angle();
    let wave = 0.035 * (2.0 * a + turn).sin()
        + 0.025 * (3.0 * a - turn + 1.0).sin()
        + 0.012 * (5.0 * a + 2.0 * turn).sin();
    d.length() - r * (1.0 + wave)
}

/// Things that spring back after something happens: 1 just after, down to 0.
#[derive(Resource, Default)]
pub struct Mood {
    pub chomp: f32,
    pub rock: f32,
    /// How far the blob has turned.
    roll: f32,
}

#[derive(Component)]
pub struct SandPicture(Handle<Image>);
#[derive(Component)]
pub struct Rock;
#[derive(Component)]
pub struct Blob;
/// The blob's skin, which turns as it rolls. Its face stays upright.
#[derive(Component)]
pub struct Skin;
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Face {
    Happy,
    /// Mouth wide open: a critter is near.
    Open,
    /// Puzzled: stuck.
    Hmm,
}
#[derive(Component)]
pub struct Critter(usize);
#[derive(Component)]
pub enum Button {
    Restart,
    Again,
}
#[derive(Component)]
pub struct Hand;

/// Paint part of a grid: `base` inside, darkening to `edge` at its edge.
fn paint_grid(data: &mut [u8], grid: &Grid, base: Color, edge: Color, area: Area) {
    let size = (WORLD / PIXEL).as_uvec2();
    let (base, edge) = (base.to_srgba(), edge.to_srgba());
    let lo = (area.0 / PIXEL).floor().max(Vec2::ZERO).as_uvec2();
    let hi = (area.1 / PIXEL).ceil().max(Vec2::ZERO).as_uvec2();
    for y in lo.y..hi.y.min(size.y) {
        for x in lo.x..hi.x.min(size.x) {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * PIXEL;
            let solid = grid.sample(p);
            // Speckles, the same every time.
            let h = (x / 2).wrapping_mul(0x9E37_79B1) ^ (y / 2).wrapping_mul(0x85EB_CA77);
            let grain = match (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D) >> 27 {
                0 => 0.93,
                1 => 1.05,
                _ => 1.0,
            };
            let inner = ((solid - 0.6) / 0.35).clamp(0.0, 1.0);
            let c = edge.mix(&base, inner);
            let alpha = ((solid - 0.5) * 3.0 + 0.5).clamp(0.0, 1.0);
            let i = (((size.y - 1 - y) * size.x + x) * 4) as usize;
            for (k, v) in [c.red * grain, c.green * grain, c.blue * grain, alpha]
                .into_iter()
                .enumerate()
            {
                data[i + k] = (v.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
}

fn grid_picture(grid: &Grid, base: Color, edge: Color) -> Image {
    let size = (WORLD / PIXEL).as_uvec2();
    let mut data = vec![0; (size.x * size.y * 4) as usize];
    paint_grid(&mut data, grid, base, edge, (Vec2::ZERO, WORLD));
    Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        // Kept in main memory too, to repaint the sand as it's rubbed.
        RenderAssetUsages::default(),
    )
}

fn skin_picture(turn: f32) -> Image {
    let mut c = Canvas::new(128, 128);
    let o = v(64.0, 64.0);
    c.fill(BLOB_DARK, |p| soft_circle(p, o, 58.0, turn));
    c.fill(BLOB, |p| soft_circle(p, o, 52.0, turn));
    // Spots near the edge, to see it roll.
    for i in 0..5 {
        let at = o + Vec2::from_angle(i as f32 * 1.2566) * 42.0;
        c.fill(BLOB_DARK, |p| circle(p, at, 6.0));
    }
    c.into_image()
}

fn face_picture(face: Face) -> Image {
    let mut c = Canvas::new(128, 128);
    for x in [44.0, 84.0] {
        c.fill(Color::WHITE, |p| circle(p, v(x, 50.0), 15.0));
        c.fill(INK, |p| circle(p, v(x + 2.0, 52.0), 8.0));
        c.fill(Color::WHITE, |p| circle(p, v(x + 5.0, 48.0), 3.0));
    }
    match face {
        Face::Happy => c.fill(INK, |p| {
            arc(p, v(64.0, 70.0), 18.0, 0.3, std::f32::consts::PI - 0.3, 3.5)
        }),
        Face::Open => {
            c.fill(INK, |p| circle(p, v(64.0, 87.0), 20.0));
            c.fill(Color::srgb(1.0, 0.55, 0.6), |p| {
                circle(p, v(64.0, 98.0), 17.0).max(circle(p, v(64.0, 87.0), 16.0))
            });
        }
        Face::Hmm => c.fill(INK, |p| segment(p, v(54.0, 88.0), v(76.0, 84.0), 3.5)),
    }
    c.into_image()
}

/// A little green critter in a bubble.
fn critter_picture(turn: f32) -> Image {
    let mut c = Canvas::new(128, 128);
    let o = v(64.0, 64.0);
    c.fill(Color::srgba(0.85, 0.96, 1.0, 0.4), |p| {
        soft_circle(p, o, 57.0, turn)
    });
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.85), |p| {
        soft_circle(p, o, 55.0, turn).abs() - 2.5
    });
    let dark = Color::srgb(0.2, 0.55, 0.22);
    for x in [-1.0, 1.0] {
        c.fill(dark, |p| {
            segment(p, v(64.0 + x * 10.0, 45.0), v(64.0 + x * 18.0, 24.0), 2.5)
        });
        c.fill(dark, |p| circle(p, v(64.0 + x * 18.0, 23.0), 6.0));
    }
    c.fill(dark, |p| rbox(p, v(64.0, 70.0), v(35.0, 31.0), 28.0));
    c.fill(CRITTER, |p| rbox(p, v(64.0, 70.0), v(31.0, 27.0), 25.0));
    for x in [52.0, 76.0] {
        c.fill(Color::WHITE, |p| circle(p, v(x, 64.0), 9.0));
        c.fill(INK, |p| circle(p, v(x, 65.0), 5.0));
    }
    c.fill(INK, |p| arc(p, v(64.0, 76.0), 8.0, 0.4, 2.74, 2.0));
    c.fill(Color::srgba(1.0, 1.0, 1.0, 0.9), |p| {
        segment(p, v(27.0, 40.0), v(37.0, 28.0), 4.0)
    });
    c.into_image()
}

/// A round button with a "go round again" arrow.
fn again_picture(color: Color) -> Image {
    let mut c = Canvas::new(192, 192);
    let o = v(96.0, 96.0);
    c.fill(Color::WHITE, |p| circle(p, o, 94.0));
    c.fill(color, |p| circle(p, o, 84.0));
    c.arc_arrow(Color::WHITE, o, 42.0, -2.6, 1.9, 9.0, 44.0);
    c.into_image()
}

/// A pointing hand; its fingertip is at the top of the picture.
fn hand_picture() -> Image {
    let mut c = Canvas::new(128, 160);
    let parts = |p: Vec2, grow: f32| {
        [
            segment(p, v(50.0, 20.0), v(50.0, 90.0), 12.0),
            segment(p, v(72.0, 74.0), v(72.0, 95.0), 12.0),
            segment(p, v(93.0, 82.0), v(93.0, 100.0), 11.0),
            segment(p, v(22.0, 88.0), v(42.0, 118.0), 11.0),
            rbox(p, v(70.0, 116.0), v(34.0, 32.0), 18.0),
        ]
        .into_iter()
        .fold(f32::MAX, f32::min)
            - grow
    };
    c.fill(INK, |p| parts(p, 5.0));
    c.fill(Color::WHITE, |p| parts(p, 0.0));
    for (x, y) in [(61.0, 78.0), (83.0, 86.0)] {
        c.fill(INK, |p| segment(p, v(x, y), v(x, y + 20.0), 1.5));
    }
    c.into_image()
}

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, game: Res<Game>) {
    commands.spawn((
        Camera2d,
        // The whole world always shows, whatever the window's shape.
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: WORLD.x,
                min_height: WORLD.y,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_translation((WORLD / 2.0).extend(0.0)),
    ));

    let mut wobble = |paint: fn(f32) -> Image, size: f32| {
        let frames: Vec<_> = (0..WOBBLES)
            .map(|i| images.add(paint(i as f32 / WOBBLES as f32 * std::f32::consts::TAU)))
            .collect();
        let sprite = Sprite {
            image: frames[0].clone(),
            custom_size: Some(Vec2::splat(size)),
            ..default()
        };
        (Wobble(frames, 0), sprite)
    };
    // The painted circles are a bit smaller than their pictures.
    let (critter_wobble, critter) = wobble(critter_picture, CRITTER_R * 2.4);
    // One unit in radius: the blob is scaled up to its size as it grows.
    let (skin_wobble, skin) = wobble(skin_picture, 128.0 / 58.0);
    let mut picture = |image: Image, size: Vec2| Sprite {
        image: images.add(image),
        custom_size: Some(size),
        ..default()
    };
    let middle = |z: f32| Transform::from_translation((WORLD / 2.0).extend(z));

    commands.spawn((
        picture(grid_picture(&level::backdrop(), HOLLOW, HOLLOW), WORLD),
        middle(0.0),
    ));
    let sand = picture(grid_picture(&game.ground.sand, SAND, SAND_EDGE), WORLD);
    commands.spawn((SandPicture(sand.image.clone()), sand, middle(1.0)));
    commands.spawn((
        Rock,
        picture(grid_picture(&game.ground.rock, ROCK, ROCK_EDGE), WORLD),
        middle(2.0),
    ));
    // Rock goes on past the world on a window of another shape. It overlaps
    // the world's edge a little, so no gap shows when the rock shakes.
    const FAR: f32 = 3000.0;
    const LAP: f32 = 7.0;
    let (w, h) = (WORLD.x, WORLD.y);
    for (min, max) in [
        (Vec2::new(-FAR, -FAR), Vec2::new(LAP, FAR)),
        (Vec2::new(w - LAP, -FAR), Vec2::new(w + FAR, FAR)),
        (Vec2::new(0.0, -FAR), Vec2::new(w, LAP)),
        // The walls, carried on up above the world.
        (Vec2::new(0.0, h), Vec2::new(level::WALL, FAR)),
        (Vec2::new(w - level::WALL, h), Vec2::new(w, FAR)),
    ] {
        commands.spawn((
            Sprite::from_color(ROCK, max - min),
            Transform::from_translation(((min + max) / 2.0).extend(2.5)),
        ));
    }

    for (i, c) in game.level.critters.iter().enumerate() {
        commands.spawn((
            Critter(i),
            Wobble(critter_wobble.0.clone(), i * 11),
            critter.clone(),
            Transform::from_translation(c.extend(3.0)),
        ));
    }

    let size = Vec2::splat(2.0);
    let faces = [Face::Happy, Face::Open, Face::Hmm].map(|f| (f, picture(face_picture(f), size)));
    commands
        .spawn((
            Blob,
            Transform::from_translation(game.blob.pos.extend(4.0)).with_scale(Vec3::new(
                game.blob.r,
                game.blob.r,
                1.0,
            )),
            Visibility::default(),
        ))
        .with_children(|blob| {
            blob.spawn((Skin, skin_wobble, skin));
            for (face, sprite) in faces {
                blob.spawn((face, sprite, Transform::from_xyz(0.0, 0.0, 0.1)));
            }
        });

    for (button, (at, r), color, z) in [
        (Button::Restart, RESTART, BUTTON, 6.0),
        (Button::Again, AGAIN, GOLD, 25.0),
    ] {
        commands.spawn((
            button,
            picture(again_picture(color), Vec2::splat(r * 2.0)),
            Transform::from_translation(at.extend(z)),
        ));
    }
    commands.spawn((
        Hand,
        picture(hand_picture(), Vec2::new(72.0, 90.0)),
        Transform::from_xyz(0.0, 0.0, 7.0),
        Visibility::Hidden,
    ));
}

pub fn draw_sand(
    mut game: ResMut<Game>,
    sand: Single<&SandPicture>,
    mut images: ResMut<Assets<Image>>,
) {
    if !game.ground.is_dirty() {
        return;
    }
    if let Some(area) = game.ground.take_dirty()
        && let Some(mut image) = images.get_mut(&sand.0)
        && let Some(data) = image.data.as_mut()
    {
        paint_grid(data, &game.ground.sand, SAND, SAND_EDGE, area);
    }
}

pub fn draw_blob(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut mood: ResMut<Mood>,
    mut blob: Single<&mut Transform, (With<Blob>, Without<Skin>)>,
    mut skin: Single<&mut Transform, With<Skin>>,
    mut faces: Query<(&Face, &mut Visibility)>,
) {
    let pos = game.last_pos.lerp(game.blob.pos, fixed.overstep_fraction());
    mood.roll -= (pos.x - blob.translation.x) / game.blob.r;
    blob.translation = pos.extend(4.0);
    skin.rotation = Quat::from_rotation_z(mood.roll);

    // A happy squash and stretch after eating, and a dance after winning.
    mood.chomp = (mood.chomp - time.delta_secs() * 2.0).max(0.0);
    let t = time.elapsed_secs();
    let mut squash = (mood.chomp * 18.0).sin() * 0.22 * mood.chomp;
    if game.phase == Phase::Complete {
        squash += (t * 9.0).sin() * 0.08;
    }
    blob.scale = Vec3::new(1.0 + squash, 1.0 - squash, 1.0);
    blob.scale *= Vec3::new(game.blob.r, game.blob.r, 1.0);

    let near = game.left().any(|c| c.distance(pos) < 110.0);
    let now = if near {
        Face::Open
    } else if game.stuck() {
        Face::Hmm
    } else {
        Face::Happy
    };
    for (face, mut shown) in &mut faces {
        shown.set_if_neq(if *face == now {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

pub fn draw_wobbles(time: Res<Time>, mut wobbly: Query<(&Wobble, &mut Sprite)>) {
    let now = (time.elapsed_secs() * WOBBLES_PER_SECOND) as usize;
    for (Wobble(frames, start), mut sprite) in &mut wobbly {
        let frame = &frames[(now + start) % frames.len()];
        if sprite.image != *frame {
            sprite.image = frame.clone();
        }
    }
}

pub fn draw_critters(
    time: Res<Time>,
    game: Res<Game>,
    mut critters: Query<(&Critter, &mut Transform, &mut Visibility)>,
) {
    for (c, mut at, mut shown) in &mut critters {
        shown.set_if_neq(if game.eaten[c.0] {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        let t = time.elapsed_secs() * 2.5 + c.0 as f32 * 2.0;
        at.translation.y = game.level.critters[c.0].y + t.sin() * 3.0;
        at.rotation = Quat::from_rotation_z((t * 0.7).sin() * 0.12);
    }
}

/// Rock shakes when it's rubbed: it felt that, but it isn't going anywhere.
pub fn draw_rock(
    time: Res<Time>,
    mut mood: ResMut<Mood>,
    mut rock: Single<&mut Transform, With<Rock>>,
) {
    mood.rock = (mood.rock - time.delta_secs() * 3.0).max(0.0);
    rock.translation.x = WORLD.x / 2.0 + (mood.rock * 25.0).sin() * 5.0 * mood.rock;
}

pub fn draw_buttons(
    time: Res<Time>,
    game: Res<Game>,
    mut buttons: Query<(&Button, &mut Transform, &mut Visibility)>,
) {
    let beat = (time.elapsed_secs() * 6.0).sin();
    for (button, mut at, mut shown) in &mut buttons {
        let (show, scale) = match button {
            Button::Restart if game.stuck() => (true, 1.1 + 0.15 * beat),
            Button::Restart => (true, 1.0),
            Button::Again => (game.phase == Phase::Complete, 1.0 + 0.05 * beat),
        };
        at.scale = Vec3::splat(scale);
        shown.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Until the player rubs some sand, a hand shows how.
pub fn draw_hint(
    time: Res<Time>,
    game: Res<Game>,
    hand: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<Hand>>,
) {
    let (mut at, mut sprite, mut shown) = hand.into_inner();
    if game.dug {
        shown.set_if_neq(Visibility::Hidden);
        return;
    }
    shown.set_if_neq(Visibility::Inherited);
    // Slide along, then fade out and start over.
    let t = (time.elapsed_secs() / 2.2).fract();
    let slide = (t / 0.75).min(1.0);
    let (a, b) = game.level.hint;
    let tip = a.lerp(b, slide * slide * (3.0 - 2.0 * slide));
    // From the picture's middle to its fingertip.
    at.translation = (tip + Vec2::new(8.0, -40.0)).extend(7.0);
    let alpha = (t / 0.1).min((1.0 - t) / 0.15).clamp(0.0, 1.0);
    sprite.color = Color::WHITE.with_alpha(alpha);
}
