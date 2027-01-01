//! Little pictures of levels for the level menu, painted from the level data
//! itself: its tiles, the starting piece, pickups, rays, doors and the exit.
//!
//! Short levels are shown whole. Long ones are drawn big enough to make out
//! and cropped to the stretch around the start.

use bevy::prelude::*;

use crate::level::{LevelData, LevelKind};
use crate::mechanisms::{Gate, Plate};
use crate::physics::Tile;
use crate::piece::shape::default_shape;
use crate::render::{block_style, hill_height, paint_block, ray_color, rgb, scenery};
use kit::paint::{Canvas, circle, rbox, segment};
use kit::rng::XorShift;

/// The size of the picture in pixels. It's shown at half this size, so it
/// stays sharp on high-density screens.
pub const W: usize = 556;
pub const H: usize = 240;

/// A long level is cropped rather than filling less than this much of the
/// picture's height.
const MIN_FILL: f32 = 0.75;

/// Where the level's tiles land on the canvas.
struct View {
    /// Canvas pixels per tile.
    s: f32,
    /// Leftmost tile shown.
    x0: f32,
    /// Canvas offset of the level's left edge and top edge.
    ox: f32,
    oy: f32,
    /// Level height in tiles.
    lh: f32,
}

impl View {
    fn new(level: &LevelData) -> Self {
        let (lw, lh) = (level.grid.width as f32, level.grid.height as f32);
        let fit = (W as f32 / lw).min(H as f32 / lh);
        let s = fit.max(H as f32 / lh * MIN_FILL);
        let shown = W as f32 / s;
        let (x0, ox) = if shown >= lw {
            (0.0, (W as f32 - lw * s) / 2.0)
        } else {
            // Start a little way left of the starting piece.
            let start = level.first("Start").map_or(0.0, |e| e.tile.x as f32);
            ((start - shown * 0.15).clamp(0.0, lw - shown), 0.0)
        };
        // Short levels sit on the bottom, with sky above.
        let oy = H as f32 - lh * s;
        Self { s, x0, ox, oy, lh }
    }

    /// A point in tiles (y up) to canvas pixels (y down).
    fn at(&self, x: f32, y: f32) -> Vec2 {
        Vec2::new(
            self.ox + (x - self.x0) * self.s,
            self.oy + (self.lh - y) * self.s,
        )
    }
}

/// Fill the box between two tile-space corners.
fn tile_box(c: &mut Canvas, v: &View, color: Color, x: f32, y: f32, w: f32, h: f32) {
    let a = v.at(x, y + h);
    let b = v.at(x + w, y);
    let (center, half) = ((a + b) / 2.0, (b - a) / 2.0);
    c.fill_within(color, a - 1.0, b + 1.0, |p| rbox(p, center, half, 0.0));
}

fn dot(c: &mut Canvas, v: &View, color: Color, x: f32, y: f32, r_tiles: f32) {
    let center = v.at(x, y);
    let r = (r_tiles * v.s).max(1.5);
    c.fill_within(color, center - r - 1.0, center + r + 1.0, |p| {
        circle(p, center, r)
    });
}

/// A piece of `value` with its bottom-left at tile (x, y).
fn piece(c: &mut Canvas, v: &View, value: u32, x: f32, y: f32) {
    let s = default_shape(value);
    for i in 0..value {
        let (col, row) = ((i % s.cols) as f32, (i / s.cols) as f32);
        let at = v.at(x + col, y + row + 1.0);
        paint_block(c, at, v.s, block_style(value, i));
    }
}

/// The sky from top to bottom, and the hills, as behind the level itself.
fn backdrop(c: &mut Canvas, level: &LevelData) {
    let look = scenery(level.kind);
    const BANDS: usize = 24;
    for i in 0..BANDS {
        let t = i as f32 / (BANDS - 1) as f32;
        let h = H as f32 / BANDS as f32;
        let top = i as f32 * h;
        let color = look.sky[0].mix(&look.sky[1], t);
        c.fill_within(
            color,
            Vec2::new(0.0, top),
            Vec2::new(W as f32, H as f32),
            |_| -1.0,
        );
    }
    if level.kind == LevelKind::Rocket {
        return;
    }
    // The picture is about 14 tiles of hills high, whatever the level's size.
    let zoom = 448.0 / H as f32;
    for (row, hill) in look.hills.into_iter().enumerate() {
        let over =
            |p: Vec2| (H as f32 - p.y) * zoom - hill_height(level.kind, row, p.x * zoom + 200.0);
        c.fill(hill, |p| over(p) / zoom);
    }
    for (x, y, k) in [(0.22, 0.2, 1.0), (0.66, 0.13, 0.75), (0.88, 0.3, 0.6)] {
        let at = Vec2::new(x * W as f32, y * H as f32);
        c.fill(Color::WHITE.with_alpha(0.9), |p| {
            rbox(p, at, Vec2::new(25.0, 7.0) * k, 7.0 * k)
                .min(circle(p, at - Vec2::new(8.0, 7.0) * k, 9.0 * k))
                .min(circle(p, at - Vec2::new(-6.0, 9.0) * k, 12.0 * k))
        });
    }
}

