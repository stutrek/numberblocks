//! The pictures in picture sentences (see `say`), painted at startup, and
//! laying a sentence out as a row of UI nodes.

use bevy::prelude::*;

use crate::render::{block_style, ray_color};
use crate::say::{Glyph, Pic, Say};
use crate::ui::chooser::mini_piece;
use crate::ui::controls::{Do, PaintPiece, paint_action};
use kit::paint::{Canvas, circle, rbox, segment, triangle, v};
use kit::theme::{FAINT, INK};

/// Every picture a sentence can use.
pub const ALL: [Pic; 18] = [
    Pic::Door,
    Pic::Club,
    Pic::Flag,
    Pic::Step,
    Pic::RayUp,
    Pic::RayAcross,
    Pic::Planet,
    Pic::LaunchPad,
    Pic::Rocket,
    Pic::Split,
    Pic::Collect,
    Pic::Shape,
    Pic::Join,
    Pic::Wall,
    Pic::Two,
    Pic::Zzz,
    Pic::Star,
    Pic::Think,
];

#[derive(Resource)]
pub struct Pics {
    /// Each picture, and its width over its height.
    pics: Vec<(Pic, Handle<Image>, f32)>,
    /// The red cross for "not this".
    pub not: Handle<Image>,
    /// The fat arrow for "so do this".
    pub then: Handle<Image>,
}

impl Pics {
    pub fn get(&self, pic: Pic) -> (Handle<Image>, f32) {
        self.pics
            .iter()
            .find(|(p, ..)| *p == pic)
            .map(|(_, h, a)| (h.clone(), *a))
            .unwrap_or_default()
    }
}

pub fn paint_pics(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let pics = ALL
        .iter()
        .map(|&p| {
            let (img, aspect) = match p {
                Pic::Star => (crate::ui::preview::paint_star(), 1.0),
                Pic::Two => (crate::ui::tip::paint_two().into_image(), 40.0 / 76.0),
                _ => {
                    let cv = paint(p);
                    let aspect = cv.aspect();
                    (cv.into_image(), aspect)
                }
            };
            (p, images.add(img), aspect)
        })
        .collect();
    let not = images.add(paint_action(Do::Cancel).into_image());
    let then = images.add(paint_then().into_image());
    commands.insert_resource(Pics { pics, not, then });
}

const WOOD: Color = Color::srgb(0.62, 0.38, 0.2);
const WOOD_DARK: Color = Color::srgb(0.42, 0.24, 0.12);
const CLUB: Color = Color::srgb(0.45, 0.32, 0.72);
const CLUB_DARK: Color = Color::srgb(0.28, 0.18, 0.5);
const GRASS: Color = Color::srgb(0.24, 0.71, 0.29);
const BRICK: Color = Color::srgb(0.78, 0.33, 0.24);
const MORTAR: Color = Color::srgb(0.9, 0.86, 0.8);
const STONE: Color = Color::srgb(0.62, 0.64, 0.7);
const STONE_DARK: Color = Color::srgb(0.42, 0.44, 0.5);
const GOLD: Color = Color::srgb(1.0, 0.8, 0.1);
const PLATE: Color = Color::srgb(0.98, 0.97, 0.92);
const FIN: Color = Color::srgb(0.91, 0.15, 0.17);
const FLAME: Color = Color::srgb(1.0, 0.55, 0.1);

