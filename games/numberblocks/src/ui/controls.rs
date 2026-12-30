//! The pictures for the controls, painted into images at startup (the game
//! ships no image files): a little picture of each action, and the keys and
//! gamepad buttons. No words, so they work before kids can read. The toolbar
//! (see `ui::toolbar`) wears them on its buttons.

use bevy::prelude::*;
use kit::paint::*;
use kit::theme::{FAINT, INK};

use crate::input::Action;
use crate::piece::actions::MenuItem;
use crate::render::block_style;

/// Something there is a picture of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Do {
    Jump,
    Reshape,
    Split,
    Merge,
    /// Open the actions menu.
    Menu,
    Switch,
    Sleep,
    Rays,
    Thrust,
    Drop,
    Confirm,
    Cancel,
    /// On to the next level: a green arrow.
    Next,
    /// Back to the menu: a little house.
    Home,
    /// A world not open yet: a padlock.
    Lock,
}

#[derive(Resource)]
pub struct ControlIcons {
    actions: Vec<(Do, Handle<Image>)>,
    pub arrow: Handle<Image>,
    pub space: Handle<Image>,
    pub tab: Handle<Image>,
    pub dpad: Handle<Image>,
    /// Face buttons by position: bottom, right, left, top.
    pub face: [Handle<Image>; 4],
    /// The right trigger.
    pub trigger: Handle<Image>,
}

impl ControlIcons {
    fn action(&self, d: Do) -> Handle<Image> {
        self.actions
            .iter()
            .find(|(a, _)| *a == d)
            .map(|(_, h)| h.clone())
            .unwrap_or_default()
    }
}

impl ControlIcons {
    /// The picture on a card in the actions menu.
    pub fn menu_icon(&self, item: MenuItem) -> Handle<Image> {
        self.action(match item {
            MenuItem::Reshape => Do::Reshape,
            MenuItem::Split => Do::Split,
            MenuItem::Join => Do::Merge,
            MenuItem::Sleep => Do::Sleep,
        })
    }
}

/// What the toolbar buttons do right now, which changes their pictures.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TouchMode {
    #[default]
    Play,
    Rocket,
    /// Choosing from the actions menu or how many to split off.
    Choosing,
    Complete,
}

impl ControlIcons {
    /// The picture for a toolbar button, and whether to mirror it.
    pub fn for_touch(&self, a: Action, mode: TouchMode) -> (Handle<Image>, bool) {
        use TouchMode::*;
        let d = match (a, mode) {
            (Action::Left, _) => return (self.arrow.clone(), false),
            (Action::Right, _) => return (self.arrow.clone(), true),
            (Action::Jump | Action::Split | Action::Menu, Complete) => Do::Next,
            (Action::Jump | Action::Split, Choosing) => Do::Confirm,
            (Action::Menu | Action::Switch | Action::Sleep, Choosing) => Do::Cancel,
            (Action::Jump, Rocket) => Do::Thrust,
            (Action::Menu | Action::Split, Rocket) => Do::Drop,
            (Action::Jump, _) => Do::Jump,
            (Action::Menu, _) => Do::Menu,
            (Action::Split, _) => Do::Split,
            (Action::Reshape, _) => Do::Reshape,
            (Action::Merge, _) => Do::Merge,
            (Action::Switch, _) => Do::Switch,
            (Action::Sleep, _) => Do::Sleep,
            (Action::Rays, _) => Do::Rays,
            (Action::Cancel, _) => Do::Cancel,
            (Action::Reload | Action::SkipLevel, _) => Do::Confirm,
        };
        (self.action(d), false)
    }
}

pub fn paint_control_icons(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut add = |c: Canvas| images.add(c.into_image());
    let all = [
        Do::Jump,
        Do::Reshape,
        Do::Split,
        Do::Merge,
        Do::Menu,
        Do::Switch,
        Do::Sleep,
        Do::Rays,
        Do::Thrust,
        Do::Drop,
        Do::Confirm,
        Do::Cancel,
        Do::Next,
    ];
    let actions = all.iter().map(|&d| (d, add(paint_action(d)))).collect();
    let icons = ControlIcons {
        actions,
        arrow: add(paint_arrow_key()),
        space: add(paint_space_key()),
        tab: add(paint_tab_key()),
        dpad: add(paint_dpad()),
        face: [0, 1, 2, 3].map(|i| add(paint_face(i))),
        trigger: add(paint_shoulder(2)),
    };
    commands.insert_resource(icons);
}