pub fn paint(level: &LevelData) -> Image {
    let mut c = Canvas::new(W, H);
    let v = View::new(level);
    backdrop(&mut c, level);
    if level.kind == LevelKind::Rocket {
        let mut rng = XorShift::new(7);
        for _ in 0..90 {
            let p = Vec2::new(rng.unit() * W as f32, rng.unit() * H as f32);
            let a = 0.4 + rng.unit() * 0.6;
            c.fill_within(Color::WHITE.with_alpha(a), p - 2.0, p + 2.0, |q| {
                circle(q, p, 0.9)
            });
        }
    }

    // Tiles, only the ones in view.
    let look = scenery(level.kind);
    let grid = &level.grid;
    let first = v.x0.floor() as i32;
    let last = (v.x0 + W as f32 / v.s).ceil() as i32;
    let mut turf = Vec::new();
    for y in 0..grid.height {
        for x in first.max(0)..last.min(grid.width) {
            let (fx, fy) = (x as f32, y as f32);
            match grid.get(x, y) {
                Tile::Solid => {
                    // A little over its edges, so no seams show.
                    let o = 0.5 / v.s;
                    let bare = grid.get(x, y + 1) != Tile::Solid;
                    let h = if bare { 1.0 } else { 1.0 + o };
                    tile_box(&mut c, &v, look.earth, fx - o, fy - o, 1.0 + 2.0 * o, h + o);
                    if bare && grid.get(x, y + 1) != Tile::Lava {
                        turf.push((fx - o, fy + 0.7, 1.0 + 2.0 * o));
                    }
                }
                Tile::Lava => {
                    tile_box(&mut c, &v, rgb(255, 90, 31), fx, fy, 1.0, 0.8);
                    tile_box(&mut c, &v, rgb(255, 180, 60), fx, fy + 0.65, 1.0, 0.15);
                }
                Tile::Spikes => {
                    let spike = rgb(122, 131, 155);
                    let (a, b, tip) = (v.at(fx, fy), v.at(fx + 1.0, fy), v.at(fx + 0.5, fy + 0.7));
                    c.fill_within(spike, Vec2::new(a.x, tip.y) - 1.0, b + 1.0, |p| {
                        kit::paint::triangle(p, a, b, tip)
                    });
                }
                Tile::OneWay => tile_box(&mut c, &v, rgb(214, 158, 92), fx, fy + 0.75, 1.0, 0.25),
                Tile::Empty => {}
            }
        }
    }

    for (x, y, w) in turf {
        tile_box(&mut c, &v, look.top, x, y, w, 0.3);
    }

    // Big things behind, small things in front.
    let mut sorted: Vec<_> = level.entities.iter().collect();
    sorted.sort_by_key(|e| match e.kind.as_str() {
        "Ray" => 0,
        "Start" => 9,
        _ => 5,
    });
    for e in sorted {
        let (x, y) = (e.tile.x as f32, e.tile.y as f32);
        let (w, h) = (e.size.x as f32, e.size.y as f32);
        match e.kind.as_str() {
            // Staircase blocks only come out once the stairs start.
            "Block" | "Scenery" if e.round() > 0 => {}
            "Block" if e.is_doubler() => {
                dot(&mut c, &v, Color::WHITE, x + 0.5, y + 0.5, 0.45);
            }
            "Block" => piece(&mut c, &v, e.value(), x, y),
            "Start" => piece(&mut c, &v, e.value(), x, y),
            "Ray" => {
                let k = e.int("K", 2).clamp(1, 20) as u32;
                tile_box(&mut c, &v, ray_color(k).with_alpha(0.45), x, y, w, h);
            }
            "Gate" => tile_box(&mut c, &v, Gate::COLOR, x, y, w, h),
            "Plate" => tile_box(&mut c, &v, Plate::COLOR, x, y, w, 0.3),
            "CopyPad" => tile_box(&mut c, &v, rgb(255, 214, 51), x, y, w, 0.3),
            "NumberDoor" => {
                let n = e.int("Number", 2).max(1) as u32;
                tile_box(&mut c, &v, ray_color(n).with_alpha(0.85), x, y, w, h);
            }
            "LaunchPad" => {
                tile_box(&mut c, &v, rgb(140, 145, 158), x, y, w, 0.35);
                tile_box(&mut c, &v, rgb(255, 209, 31), x, y + 0.3, w, 0.1);
            }
            "Planet" => {
                let n = e.int("Number", 11).max(1) as u32;
                let color = ray_color(n).mix(&Color::WHITE, 0.15);
                dot(&mut c, &v, color, x + w / 2.0, y + h / 2.0, w.min(h) / 2.0);
            }
            "Asteroid" => dot(
                &mut c,
                &v,
                rgb(128, 118, 110),
                x + w / 2.0,
                y + h / 2.0,
                0.6,
            ),
            "FireBar" => {
                let len = e.int("Length", 4).clamp(1, 12) as f32 * 0.5;
                let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                let (a, b) = (v.at(cx, cy), v.at(cx + len, cy + len * 0.4));
                let r = (v.s * 0.3).max(1.5);
                c.fill_within(
                    rgb(255, 110, 20),
                    a.min(b) - r - 1.0,
                    a.max(b) + r + 1.0,
                    |p| segment(p, a, b, r),
                );
                dot(&mut c, &v, rgb(60, 50, 50), cx, cy, 0.25);
            }
            "Octonaughty" => piece(&mut c, &v, 8, x, y),
            "Checkpoint" => flag(&mut c, &v, rgb(184, 186, 196), x + 0.3, y),
            "Exit" | "Stairs" => flag(&mut c, &v, rgb(61, 181, 74), x + 0.3, y),
            _ => {}
        }
    }
    c.into_image()
}

