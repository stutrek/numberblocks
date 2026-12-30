//! A tiny painter, for pictures made at startup (the games ship no image
//! files): shapes are signed distance functions (negative inside), in pixels
//! with y pointing down, filled with a one-pixel soft edge.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// A picture being painted, clear to start with.
pub struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: vec![[0.0; 4]; w * h],
        }
    }

    pub fn fill(&mut self, color: Color, sdf: impl Fn(Vec2) -> f32) {
        self.fill_within(
            color,
            Vec2::ZERO,
            Vec2::new(self.w as f32, self.h as f32),
            sdf,
        );
    }

    /// `fill`, only looking at pixels between `min` and `max` (for small
    /// shapes on a big canvas).
    pub fn fill_within(&mut self, color: Color, min: Vec2, max: Vec2, sdf: impl Fn(Vec2) -> f32) {
        let c = color.to_srgba();
        let x0 = (min.x.floor().max(0.0) as usize).min(self.w);
        let y0 = (min.y.floor().max(0.0) as usize).min(self.h);
        let x1 = (max.x.ceil().max(0.0) as usize).min(self.w);
        let y1 = (max.y.ceil().max(0.0) as usize).min(self.h);
        for y in y0..y1 {
            for x in x0..x1 {
                let d = sdf(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                let a = (0.5 - d).clamp(0.0, 1.0) * c.alpha;
                if a <= 0.0 {
                    continue;
                }
                let dst = &mut self.px[y * self.w + x];
                let out_a = a + dst[3] * (1.0 - a);
                for (i, s) in [c.red, c.green, c.blue].into_iter().enumerate() {
                    dst[i] = (s * a + dst[i] * dst[3] * (1.0 - a)) / out_a;
                }
                dst[3] = out_a;
            }
        }
    }

    pub fn arrow(&mut self, color: Color, from: Vec2, to: Vec2, width: f32, head: f32) {
        let dir = (to - from).normalize();
        let side = Vec2::new(-dir.y, dir.x) * head * 0.6;
        let base = to - dir * head;
        self.fill(color, |p| segment(p, from, base + dir, width / 2.0));
        self.fill(color, |p| triangle(p, to, base + side, base - side));
    }

    /// An arc from angle `a0` to `a1` (clockwise on screen) with a head at `a1`.
    pub fn arc_arrow(
        &mut self,
        color: Color,
        c: Vec2,
        r: f32,
        a0: f32,
        a1: f32,
        w: f32,
        head: f32,
    ) {
        let end = c + Vec2::from_angle(a1) * r;
        let tangent = Vec2::from_angle(a1).perp();
        let side = Vec2::from_angle(a1) * head * 0.6;
        self.fill(color, |p| arc(p, c, r, a0, a1, w));
        let tip = end + tangent * head * 0.8;
        let base = end - tangent * head * 0.2;
        self.fill(color, |p| triangle(p, tip, base + side, base - side));
    }

    /// Width over height.
    pub fn aspect(&self) -> f32 {
        self.w as f32 / self.h as f32
    }

    /// How much of the canvas is painted, 0 to 1.
    pub fn coverage(&self) -> f32 {
        self.px.iter().filter(|p| p[3] > 0.5).count() as f32 / self.px.len() as f32
    }

    pub fn into_image(self) -> Image {
        let to8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let data = self
            .px
            .iter()
            .flat_map(|p| [to8(p[0]), to8(p[1]), to8(p[2]), to8(p[3])])
            .collect();
        Image::new(
            Extent3d {
                width: self.w as u32,
                height: self.h as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
}

pub fn rbox(p: Vec2, c: Vec2, half: Vec2, r: f32) -> f32 {
    let q = (p - c).abs() - half + r;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
}

pub fn circle(p: Vec2, c: Vec2, r: f32) -> f32 {
    p.distance(c) - r
}

pub fn segment(p: Vec2, a: Vec2, b: Vec2, r: f32) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t) - r
}

pub fn triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> f32 {
    // Distance to the nearest edge, negative inside (either winding).
    let edges = [(a, b), (b, c), (c, a)];
    let dist = edges
        .iter()
        .map(|&(u, v)| segment(p, u, v, 0.0))
        .fold(f32::MAX, f32::min);
    let cross = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u);
    let s = [cross(a, b), cross(b, c), cross(c, a)];
    let inside = s.iter().all(|&v| v >= 0.0) || s.iter().all(|&v| v <= 0.0);
    if inside { -dist } else { dist }
}

/// An arc of a circle, from angle `a0` to `a1` (radians, y down).
pub fn arc(p: Vec2, c: Vec2, r: f32, a0: f32, a1: f32, w: f32) -> f32 {
    let d = p - c;
    let ang = d.y.atan2(d.x);
    if ang >= a0 && ang <= a1 {
        (d.length() - r).abs() - w
    } else {
        let end = |a: f32| c + Vec2::from_angle(a) * r;
        p.distance(end(a0)).min(p.distance(end(a1))) - w
    }
}

pub fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_are_negative_inside() {
        let c = v(10.0, 10.0);
        assert!(rbox(c, c, v(4.0, 4.0), 1.0) < 0.0);
        assert!(rbox(v(20.0, 10.0), c, v(4.0, 4.0), 1.0) > 0.0);
        assert!(triangle(v(5.0, 4.0), v(0.0, 0.0), v(10.0, 0.0), v(5.0, 10.0)) < 0.0);
        assert!(triangle(v(5.0, 4.0), v(0.0, 0.0), v(5.0, 10.0), v(10.0, 0.0)) < 0.0);
        assert!(triangle(v(5.0, 20.0), v(0.0, 0.0), v(10.0, 0.0), v(5.0, 10.0)) > 0.0);
    }
}
