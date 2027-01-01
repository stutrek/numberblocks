//! What's behind a level: a sky, drifting clouds, and rows of hills that
//! slide past slower the further off they are. Canyon levels have mesas and
//! cacti, and space has stars and clouds of light.
//!
//! Each layer is one mesh with its colours in its corners, so it's sharp on
//! any screen and costs next to nothing to draw. Layers repeat sideways
//! every `PERIOD`, and follow the camera (`move_backdrop`).

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::camera::ScalingMode;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use kit::rng::XorShift;

use super::art::{Paint, tinted};
use super::colors::{Scenery, darker, lighter, rgb, scenery};
use crate::game::Game;
use crate::level::LevelKind;
use crate::ui::toolbar::ScreenLayout;

/// How far along a layer repeats, in world px. Hills are made of waves that
/// fit it exactly, so there's no seam.
const PERIOD: f32 = 1536.0;
/// The view's height that layers are drawn for, in world px; they grow with
/// a bigger view (a level shown whole).
const VIEW_H: f32 = 548.0;
/// How far below its level's bottom a hill goes on.
const DEEP: f32 = 1200.0;

/// Everything in the backdrop hangs off one of these.
#[derive(Component)]
pub struct Backdrop;

/// A layer that repeats sideways.
#[derive(Component)]
pub struct Layer {
    /// How fast it goes past, next to the level itself (0 to 1).
    speed: f32,
    /// World px per second it drifts by itself.
    drift: f32,
    /// Stands on the level's bottom; otherwise it hangs in the sky.
    grounded: bool,
}

/// Fills the view, whatever its shape.
#[derive(Component)]
pub struct SkyFill;

/// Keeps its place in the view: an offset from the middle, in half views.
#[derive(Component)]
pub struct InSky(Vec2);

/// A star that twinkles.
#[derive(Component)]
pub struct Twinkle(f32);

/// A mesh being put together from coloured shapes.
#[derive(Default)]
struct Shapes {
    at: Vec<[f32; 3]>,
    color: Vec<[f32; 4]>,
    index: Vec<u32>,
}

impl Shapes {
    fn point(&mut self, p: Vec2, c: Color) -> u32 {
        // A hair nearer each time, so later shapes land on top.
        let z = self.at.len() as f32 * 1e-4;
        self.at.push([p.x, p.y, z]);
        self.color.push(c.to_linear().to_f32_array());
        self.at.len() as u32 - 1
    }

    /// Four corners, going round anticlockwise. One depth for the lot.
    fn quad(&mut self, corners: [Vec2; 4], colors: [Color; 4]) {
        let z = self.at.len() as f32 * 1e-4;
        let i: Vec<u32> = (0..4).map(|k| self.point(corners[k], colors[k])).collect();
        for k in &i {
            self.at[*k as usize][2] = z;
        }
        self.index.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
    }

    fn bar(&mut self, min: Vec2, max: Vec2, c: Color) {
        let corners = [min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)];
        self.quad(corners, [c; 4]);
    }

    fn disc(&mut self, at: Vec2, r: f32, c: Color) {
        let sides = (8.0 + r.sqrt() * 4.0).min(48.0) as u32;
        let z = self.at.len() as f32 * 1e-4;
        let mid = self.point(at, c);
        for i in 0..sides {
            let p = at + Vec2::from_angle(i as f32 / sides as f32 * TAU) * r;
            self.point(p, c);
        }
        for p in &mut self.at[mid as usize..] {
            p[2] = z;
        }
        for i in 0..sides {
            self.index
                .extend([mid, mid + 1 + i, mid + 1 + (i + 1) % sides]);
        }
    }

    /// A line with round ends.
    fn limb(&mut self, a: Vec2, b: Vec2, r: f32, c: Color) {
        let side = (b - a).normalize_or(Vec2::X).perp() * r;
        self.quad([a - side, b - side, b + side, a + side], [c; 4]);
        self.disc(a, r, c);
        self.disc(b, r, c);
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.color)
        .with_inserted_indices(Indices::U32(self.index))
    }
}