/// The meadow behind the menu. Its sky and hills stretch to any screen.
pub fn paint_meadow() -> Image {
    const N: (usize, usize) = (960, 600);
    let mut c = Canvas::new(N.0, N.1);
    let look = scenery(LevelKind::Land);
    for y in 0..N.1 / 3 {
        let color = look.sky[0].mix(&look.sky[1], y as f32 * 3.0 / (N.1 as f32 * 0.8));
        let top = Vec2::new(0.0, y as f32 * 3.0);
        c.fill_within(color, top, Vec2::new(N.0 as f32, top.y + 3.0), |_| -1.0);
    }
    for (row, hill) in look.hills.into_iter().enumerate() {
        c.fill(hill, |p| {
            N.1 as f32 - p.y - hill_height(LevelKind::Land, row, p.x * 1.6 + 150.0) * 0.95
        });
    }
    c.into_image()
}

/// A pole with a flag on top, standing on tile (x, y).
fn flag(c: &mut Canvas, v: &View, color: Color, x: f32, y: f32) {
    let pole = (0.16 * v.s).max(1.5) / v.s;
    tile_box(c, v, Color::WHITE, x, y, pole, 2.6);
    tile_box(c, v, color, x + pole, y + 1.8, 1.2, 0.8);
}

/// The "done" badge: a white tick on a green disc.
pub fn paint_tick() -> Image {
    let mut c = Canvas::new(88, 88);
    let mid = Vec2::splat(44.0);
    c.fill(Color::WHITE, |p| circle(p, mid, 42.0));
    c.fill(rgb(61, 181, 74), |p| circle(p, mid, 36.0));
    let (a, b, d) = (
        Vec2::new(25.0, 46.0),
        Vec2::new(38.0, 59.0),
        Vec2::new(63.0, 30.0),
    );
    c.fill(Color::WHITE, |p| {
        segment(p, a, b, 6.5).min(segment(p, b, d, 6.5))
    });
    c.into_image()
}

/// The "found every block" badge: a gold star.
pub fn paint_star() -> Image {
    let mut c = Canvas::new(72, 72);
    let mid = Vec2::new(36.0, 38.0);
    let point = |i: usize, r: f32| {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        mid + Vec2::from_angle(a) * r
    };
    let star = |p: Vec2, outer: f32, inner: f32| {
        (0..10)
            .map(|i| {
                kit::paint::triangle(
                    p,
                    mid,
                    point(i, if i % 2 == 0 { outer } else { inner }),
                    point(i + 1, if i % 2 == 0 { inner } else { outer }),
                )
            })
            .fold(f32::MAX, f32::min)
    };
    c.fill(Color::WHITE, |p| star(p, 35.0, 16.0) - 1.5);
    c.fill(rgb(255, 196, 0), |p| star(p, 27.0, 11.5) - 1.0);
    c.into_image()
}
