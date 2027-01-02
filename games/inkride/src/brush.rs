//! Draws shapes into one mesh: later ones go on top. The whole game is drawn
//! with it, so there are no pictures to load.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::letters::{Shape, Style};

/// The angle a broad nib is held at.
const NIB: f32 = 0.7;

#[derive(Default)]
pub struct Brush {
    at: Vec<[f32; 3]>,
    color: Vec<[f32; 4]>,
    index: Vec<u32>,
    /// Shapes are turned, scaled and moved by this.
    pub place: Place,
}

#[derive(Clone, Copy)]
pub struct Place {
    pub at: Vec2,
    pub scale: Vec2,
    pub turn: f32,
}

impl Default for Place {
    fn default() -> Self {
        Self {
            at: Vec2::ZERO,
            scale: Vec2::ONE,
            turn: 0.0,
        }
    }
}

/// Points round a box with round corners.
fn card_edge(at: Vec2, size: Vec2, r: f32) -> Vec<Vec2> {
    let inner = size / 2.0 - r;
    let mut points = Vec::new();
    for (q, corner) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .enumerate()
    {
        for k in 0..=6 {
            let angle = (q as f32 + k as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
            let middle = at + inner * Vec2::from(corner);
            points.push(middle + Vec2::from_angle(angle) * r);
        }
    }
    points
}

impl Brush {
    fn point(&mut self, p: Vec2, c: [f32; 4]) -> u32 {
        let Place { at, scale, turn } = self.place;
        let p = at + Vec2::from_angle(turn).rotate(p * scale);
        self.at.push([p.x, p.y, 0.0]);
        self.color.push(c);
        self.at.len() as u32 - 1
    }

    /// A shape with no dents, from points around its edge.
    pub fn poly(&mut self, points: &[Vec2], color: Color) {
        let c = color.to_linear().to_f32_array();
        let first = self.at.len() as u32;
        for &p in points {
            self.point(p, c);
        }
        for i in 2..points.len() as u32 {
            self.index.extend([first, first + i - 1, first + i]);
        }
    }

    pub fn oval(&mut self, at: Vec2, radii: Vec2, color: Color) {
        let size = (radii * self.place.scale).abs().max_element();
        let n = ((size * 1.2) as usize).clamp(10, 48);
        let points: Vec<Vec2> = (0..n)
            .map(|i| at + Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU) * radii)
            .collect();
        self.poly(&points, color);
    }

    pub fn disc(&mut self, at: Vec2, r: f32, color: Color) {
        self.oval(at, Vec2::splat(r), color);
    }

    pub fn rect(&mut self, at: Vec2, size: Vec2, color: Color) {
        let h = size / 2.0;
        let corners = [-h, Vec2::new(h.x, -h.y), h, Vec2::new(-h.x, h.y)];
        self.poly(&corners.map(|c| at + c), color);
    }

    pub fn card(&mut self, at: Vec2, size: Vec2, r: f32, color: Color) {
        self.poly(&card_edge(at, size, r), color);
    }

    pub fn card_outline(&mut self, at: Vec2, size: Vec2, r: f32, width: f32, color: Color) {
        let mut edge = card_edge(at, size, r);
        edge.push(edge[0]);
        self.line(&edge, width, color);
    }

    pub fn line(&mut self, points: &[Vec2], width: f32, color: Color) {
        self.ribbon(points, color, |_| width);
    }

    /// A line whose width depends on which way it's heading, with round ends
    /// and corners.
    pub fn ribbon(&mut self, points: &[Vec2], color: Color, width: impl Fn(Vec2) -> f32) {
        let mut line: Vec<Vec2> = Vec::with_capacity(points.len());
        for &p in points {
            if line.last().is_none_or(|q| q.distance(p) > 0.01) {
                line.push(p);
            }
        }
        let Some(&first) = line.first() else {
            return;
        };
        if line.len() == 1 {
            self.disc(first, width(Vec2::Y) / 2.0, color);
            return;
        }
        let c = color.to_linear().to_f32_array();
        let ways: Vec<Vec2> = line.windows(2).map(|p| (p[1] - p[0]).normalize()).collect();
        let round = |brush: &mut Self, p: Vec2, way: Vec2| brush.disc(p, width(way) / 2.0, color);
        round(self, first, ways[0]);
        let mut last: Option<[u32; 2]> = None;
        for i in 0..line.len() {
            let before = ways[i.saturating_sub(1)];
            let after = ways[i.min(ways.len() - 1)];
            let mut edge = |way: Vec2| {
                let side = way.perp() * width(way) / 2.0;
                [self.point(line[i] + side, c), self.point(line[i] - side, c)]
            };
            let smooth = before.dot(after) > 0.6;
            let arrive = edge(if smooth {
                (before + after).normalize()
            } else {
                before
            });
            let leave = if smooth { arrive } else { edge(after) };
            if let Some([a, b]) = last {
                self.index
                    .extend([a, b, arrive[0], arrive[0], b, arrive[1]]);
            }
            if !smooth {
                round(self, line[i], before);
            }
            last = Some(leave);
        }
        round(self, line[line.len() - 1], ways[ways.len() - 1]);
    }

    /// Ink, as thick as the style's pen makes it.
    pub fn ink(&mut self, points: &[Vec2], width: f32, style: Style, color: Color) {
        if style == Style::Nib {
            self.ribbon(points, color, |way| {
                width * (0.35 + 1.15 * way.perp_dot(Vec2::from_angle(NIB)).abs())
            });
        } else {
            self.line(points, width, color);
        }
    }

    /// A whole word.
    pub fn word(&mut self, shape: &Shape, width: f32, style: Style, color: Color) {
        for s in &shape.strokes {
            self.ink(s, width, style, color);
        }
        for &(a, b) in &shape.bars {
            self.ink(&[a, b], width, style, color);
        }
        for &d in &shape.dots {
            self.disc(d, width * 0.75, color);
        }
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.color)
        .with_inserted_indices(Indices::U32(self.index))
    }
}