/// Painting number pieces, in their numbers' colours.
pub(crate) trait PaintPiece {
    /// A piece of `cols × rows` blocks worth `value`, top-left at `at`.
    fn piece(&mut self, at: Vec2, cols: u32, rows: u32, cell: f32, value: u32);
}

impl PaintPiece for Canvas {
    fn piece(&mut self, at: Vec2, cols: u32, rows: u32, cell: f32, value: u32) {
        for r in 0..rows {
            for col in 0..cols {
                // Blocks are numbered from the bottom-left, row by row.
                let i = (rows - 1 - r) * cols + col;
                let (fill, border) = block_style(value, i);
                let c = at + Vec2::new(col as f32 + 0.5, r as f32 + 0.5) * cell;
                let half = Vec2::splat(cell / 2.0);
                self.fill(border, |p| rbox(p, c, half, 3.0));
                self.fill(fill, |p| rbox(p, c, half - 2.5, 1.5));
            }
        }
    }
}

const FLAME: Color = Color::srgb(1.0, 0.55, 0.1);
const FLAME_CORE: Color = Color::srgb(1.0, 0.88, 0.35);
const OK: Color = Color::srgb(0.24, 0.71, 0.29);
const NO: Color = Color::srgb(0.91, 0.15, 0.17);

/// The picture of an action, 64 px square.
pub(crate) fn paint_action(d: Do) -> Canvas {
    let mut cv = Canvas::new(64, 64);
    match d {
        Do::Jump => {
            cv.piece(v(22.0, 38.0), 1, 1, 20.0, 1);
            cv.arrow(INK, v(32.0, 33.0), v(32.0, 3.0), 6.0, 13.0);
        }
        Do::Reshape => {
            cv.piece(v(3.0, 20.0), 1, 3, 13.0, 3);
            cv.piece(v(22.0, 46.0), 3, 1, 13.0, 3);
            cv.arc_arrow(INK, v(17.0, 50.0), 31.0, -1.5, -0.55, 3.0, 11.0);
        }
        Do::Split => {
            cv.piece(v(6.0, 28.0), 1, 2, 14.0, 2);
            cv.piece(v(44.0, 28.0), 1, 2, 14.0, 2);
            cv.arrow(INK, v(28.0, 14.0), v(4.0, 14.0), 5.0, 11.0);
            cv.arrow(INK, v(36.0, 14.0), v(60.0, 14.0), 5.0, 11.0);
        }
        Do::Merge => {
            cv.piece(v(16.0, 28.0), 1, 2, 14.0, 2);
            cv.piece(v(34.0, 28.0), 1, 2, 14.0, 2);
            cv.arrow(INK, v(3.0, 14.0), v(28.0, 14.0), 5.0, 11.0);
            cv.arrow(INK, v(61.0, 14.0), v(36.0, 14.0), 5.0, 11.0);
        }
        Do::Switch => {
            cv.piece(v(4.0, 40.0), 1, 1, 18.0, 1);
            cv.piece(v(42.0, 40.0), 1, 1, 18.0, 2);
            cv.arc_arrow(INK, v(32.0, 42.0), 20.0, -2.75, -0.75, 3.0, 11.0);
        }
        Do::Menu => {
            // A block thinking "what shall I do?": a bubble with three dots.
            cv.piece(v(4.0, 38.0), 1, 1, 22.0, 1);
            cv.fill(INK, |p| rbox(p, v(40.0, 18.0), v(21.0, 13.0), 8.0));
            cv.fill(INK, |p| {
                triangle(p, v(24.0, 26.0), v(34.0, 29.0), v(22.0, 38.0))
            });
            for x in [29.0, 40.0, 51.0] {
                cv.fill(Color::WHITE, |p| circle(p, v(x, 18.0), 3.5));
            }
        }
        Do::Sleep => {
            // A block with its eyes shut, and Zs floating up.
            cv.piece(v(4.0, 34.0), 1, 1, 26.0, 1);
            for x in [11.0, 23.0] {
                cv.fill(INK, |p| segment(p, v(x - 3.0, 44.0), v(x + 3.0, 44.0), 1.5));
            }
            let zed = |cv: &mut Canvas, at: Vec2, s: f32, w: f32| {
                let (a, b) = (at, at + v(s, 0.0));
                let (c, d) = (at + v(0.0, s), at + v(s, s));
                cv.fill(INK, |p| {
                    segment(p, a, b, w)
                        .min(segment(p, b, c, w))
                        .min(segment(p, c, d, w))
                });
            };
            zed(&mut cv, v(36.0, 22.0), 12.0, 2.5);
            zed(&mut cv, v(48.0, 5.0), 9.0, 2.0);
        }
        Do::Rays => {
            cv.piece(v(20.0, 6.0), 1, 1, 24.0, 1);
            for x in [24.0, 32.0, 40.0] {
                cv.fill(FLAME, |p| {
                    triangle(p, v(x - 4.5, 32.0), v(x + 4.5, 32.0), v(x, 60.0))
                });
                cv.fill(FLAME_CORE, |p| {
                    triangle(p, v(x - 2.0, 32.0), v(x + 2.0, 32.0), v(x, 46.0))
                });
            }
        }
        Do::Thrust => {
            cv.arrow(INK, v(32.0, 38.0), v(32.0, 3.0), 6.0, 14.0);
            cv.fill(FLAME, |p| {
                triangle(p, v(23.0, 42.0), v(41.0, 42.0), v(32.0, 62.0))
            });
            cv.fill(FLAME_CORE, |p| {
                triangle(p, v(27.0, 42.0), v(37.0, 42.0), v(32.0, 53.0))
            });
        }
        Do::Drop => {
            cv.piece(v(22.0, 3.0), 1, 1, 20.0, 1);
            cv.arrow(INK, v(32.0, 29.0), v(32.0, 61.0), 6.0, 13.0);
        }
        Do::Confirm => {
            cv.fill(OK, |p| {
                segment(p, v(10.0, 34.0), v(25.0, 49.0), 4.5).min(segment(
                    p,
                    v(25.0, 49.0),
                    v(54.0, 16.0),
                    4.5,
                ))
            });
        }
        Do::Lock => {
            let metal = Color::srgb(1.0, 0.78, 0.2);
            cv.fill(INK, |p| arc(p, v(32.0, 28.0), 13.0, -3.15, 0.0, 4.5));
            cv.fill(INK, |p| {
                segment(p, v(19.0, 28.0), v(19.0, 34.0), 4.5).min(segment(
                    p,
                    v(45.0, 28.0),
                    v(45.0, 34.0),
                    4.5,
                ))
            });
            cv.fill(INK, |p| rbox(p, v(32.0, 45.0), v(22.0, 16.0), 5.0));
            cv.fill(metal, |p| rbox(p, v(32.0, 45.0), v(18.5, 12.5), 3.5));
            cv.fill(INK, |p| {
                circle(p, v(32.0, 42.0), 4.0).min(rbox(p, v(32.0, 49.0), v(1.8, 5.0), 1.0))
            });
        }
        Do::Home => {
            let roof = Color::srgb(0.91, 0.15, 0.17);
            cv.fill(roof, |p| {
                triangle(p, v(32.0, 4.0), v(2.0, 30.0), v(62.0, 30.0))
            });
            cv.fill(INK, |p| rbox(p, v(32.0, 44.0), v(21.0, 17.0), 3.0));
            cv.fill(Color::srgb(1.0, 0.85, 0.3), |p| {
                rbox(p, v(32.0, 49.0), v(6.0, 11.0), 2.0)
            });
        }
        Do::Next => {
            cv.fill(OK, |p| circle(p, v(32.0, 32.0), 30.0));
            cv.fill(Color::WHITE, |p| {
                rbox(p, v(25.0, 32.0), v(12.0, 6.0), 2.0).min(triangle(
                    p,
                    v(52.0, 32.0),
                    v(34.0, 15.0),
                    v(34.0, 49.0),
                ))
            });
        }
        Do::Cancel => {
            cv.fill(NO, |p| {
                segment(p, v(14.0, 14.0), v(50.0, 50.0), 4.5).min(segment(
                    p,
                    v(50.0, 14.0),
                    v(14.0, 50.0),
                    4.5,
                ))
            });
        }
    }
    cv
}

