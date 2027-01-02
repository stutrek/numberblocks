//! What the words bring to life. Each picture is about 100 units across,
//! around the brush's place, with y up. `t` is seconds, for moving parts.

use std::f32::consts::TAU;

use bevy::prelude::*;
use kit::paint::v;

use crate::brush::Brush;

const INK: Color = kit::theme::INK;
const ORANGE: Color = Color::srgb(0.97, 0.6, 0.22);
const BROWN: Color = Color::srgb(0.6, 0.4, 0.24);
const YELLOW: Color = Color::srgb(1.0, 0.82, 0.2);
const RED: Color = Color::srgb(0.91, 0.26, 0.26);
const GREEN: Color = Color::srgb(0.3, 0.7, 0.34);
const BLUE: Color = Color::srgb(0.25, 0.6, 0.92);

/// Two eyes, blinking now and then, and a smile.
pub fn face(b: &mut Brush, at: Vec2, size: f32, t: f32) {
    let open = if t % 3.1 < 0.13 { 0.15 } else { 1.0 };
    for side in [-1.0, 1.0] {
        let eye = at + v(side * 0.42, 0.15) * size;
        b.oval(eye, v(0.27, 0.32 * open) * size, Color::WHITE);
        b.oval(eye + v(0.05, 0.0) * size, v(0.14, 0.18 * open) * size, INK);
    }
    let smile: Vec<Vec2> = (0..=8)
        .map(|i| at + Vec2::from_angle(-0.5 - 2.14 * i as f32 / 8.0) * 0.42 * size)
        .collect();
    b.line(&smile, size * 0.11, INK);
}

fn star(r: f32, inner: f32, points: usize, turn: f32) -> Vec<Vec2> {
    (0..points * 2)
        .map(|i| {
            let r = if i % 2 == 0 { r } else { r * inner };
            Vec2::from_angle(turn + TAU * i as f32 / (points * 2) as f32) * r
        })
        .collect()
}

/// A star isn't dented if it's made of triangles.
fn spiky(b: &mut Brush, r: f32, inner: f32, points: usize, turn: f32, color: Color) {
    let edge = star(r, inner, points, turn);
    for i in 0..edge.len() {
        b.poly(&[Vec2::ZERO, edge[i], edge[(i + 1) % edge.len()]], color);
    }
}