/// A 64 px picture of `p` (pictures that wear a number leave room for it:
/// see `tag_spot`).
fn paint(p: Pic) -> Canvas {
    let mut cv = Canvas::new(64, 64);
    match p {
        Pic::Door | Pic::Club => {
            let (wood, dark) = if p == Pic::Door {
                (WOOD, WOOD_DARK)
            } else {
                (CLUB, CLUB_DARK)
            };
            cv.fill(dark, |q| rbox(q, v(32.0, 34.0), v(22.0, 29.0), 10.0));
            cv.fill(wood, |q| rbox(q, v(32.0, 36.0), v(17.0, 25.0), 7.0));
            // A plate for the number, and the handle.
            cv.fill(PLATE, |q| rbox(q, v(32.0, 22.0), v(13.0, 10.0), 3.0));
            cv.fill(GOLD, |q| circle(q, v(42.0, 44.0), 3.0));
            if p == Pic::Club {
                // Little friends lined up at the bottom: a club.
                for (i, x) in [20.0, 32.0, 44.0].iter().enumerate() {
                    let (fill, _) = block_style(2, i as u32);
                    cv.fill(fill, |q| rbox(q, v(*x, 55.0), v(4.0, 4.0), 1.0));
                }
            }
        }
        Pic::Flag => {
            cv.fill(INK, |q| rbox(q, v(14.0, 34.0), v(2.5, 27.0), 1.5));
            cv.fill(GRASS, |q| rbox(q, v(36.0, 20.0), v(21.0, 13.0), 3.0));
            cv.fill(INK, |q| rbox(q, v(14.0, 61.0), v(9.0, 2.5), 1.5));
        }
        Pic::Step => {
            for (i, h) in [1.0, 2.0].iter().enumerate() {
                let x = 6.0 + i as f32 * 18.0;
                for r in 0..*h as u32 {
                    let (fill, edge) = block_style(*h as u32, r);
                    let c = v(x + 9.0, 54.0 - r as f32 * 18.0);
                    cv.fill(edge, |q| rbox(q, c, v(9.0, 9.0), 2.0));
                    cv.fill(fill, |q| rbox(q, c, v(6.5, 6.5), 1.0));
                }
            }
            // The next step: an outline waiting for its number.
            cv.fill(INK, |q| {
                rbox(q, v(51.0, 36.0), v(11.0, 27.0), 2.0).abs() - 1.5
            });
        }
        Pic::RayUp | Pic::RayAcross => {
            // White strands, tinted to the ray's colour when shown.
            for i in 0..3 {
                let o = 14.0 + i as f32 * 14.0;
                let (a, b) = if p == Pic::RayUp {
                    (v(o, 60.0), v(o, 4.0))
                } else {
                    (v(4.0, o + 4.0), v(60.0, o + 4.0))
                };
                cv.arrow(Color::WHITE, a, b, 5.0, 11.0);
            }
        }
        Pic::Planet => {
            cv.fill(Color::srgb(0.85, 0.85, 0.85), |q| {
                circle(q, v(32.0, 32.0), 26.0)
            });
            cv.fill(Color::WHITE, |q| circle(q, v(32.0, 32.0), 22.0));
            cv.fill(Color::srgba(0.0, 0.0, 0.0, 0.08), |q| {
                circle(q, v(24.0, 22.0), 5.0).min(circle(q, v(44.0, 42.0), 4.0))
            });
        }
        Pic::LaunchPad => {
            cv.fill(STONE_DARK, |q| rbox(q, v(32.0, 54.0), v(29.0, 8.0), 3.0));
            cv.fill(STONE, |q| rbox(q, v(32.0, 51.0), v(27.0, 5.0), 2.0));
            for y in [12.0, 26.0] {
                cv.fill(GOLD, |q| {
                    segment(q, v(18.0, y + 10.0), v(32.0, y), 3.5).min(segment(
                        q,
                        v(32.0, y),
                        v(46.0, y + 10.0),
                        3.5,
                    ))
                });
            }
        }
        Pic::Rocket => {
            cv.fill(FLAME, |q| {
                triangle(q, v(25.0, 52.0), v(39.0, 52.0), v(32.0, 64.0))
            });
            cv.fill(FIN, |q| {
                triangle(q, v(18.0, 54.0), v(24.0, 34.0), v(24.0, 54.0)).min(triangle(
                    q,
                    v(46.0, 54.0),
                    v(40.0, 34.0),
                    v(40.0, 54.0),
                ))
            });
            cv.fill(STONE_DARK, |q| rbox(q, v(32.0, 32.0), v(10.0, 22.0), 9.0));
            cv.fill(Color::WHITE, |q| rbox(q, v(32.0, 32.0), v(8.0, 20.0), 7.5));
            cv.fill(FIN, |q| {
                triangle(q, v(24.0, 16.0), v(40.0, 16.0), v(32.0, 2.0))
            });
        }
        Pic::Split => return paint_action(Do::Split),
        Pic::Shape => return paint_action(Do::Reshape),
        Pic::Join => return paint_action(Do::Merge),
        Pic::Zzz => return paint_action(Do::Sleep),
        Pic::Think => return paint_action(Do::Menu),
        Pic::Collect => {
            cv.piece(v(20.0, 22.0), 1, 1, 24.0, 1);
            for (c, r) in [
                (v(10.0, 14.0), 7.0),
                (v(54.0, 12.0), 6.0),
                (v(52.0, 52.0), 7.0),
                (v(11.0, 54.0), 5.0),
            ] {
                cv.fill(GOLD, |q| sparkle(q, c, r));
            }
        }
        Pic::Wall => {
            cv.fill(MORTAR, |q| rbox(q, v(32.0, 32.0), v(28.0, 28.0), 3.0));
            for row in 0..5 {
                let y = 9.0 + row as f32 * 11.5;
                let shift = if row % 2 == 0 { 0.0 } else { 9.0 };
                for i in -1..4 {
                    let x = 13.0 + shift + i as f32 * 18.0;
                    cv.fill(BRICK, |q| {
                        rbox(q, v(x, y), v(7.5, 4.0), 1.0).max(rbox(
                            q,
                            v(32.0, 32.0),
                            v(26.0, 26.0),
                            2.0,
                        ))
                    });
                }
            }
        }
        Pic::Two | Pic::Star => {}
    }
    cv
}