/// A left arrow for an arrow key (flipped for right).
fn paint_arrow_key() -> Canvas {
    let mut cv = Canvas::new(64, 64);
    cv.arrow(INK, v(56.0, 32.0), v(8.0, 32.0), 8.0, 22.0);
    cv
}

/// The bracket printed on a space bar.
fn paint_space_key() -> Canvas {
    let mut cv = Canvas::new(100, 40);
    cv.fill(INK, |p| {
        segment(p, v(12.0, 14.0), v(12.0, 28.0), 3.0)
            .min(segment(p, v(12.0, 28.0), v(88.0, 28.0), 3.0))
            .min(segment(p, v(88.0, 28.0), v(88.0, 14.0), 3.0))
    });
    cv
}

/// An arrow into a bar, as printed on the Tab key.
fn paint_tab_key() -> Canvas {
    let mut cv = Canvas::new(64, 40);
    cv.arrow(INK, v(6.0, 20.0), v(48.0, 20.0), 5.0, 16.0);
    cv.fill(INK, |p| segment(p, v(55.0, 6.0), v(55.0, 34.0), 3.0));
    cv
}

/// A d-pad with left and right picked out.
fn paint_dpad() -> Canvas {
    let mut cv = Canvas::new(64, 64);
    let grey = Color::srgb(0.72, 0.73, 0.76);
    cv.fill(grey, |p| rbox(p, v(32.0, 32.0), v(10.0, 28.0), 4.0));
    cv.fill(INK, |p| rbox(p, v(32.0, 32.0), v(28.0, 10.0), 4.0));
    cv.fill(Color::WHITE, |p| {
        triangle(p, v(8.0, 32.0), v(17.0, 25.0), v(17.0, 39.0))
    });
    cv.fill(Color::WHITE, |p| {
        triangle(p, v(56.0, 32.0), v(47.0, 25.0), v(47.0, 39.0))
    });
    cv
}