/// How high hill row `row` (0 is the furthest) stands at `x`, in world px
/// over the level's bottom.
pub fn hill_height(kind: LevelKind, row: usize, x: f32) -> f32 {
    let wave = |times: f32, shift: f32| (x / PERIOD * TAU * times + shift).sin();
    let (base, rise) = [(212.0, 44.0), (160.0, 38.0), (104.0, 28.0)][row];
    let r = row as f32;
    if kind == LevelKind::Rays {
        // Mesas: flat on top and below, with steep sides.
        let step = |h: f32| ((h + 0.1) * 4.5).clamp(0.0, 1.0);
        let big = step(wave(2.0 + r, r * 1.9 + 0.6));
        let small = step(wave(5.0 + r, r * 2.3) - 0.45);
        return base - 30.0 + rise * 1.7 * big.max(0.55 * small);
    }
    base + rise * (0.62 * wave(2.0 + r, r * 2.1) + 0.3 * wave(5.0 + r, r + 0.4))
}

/// Trees on the hills, as (place along the row, size).
fn trees(row: usize) -> Vec<(f32, f32)> {
    let mut rng = XorShift::new(row as u32 * 31 + 9);
    let count = [0, 9, 8][row];
    (0..count)
        .map(|i| {
            let gap = PERIOD / count as f32;
            let x = (i as f32 + 0.15 + 0.7 * rng.unit()) * gap;
            (x, (0.55 + 0.25 * row as f32) * (0.85 + 0.3 * rng.unit()))
        })
        .collect()
}

fn hills(kind: LevelKind, row: usize, look: &Scenery) -> Mesh {
    let mut s = Shapes::default();
    let color = look.hills[row];
    // Trees stand behind their hill's edge, so they're drawn first.
    for (x, size) in trees(row) {
        let foot = Vec2::new(x, hill_height(kind, row, x) - 4.0);
        let up = |dx: f32, dy: f32| foot + Vec2::new(dx, dy) * size;
        if kind == LevelKind::Rays {
            let green = color.mix(&rgb(86, 148, 92), 0.6);
            s.limb(up(0.0, 0.0), up(0.0, 40.0), 5.5 * size, green);
            s.limb(up(0.0, 15.0), up(-13.0, 15.0), 4.0 * size, green);
            s.limb(up(-13.0, 15.0), up(-13.0, 27.0), 4.0 * size, green);
            s.limb(up(0.0, 21.0), up(12.0, 21.0), 4.0 * size, green);
            s.limb(up(12.0, 21.0), up(12.0, 34.0), 4.0 * size, green);
        } else {
            let leaf = darker(color, 0.84);
            s.bar(
                up(-3.0, 0.0),
                up(3.0, 24.0),
                color.mix(&rgb(122, 84, 52), 0.7),
            );
            s.disc(up(0.0, 36.0), 18.0 * size, leaf);
            s.disc(up(-12.0, 29.0), 10.0 * size, leaf);
            s.disc(up(12.0, 30.0), 11.0 * size, leaf);
            s.disc(up(-6.0, 42.0), 6.5 * size, lighter(leaf, 0.16));
        }
    }
    // The hill, with a lighter band along its top, fading a little below.
    const STEP: f32 = 6.0;
    let band = lighter(color, 0.16);
    let low = darker(color, 0.93);
    let mut x = 0.0;
    while x < PERIOD {
        let (a, b) = (
            Vec2::new(x, hill_height(kind, row, x)),
            Vec2::new(x + STEP, hill_height(kind, row, x + STEP)),
        );
        let down = |p: Vec2, by: f32| p - Vec2::new(0.0, by);
        let floor = |p: Vec2| Vec2::new(p.x, 0.0);
        s.quad([down(a, 7.0), down(b, 7.0), b, a], [band; 4]);
        s.quad(
            [floor(a), floor(b), down(b, 7.0), down(a, 7.0)],
            [low, low, color, color],
        );
        x += STEP;
    }
    s.bar(Vec2::new(0.0, -DEEP), Vec2::new(PERIOD, 0.0), low);
    s.mesh()
}