/// A four-pointed twinkle.
fn sparkle(q: Vec2, c: Vec2, r: f32) -> f32 {
    let w = r * 0.32;
    triangle(q, c + v(0.0, -r), c + v(w, 0.0), c + v(-w, 0.0))
        .min(triangle(q, c + v(0.0, r), c + v(w, 0.0), c + v(-w, 0.0)))
        .min(triangle(q, c + v(-r, 0.0), c + v(0.0, w), c + v(0.0, -w)))
        .min(triangle(q, c + v(r, 0.0), c + v(0.0, w), c + v(0.0, -w)))
}

/// The fat arrow between "what's wrong" and "what to do".
fn paint_then() -> Canvas {
    let mut cv = Canvas::new(48, 40);
    cv.fill(INK, |q| {
        rbox(q, v(17.0, 20.0), v(13.0, 6.0), 2.0).min(triangle(
            q,
            v(46.0, 20.0),
            v(26.0, 4.0),
            v(26.0, 36.0),
        ))
    });
    cv
}

/// Where a picture wears its number: the centre as a fraction of its size,
/// the numeral's height as a fraction of the picture's, and its colour.
fn tag_spot(p: Pic) -> (Vec2, f32, Color) {
    match p {
        Pic::Door | Pic::Club => (v(0.5, 0.34), 0.3, INK),
        Pic::Flag => (v(0.56, 0.31), 0.32, Color::WHITE),
        Pic::Step => (v(0.8, 0.58), 0.34, INK),
        Pic::RayUp => (v(0.5, 0.5), 0.36, INK),
        Pic::RayAcross => (v(0.5, 0.5), 0.36, INK),
        Pic::Planet => (v(0.5, 0.5), 0.4, INK),
        Pic::LaunchPad => (v(0.5, 0.83), 0.2, INK),
        Pic::Rocket => (v(0.5, 0.52), 0.2, INK),
        _ => (v(0.5, 0.5), 0.36, INK),
    }
}