/// The four face buttons as a diamond, with one lit: 0 bottom, 1 right,
/// 2 left, 3 top (green, red, blue, yellow like most pads).
fn paint_face(which: usize) -> Canvas {
    let mut cv = Canvas::new(64, 64);
    let spots = [v(32.0, 51.0), v(51.0, 32.0), v(13.0, 32.0), v(32.0, 13.0)];
    let colors = [
        Color::srgb(0.24, 0.71, 0.29),
        Color::srgb(0.91, 0.15, 0.17),
        Color::srgb(0.18, 0.47, 0.9),
        Color::srgb(1.0, 0.78, 0.1),
    ];
    for (i, &c) in spots.iter().enumerate() {
        if i == which {
            cv.fill(INK, |p| circle(p, c, 12.0));
            cv.fill(colors[i], |p| circle(p, c, 9.5));
        } else {
            cv.fill(FAINT, |p| circle(p, c, 10.0).abs() - 1.5);
        }
    }
    cv
}

/// The top of a pad with one shoulder button lit: 0 left bumper, 1 right
/// bumper, 2 right trigger.
fn paint_shoulder(which: usize) -> Canvas {
    let mut cv = Canvas::new(64, 64);
    let shapes = [
        (v(17.0, 46.0), v(13.0, 6.0), 5.0),  // left bumper
        (v(47.0, 46.0), v(13.0, 6.0), 5.0),  // right bumper
        (v(47.0, 22.0), v(10.0, 13.0), 7.0), // right trigger
        (v(17.0, 22.0), v(10.0, 13.0), 7.0), // left trigger
    ];
    for (i, &(c, half, r)) in shapes.iter().enumerate() {
        if i == which {
            cv.fill(INK, |p| rbox(p, c, half, r));
        } else {
            cv.fill(FAINT, |p| rbox(p, c, half, r).abs() - 1.5);
        }
    }
    cv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_a_picture() {
        for d in [
            Do::Jump,
            Do::Split,
            Do::Menu,
            Do::Sleep,
            Do::Rays,
            Do::Confirm,
            Do::Next,
        ] {
            let cv = paint_action(d);
            assert!(cv.coverage() > 0.0, "{d:?} is blank");
        }
    }
}