pub fn picture(b: &mut Brush, name: &str, t: f32) {
    let wag = (t * 5.0).sin();
    match name {
        "cat" => {
            b.line(
                &[v(24.0, -30.0), v(46.0, -20.0), v(44.0 + wag * 6.0, 14.0)],
                10.0,
                ORANGE,
            );
            b.oval(v(4.0, -24.0), v(28.0, 24.0), ORANGE);
            for s in [-1.0, 1.0] {
                b.poly(
                    &[v(s * 30.0, 50.0), v(s * 30.0, 14.0), v(s * 4.0, 34.0)],
                    ORANGE,
                );
                b.poly(
                    &[v(s * 25.0, 42.0), v(s * 26.0, 22.0), v(s * 11.0, 33.0)],
                    Color::srgb(1.0, 0.75, 0.7),
                );
            }
            b.oval(v(0.0, 14.0), v(33.0, 27.0), ORANGE);
            for s in [-1.0, 1.0] {
                for y in [6.0, 0.0] {
                    b.line(&[v(s * 20.0, y), v(s * 44.0, y * 1.8 - 3.0)], 2.0, INK);
                }
            }
            face(b, v(0.0, 14.0), 30.0, t);
        }
        "dog" => {
            b.line(&[v(24.0, -28.0), v(42.0, -12.0 + wag * 8.0)], 10.0, BROWN);
            b.oval(v(4.0, -26.0), v(27.0, 23.0), BROWN);
            b.oval(v(0.0, 14.0), v(31.0, 29.0), Color::srgb(0.75, 0.53, 0.34));
            for s in [-1.0, 1.0] {
                b.oval(v(s * 31.0, 12.0), v(10.0, 24.0), BROWN);
            }
            b.oval(v(0.0, 4.0), v(17.0, 14.0), Color::srgb(0.95, 0.85, 0.72));
            face(b, v(0.0, 16.0), 30.0, t);
            b.oval(v(0.0, 11.0), v(7.0, 5.0), INK);
        }
        "sun" => {
            spiky(b, 50.0, 0.72, 12, t * 0.4, ORANGE);
            b.disc(Vec2::ZERO, 34.0, YELLOW);
            face(b, Vec2::ZERO, 30.0, t);
        }
        "star" => {
            spiky(b, 52.0, 0.52, 5, TAU / 4.0 + wag * 0.1, YELLOW);
            face(b, v(0.0, 0.0), 24.0, t);
        }
        "moon" => {
            b.disc(Vec2::ZERO, 44.0, Color::srgb(0.98, 0.93, 0.7));
            for (x, y, r) in [(-26.0, 22.0, 7.0), (24.0, -26.0, 8.0), (28.0, 20.0, 5.0)] {
                b.disc(v(x, y), r, Color::srgb(0.9, 0.82, 0.56));
            }
            face(b, Vec2::ZERO, 30.0, t);
        }
        "bee" => {
            let flap = 1.0 + 0.3 * (t * 40.0).sin();
            for x in [-8.0, 14.0] {
                b.oval(
                    v(x, 34.0),
                    v(13.0, 20.0 * flap),
                    Color::srgb(0.85, 0.95, 1.0),
                );
            }
            b.poly(&[v(-34.0, 6.0), v(-34.0, -8.0), v(-52.0, -1.0)], INK);
            b.oval(Vec2::ZERO, v(40.0, 27.0), YELLOW);
            for (x, h) in [(-22.0, 21.0), (-6.0, 26.0)] {
                b.rect(v(x, 0.0), v(8.0, h * 2.0), INK);
            }
            face(b, v(20.0, 2.0), 20.0, t);
        }
        "bug" => {
            for s in [-1.0, 1.0] {
                for x in [-22.0, 0.0, 22.0] {
                    b.line(&[v(x, -10.0), v(x + s * 5.0 * wag, -38.0)], 5.0, INK);
                }
            }
            b.disc(v(32.0, -4.0), 18.0, INK);
            b.oval(v(-4.0, 0.0), v(36.0, 30.0), RED);
            for (x, y) in [(-22.0, 6.0), (-4.0, 16.0), (-8.0, -10.0), (12.0, 2.0)] {
                b.disc(v(x, y), 6.0, INK);
            }
            for x in [27.0, 39.0] {
                b.disc(v(x, 0.0), 5.5, Color::WHITE);
                b.disc(v(x + 1.0, 0.0), 2.8, INK);
            }
        }
        "egg" => {
            b.oval(v(0.0, -4.0), v(35.0, 44.0), Color::srgb(1.0, 0.95, 0.86));
            for (x, y, c) in [
                (-18.0, 24.0, BLUE),
                (16.0, 26.0, RED),
                (-20.0, -28.0, GREEN),
                (18.0, -28.0, ORANGE),
            ] {
                b.disc(v(x, y), 6.0, c);
            }
            face(b, v(0.0, -4.0), 28.0, t);
        }
        "fish" => {
            b.poly(
                &[
                    v(-24.0, 0.0),
                    v(-52.0, 24.0 + wag * 5.0),
                    v(-52.0, -24.0 + wag * 5.0),
                ],
                ORANGE,
            );
            b.poly(&[v(-10.0, 18.0), v(4.0, 40.0), v(20.0, 18.0)], ORANGE);
            b.oval(v(4.0, 0.0), v(38.0, 27.0), BLUE);
            b.line(
                &[v(-10.0, 12.0), v(-5.0, 0.0), v(-10.0, -12.0)],
                4.0,
                Color::srgb(0.16, 0.45, 0.78),
            );
            face(b, v(20.0, 2.0), 19.0, t);
        }
        "bus" => {
            b.card(v(0.0, 4.0), v(100.0, 56.0), 12.0, RED);
            for x in [-32.0, -6.0] {
                b.card(v(x, 14.0), v(21.0, 20.0), 4.0, Color::srgb(0.8, 0.94, 1.0));
            }
            face(b, v(30.0, 8.0), 24.0, t);
            for x in [-28.0, 28.0] {
                b.disc(v(x, -25.0), 13.0, INK);
                b.disc(v(x, -25.0), 5.0, Color::WHITE);
            }
        }
        "hat" => {
            b.oval(v(0.0, -28.0), v(50.0, 11.0), BLUE);
            b.card(v(0.0, 4.0), v(56.0, 62.0), 9.0, BLUE);
            b.rect(v(0.0, -17.0), v(56.0, 11.0), YELLOW);
            face(b, v(0.0, 10.0), 24.0, t);
        }
        "tree" => {
            b.rect(v(0.0, -34.0), v(15.0, 34.0), BROWN);
            for (x, y, r) in [(-20.0, 2.0, 24.0), (20.0, 2.0, 24.0), (0.0, 22.0, 28.0)] {
                b.disc(v(x + wag, y), r, GREEN);
            }
            face(b, v(wag, 10.0), 26.0, t);
        }
        _ => {}
    }
}