/// Lay a picture sentence out as a row, `size` px tall.
pub fn spawn_say(c: &mut ChildSpawnerCommands, say: &Say, pics: &Pics, size: f32) {
    c.spawn(Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(size * 0.18),
        flex_wrap: FlexWrap::Wrap,
        ..default()
    })
    .with_children(|row| {
        let g = &say.glyphs;
        let mut i = 0;
        while i < g.len() {
            if g[i] == Glyph::Not {
                // A cross with nothing before it stands on its own.
                spawn_glyph(row, &g[i], pics, size);
            } else if g.get(i + 1) == Some(&Glyph::Not) {
                row.spawn(Node::default()).with_children(|w| {
                    spawn_glyph(w, &g[i], pics, size);
                    w.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(-4),
                            right: px(-4),
                            top: px(-4),
                            bottom: px(-4),
                            ..default()
                        },
                        ImageNode::new(pics.not.clone()),
                    ));
                });
                i += 1;
            } else {
                spawn_glyph(row, &g[i], pics, size);
            }
            i += 1;
        }
    });
}

fn spawn_glyph(c: &mut ChildSpawnerCommands, g: &Glyph, pics: &Pics, size: f32) {
    let text = |c: &mut ChildSpawnerCommands, s: String, h: f32| {
        c.spawn((Text::new(s), TextFont::from_font_size(h), TextColor(INK)));
    };
    match *g {
        Glyph::Piece { value, cols, rows } => {
            let block = (size * 0.85 / rows as f32)
                .min(size * 1.6 / cols as f32)
                .clamp(5.0, 22.0);
            let shape = crate::piece::shape::Shape::new(cols, rows);
            mini_piece(c, value, shape, block, false);
        }
        Glyph::Num(n) => text(c, n.to_string(), size * 0.7),
        Glyph::Op(o) => text(c, o.to_string(), size * 0.6),
        Glyph::Not => {
            c.spawn((
                Node {
                    width: px(size * 0.7),
                    height: px(size * 0.7),
                    ..default()
                },
                ImageNode::new(pics.not.clone()),
            ));
        }
        Glyph::Then => {
            c.spawn((
                Node {
                    width: px(size * 0.6),
                    height: px(size * 0.5),
                    ..default()
                },
                ImageNode::new(pics.then.clone()),
            ));
        }
        Glyph::Icon { pic, n } => {
            let (img, aspect) = pics.get(pic);
            let (w, h) = (size * aspect, size);
            let mut image = ImageNode::new(img);
            if let (Pic::RayUp | Pic::RayAcross, Some(k)) = (pic, n) {
                image.color = ray_color(k);
            }
            if let (Pic::Planet, Some(k)) = (pic, n) {
                image.color = ray_color(k).mix(&Color::WHITE, 0.15);
            }
            c.spawn((
                Node {
                    width: px(w),
                    height: px(h),
                    ..default()
                },
                image,
            ))
            .with_children(|icon| {
                let Some(n) = n else { return };
                let (at, font, color) = tag_spot(pic);
                let room = w.max(h);
                icon.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x * w - room / 2.0),
                    top: px(at.y * h - room / 2.0),
                    width: px(room),
                    height: px(room),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|spot| {
                    spot.spawn((
                        Text::new(n.to_string()),
                        TextFont::from_font_size(h * font),
                        TextColor(color),
                    ));
                });
            });
        }
    }
}

/// A sentence's caption: small and faint, for grown-ups.
pub fn caption(text: impl Into<String>) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(15.0),
        TextColor(FAINT.with_alpha(0.75)),
        TextLayout::default().with_justify(Justify::Center),
        Node {
            max_width: px(520),
            ..default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_painted() {
        for p in ALL {
            if matches!(p, Pic::Two | Pic::Star) {
                continue;
            }
            let cv = paint(p);
            assert!(cv.coverage() > 0.02, "{p:?} is blank");
        }
    }
}