/// Puffy clouds, flat underneath. Places are from the middle of the view.
fn clouds(color: Color) -> Mesh {
    let mut s = Shapes::default();
    for (x, y, k) in [
        (90.0, 150.0, 0.9),
        (420.0, 96.0, 0.65),
        (720.0, 176.0, 1.0),
        (1060.0, 118.0, 0.75),
        (1340.0, 188.0, 0.85),
    ] {
        let at = |dx: f32, dy: f32| Vec2::new(x, y) + Vec2::new(dx, dy) * k;
        for (c, lift) in [(darker(color, 0.93), 0.0), (color, 4.0)] {
            s.limb(at(-34.0, lift), at(36.0, lift), 13.0 * k, c);
            s.disc(at(-22.0, 9.0 + lift), 17.0 * k, c);
            s.disc(at(4.0, 18.0 + lift), 23.0 * k, c);
            s.disc(at(29.0, 9.0 + lift), 16.0 * k, c);
        }
    }
    s.mesh()
}

/// Little round stars, scattered the same way every time.
fn stars(seed: u32, count: u32, size: f32, sky: Color) -> Mesh {
    let mut rng = XorShift::new(seed);
    let mut s = Shapes::default();
    for _ in 0..count {
        let p = Vec2::new(rng.unit() * PERIOD, (rng.unit() - 0.5) * 2.4 * VIEW_H);
        let c = sky.mix(&Color::WHITE, 0.4 + 0.6 * rng.unit());
        s.disc(p, size * (0.5 + 0.5 * rng.unit()), c);
    }
    s.mesh()
}

/// Put up the backdrop for the level's kind, when that changes.
pub fn dress_backdrop(
    mut commands: Commands,
    game: Res<Game>,
    old: Query<Entity, With<Backdrop>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<ColorMaterial>>,
    mut shown: Local<Option<LevelKind>>,
) {
    let kind = game.level.kind;
    if *shown == Some(kind) {
        return;
    }
    *shown = Some(kind);
    for e in &old {
        commands.entity(e).despawn();
    }
    let look = scenery(kind);
    let paint = mats.add(Color::WHITE);

    let mut sky = Shapes::default();
    let [top, low] = look.sky;
    sky.quad(
        [
            Vec2::new(-0.5, -0.5),
            Vec2::new(0.5, -0.5),
            Vec2::new(0.5, 0.5),
            Vec2::new(-0.5, 0.5),
        ],
        [low, low, top, top],
    );
    commands.spawn((
        Backdrop,
        SkyFill,
        Mesh2d(meshes.add(sky.mesh())),
        MeshMaterial2d(paint.clone()),
        Transform::from_xyz(0.0, 0.0, -90.0),
    ));

    // A layer is four copies side by side, which fills any screen.
    let mut layer = |commands: &mut Commands, mesh: Mesh, layer: Layer, z: f32| {
        let mesh = meshes.add(mesh);
        commands
            .spawn((
                Backdrop,
                layer,
                Transform::from_xyz(0.0, 0.0, z),
                Visibility::default(),
            ))
            .with_children(|c| {
                for i in -2..2 {
                    c.spawn((
                        Mesh2d(mesh.clone()),
                        MeshMaterial2d(paint.clone()),
                        Transform::from_xyz(i as f32 * PERIOD, 0.0, 0.0),
                    ));
                }
            });
    };

    if kind == LevelKind::Rocket {
        for (seed, count, size, speed, z) in [(3, 190, 1.3, 0.04, -70.0), (8, 90, 2.1, 0.12, -60.0)]
        {
            let sky = top.mix(&low, 0.5);
            let l = Layer {
                speed,
                drift: 0.0,
                grounded: false,
            };
            layer(&mut commands, stars(seed, count, size, sky), l, z);
        }
        // Clouds of light, and a few big stars that twinkle.
        for (at, size, turn, color) in [
            (
                Vec2::new(0.45, 0.35),
                Vec2::new(900.0, 300.0),
                0.35,
                rgb(150, 90, 220),
            ),
            (
                Vec2::new(-0.6, -0.3),
                Vec2::new(800.0, 280.0),
                0.25,
                rgb(60, 130, 230),
            ),
        ] {
            commands.spawn((
                Backdrop,
                InSky(at),
                tinted(Paint::Glow, size, color.with_alpha(0.3)),
                Transform::from_xyz(0.0, 0.0, -80.0).with_rotation(Quat::from_rotation_z(turn)),
            ));
        }
        let mut rng = XorShift::new(21);
        for i in 0..14 {
            let at = Vec2::new(rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
            commands.spawn((
                Backdrop,
                InSky(at),
                Twinkle(i as f32 * 1.7),
                tinted(Paint::Twinkle, Vec2::splat(13.0), rgb(255, 243, 190)),
                Transform::from_xyz(0.0, 0.0, -55.0),
            ));
        }
        return;
    }

    let at = Vec2::new(-0.68, 0.62);
    for (size, color, z) in [
        (230.0, rgb(255, 246, 200).with_alpha(0.75), -80.0),
        (74.0, rgb(255, 224, 106), -79.0),
    ] {
        let p = if z == -80.0 { Paint::Glow } else { Paint::Dot };
        commands.spawn((
            Backdrop,
            InSky(at),
            tinted(p, Vec2::splat(size), color),
            Transform::from_xyz(0.0, 0.0, z),
        ));
    }
    let puff = if kind == LevelKind::Rays {
        rgb(255, 241, 222)
    } else {
        Color::WHITE
    };
    let sail = Layer {
        speed: 0.06,
        drift: 5.0,
        grounded: false,
    };
    layer(&mut commands, clouds(puff), sail, -75.0);
    for row in 0..3 {
        let l = Layer {
            speed: [0.12, 0.25, 0.42][row],
            drift: 0.0,
            grounded: true,
        };
        layer(
            &mut commands,
            hills(kind, row, &look),
            l,
            -70.0 + row as f32 * 8.0,
        );
    }
}

/// Keep the backdrop in view, each layer sliding at its own speed.
pub fn move_backdrop(
    time: Res<Time>,
    screen: Res<ScreenLayout>,
    window: Single<&Window, With<PrimaryWindow>>,
    cam: Single<(&Transform, &Projection), With<Camera2d>>,
    mut parts: ParamSet<(
        Query<&mut Transform, (With<SkyFill>, Without<Camera2d>)>,
        Query<(&Layer, &mut Transform), Without<Camera2d>>,
        Query<(&InSky, Option<&Twinkle>, &mut Transform), Without<Camera2d>>,
    )>,
) {
    let (cam, projection) = cam.into_inner();
    let Projection::Orthographic(o) = projection else {
        return;
    };
    let ScalingMode::FixedVertical { viewport_height } = o.scaling_mode else {
        return;
    };
    let view = Vec2::new(
        viewport_height * window.width() / window.height().max(1.0),
        viewport_height,
    );
    let cam = cam.translation.truncate();
    let t = time.elapsed_secs();
    let scale = (view.y / VIEW_H).max(1.0);
    // The middle of the part of the view above the toolbar, and where that
    // is with the camera as low as it goes.
    let bar = screen.reserved_bottom() / window.height().max(1.0) * view.y;
    let open = Vec2::new(view.x, view.y - bar);
    let mid = cam + Vec2::new(0.0, bar / 2.0);
    let rise = mid.y - open.y / 2.0;

    for mut tf in &mut parts.p0() {
        tf.translation = cam.extend(tf.translation.z);
        tf.scale = (view * 1.02).extend(1.0);
    }
    for (l, mut tf) in &mut parts.p1() {
        let along = (cam.x * l.speed / scale - t * l.drift).rem_euclid(PERIOD);
        let y = if l.grounded {
            rise * (1.0 - l.speed * 0.8)
        } else {
            mid.y
        };
        let x = cam.x - (along - PERIOD / 2.0) * scale;
        tf.translation = Vec2::new(x, y).extend(tf.translation.z);
        tf.scale = Vec3::new(scale, scale, 1.0);
    }
    for (place, twinkle, mut tf) in &mut parts.p2() {
        tf.translation = (mid + place.0 * open / 2.0).extend(tf.translation.z);
        let blink = twinkle.map_or(1.0, |w| 0.75 + 0.45 * (t * 1.8 + w.0).sin());
        tf.scale = Vec3::new(scale * blink, scale * blink, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hills_join_up_where_they_repeat() {
        for kind in [LevelKind::Land, LevelKind::Rays, LevelKind::Race] {
            for row in 0..3 {
                let (a, b) = (hill_height(kind, row, 0.0), hill_height(kind, row, PERIOD));
                assert!((a - b).abs() < 0.5, "{kind:?} row {row}: {a} then {b}");
            }
        }
    }
}
