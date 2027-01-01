//! Little looping pictures under the hint, one for the main idea of each
//! level, for children who can't read it: a block walking and growing, a
//! tall piece going flat under a low roof, a piece splitting so one half can
//! sit on a plate and open a gate, a door that only lets its number in, a
//! hop over lava, a staircase being built, Rocket Ten blasting off.
//!
//! The tip is picked from what the level has in it. Levels with Terrible
//! Twos show the hop-over-a-Two picture instead (see `ui::tip`).
//!
//! Each picture is a few actors (images, or a number) moving between
//! keyframes over a loop, on a painted backdrop.

use bevy::prelude::*;

use crate::game::Game;
use crate::hazards::FireBar;
use crate::mechanisms::{NumberDoor, Plate};
use crate::naughty::{Octonaughty, TerribleTwo};
use crate::numbers::DoorRule;
use crate::physics::Aabb;
use crate::rocket::LaunchPad;
use crate::say::Pic;
use crate::stairs::Staircase;
use crate::ui::controls::PaintPiece;
use crate::ui::hud::HudColumn;
use crate::ui::menu::MenuOpen;
use crate::ui::pics::Pics;
use crate::ui::toolbar::ScreenLayout;
use kit::paint::{Canvas, circle, rbox, v};
use kit::theme::INK;

const W: f32 = 170.0;
const H: f32 = 96.0;
/// The ground's top, from the panel's bottom.
const GROUND: f32 = 12.0;
/// Seconds for one loop.
const LOOP: f32 = 4.0;
/// Size of a block in the pictures.
const B: f32 = 16.0;

/// Which picture a level gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tip {
    /// Walk, collect a block, grow.
    Grow,
    /// Tall piece meets a low roof, goes flat, crawls under.
    Shape,
    /// Split, one half sits on a plate, the gate opens, the other goes on.
    Plate,
    /// Too big for a door: split off the extra and walk through.
    Door,
    /// A club door: one more block makes you a member.
    Club,
    /// Hop over lava.
    Lava,
    /// Build a staircase 1, 2, 3.
    Stairs,
    /// Ten on the launch pad blasts off.
    Rocket,
}

/// What a level is about, from what's in it (most special first).
pub fn pick_tip(
    rocket: bool,
    stairs: bool,
    doors: &[DoorRule],
    plate: bool,
    hazard: bool,
    shape_hint: bool,
) -> Tip {
    if rocket {
        Tip::Rocket
    } else if stairs {
        Tip::Stairs
    } else if doors.iter().any(|d| matches!(d, DoorRule::Club(_))) {
        Tip::Club
    } else if !doors.is_empty() {
        Tip::Door
    } else if plate {
        Tip::Plate
    } else if shape_hint {
        Tip::Shape
    } else if hazard {
        Tip::Lava
    } else {
        Tip::Grow
    }
}

/// One keyframe: where an actor's bottom-left corner is (px from the
/// panel's bottom-left) and how solid it is, `u` (0..1) through the loop.
#[derive(Clone, Copy, Debug)]
struct Key {
    u: f32,
    at: Vec2,
    alpha: f32,
}

fn key(u: f32, x: f32, y: f32) -> Key {
    Key {
        u,
        at: v(x, y),
        alpha: 1.0,
    }
}

fn hide(u: f32, x: f32, y: f32) -> Key {
    Key {
        u,
        at: v(x, y),
        alpha: 0.0,
    }
}

/// What an actor looks like.
enum Look {
    Image(Handle<Image>, Vec2),
    Number(u32, f32),
}

struct Actor {
    look: Look,
    keys: Vec<Key>,
}

/// Where an actor is at `u`: between the keys either side, or held at the
/// first or last.
fn sample(keys: &[Key], u: f32) -> (Vec2, f32) {
    let Some(first) = keys.first() else {
        return (Vec2::ZERO, 0.0);
    };
    if u <= first.u {
        return (first.at, first.alpha);
    }
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if u <= b.u {
            let t = if b.u > a.u {
                (u - a.u) / (b.u - a.u)
            } else {
                1.0
            };
            return (a.at.lerp(b.at, t), a.alpha + (b.alpha - a.alpha) * t);
        }
    }
    let last = keys[keys.len() - 1];
    (last.at, last.alpha)
}

/// A moving thing in the picture.
#[derive(Component)]
pub struct SceneActor {
    keys: Vec<Key>,
}

/// The panel.
#[derive(Component)]
pub struct SceneRoot {
    shown: Option<Tip>,
}

pub fn spawn_scene_tip(mut commands: Commands, column: Single<Entity, With<HudColumn>>) {
    let root = commands
        .spawn((
            SceneRoot { shown: None },
            Node {
                display: Display::None,
                margin: UiRect::top(px(4)),
                width: px(W),
                height: px(H),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(10)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.78, 0.92, 0.98)),
        ))
        .id();
    commands.entity(*column).add_child(root);
}

/// A piece with a face, `cols × rows` blocks of `cell` px.
fn paint_piece(value: u32, cols: u32, rows: u32, cell: f32) -> Canvas {
    let mut cv = Canvas::new((cols as f32 * cell) as usize, (rows as f32 * cell) as usize);
    cv.piece(Vec2::ZERO, cols, rows, cell, value);
    let cx = cols as f32 * cell / 2.0;
    let eye = cell * 0.4;
    for side in [-1.0, 1.0] {
        cv.fill(Color::WHITE, |p| {
            circle(p, v(cx + side * cell * 0.22, eye), cell * 0.14)
        });
        cv.fill(INK, |p| {
            circle(p, v(cx + side * cell * 0.22 + 1.0, eye), cell * 0.07)
        });
    }
    cv
}

/// The ground and what's built on it.
fn paint_backdrop(tip: Tip) -> Canvas {
    let mut cv = Canvas::new(W as usize, H as usize);
    let earth = Color::srgb(0.54, 0.35, 0.21);
    let grass = Color::srgb(0.365, 0.733, 0.298);
    // y in the canvas points down: the ground's top is at H - GROUND.
    let top = H - GROUND;
    let ground = |cv: &mut Canvas, x0: f32, x1: f32| {
        cv.fill(earth, |p| {
            rbox(
                p,
                v((x0 + x1) / 2.0, top + GROUND / 2.0),
                v((x1 - x0) / 2.0, GROUND / 2.0),
                0.0,
            )
        });
        cv.fill(grass, |p| {
            rbox(
                p,
                v((x0 + x1) / 2.0, top + 1.5),
                v((x1 - x0) / 2.0, 1.5),
                0.0,
            )
        });
    };
    match tip {
        Tip::Lava => {
            ground(&mut cv, 0.0, 70.0);
            ground(&mut cv, 106.0, W);
            let lava = Color::srgb(1.0, 0.42, 0.1);
            cv.fill(lava, |p| rbox(p, v(88.0, top + 6.0), v(18.0, 6.0), 0.0));
            cv.fill(Color::srgb(1.0, 0.8, 0.2), |p| {
                circle(p, v(80.0, top + 3.0), 2.5).min(circle(p, v(95.0, top + 4.0), 2.0))
            });
        }
        _ => ground(&mut cv, 0.0, W),
    }
    match tip {
        Tip::Shape => {
            // A low roof: room underneath for one block.
            let roof_bottom = top - B - 3.0;
            cv.fill(earth, |p| {
                rbox(
                    p,
                    v(125.0, roof_bottom / 2.0),
                    v(32.0, roof_bottom / 2.0),
                    0.0,
                )
            });
        }
        Tip::Plate => {
            cv.fill(Color::srgb(1.0, 0.8, 0.1), |p| {
                rbox(p, v(44.0, top - 2.0), v(9.0, 2.0), 1.0)
            });
        }
        Tip::Stairs => {
            for (i, h) in [1.0, 2.0, 3.0].iter().enumerate() {
                let x = 40.0 + i as f32 * B + B / 2.0;
                cv.fill(INK.with_alpha(0.35), |p| {
                    rbox(p, v(x, top - h * B / 2.0), v(B / 2.0, h * B / 2.0), 1.5).abs() - 0.8
                });
            }
        }
        _ => {}
    }
    cv
}

/// The actors for a tip.
fn actors(tip: Tip, pics: &Pics, images: &mut Assets<Image>) -> Vec<Actor> {
    let piece = |images: &mut Assets<Image>, value: u32, cols: u32, rows: u32| {
        Look::Image(
            images.add(paint_piece(value, cols, rows, B).into_image()),
            v(cols as f32 * B, rows as f32 * B),
        )
    };
    let pic = |p: Pic, size: Vec2| Look::Image(pics.get(p).0, size);
    let g = GROUND;
    match tip {
        Tip::Grow => vec![
            Actor {
                look: pic(Pic::Collect, v(22.0, 22.0)),
                keys: vec![
                    key(0.0, 86.0, g),
                    key(0.38, 86.0, g),
                    hide(0.42, 86.0, g + 10.0),
                    hide(1.0, 86.0, g),
                ],
            },
            Actor {
                look: piece(images, 1, 1, 1),
                keys: vec![
                    key(0.0, 12.0, g),
                    key(0.4, 72.0, g),
                    hide(0.41, 72.0, g),
                    hide(1.0, 72.0, g),
                ],
            },
            Actor {
                look: piece(images, 2, 1, 2),
                keys: vec![
                    hide(0.0, 72.0, g),
                    hide(0.4, 72.0, g),
                    key(0.42, 72.0, g),
                    key(0.9, 140.0, g),
                    hide(1.0, 140.0, g),
                ],
            },
        ],
        Tip::Shape => vec![
            Actor {
                look: piece(images, 3, 1, 3),
                keys: vec![
                    key(0.0, 10.0, g),
                    key(0.3, 74.0, g),
                    key(0.42, 74.0, g),
                    hide(0.45, 74.0, g),
                    hide(1.0, 74.0, g),
                ],
            },
            Actor {
                look: pic(Pic::Shape, v(26.0, 26.0)),
                keys: vec![
                    hide(0.0, 90.0, 60.0),
                    hide(0.32, 90.0, 60.0),
                    key(0.36, 90.0, 62.0),
                    key(0.48, 90.0, 62.0),
                    hide(0.52, 90.0, 62.0),
                    hide(1.0, 90.0, 62.0),
                ],
            },
            Actor {
                look: piece(images, 3, 3, 1),
                keys: vec![
                    hide(0.0, 58.0, g),
                    hide(0.44, 58.0, g),
                    key(0.47, 58.0, g),
                    key(0.92, 160.0, g),
                    hide(1.0, 160.0, g),
                ],
            },
        ],
        Tip::Plate => {
            let gate = {
                let mut cv = Canvas::new(10, 64);
                cv.fill(Color::srgb(0.45, 0.47, 0.55), |p| {
                    rbox(p, v(5.0, 32.0), v(5.0, 32.0), 2.0)
                });
                images.add(cv.into_image())
            };
            vec![
                Actor {
                    look: Look::Image(gate, v(10.0, 64.0)),
                    keys: vec![
                        key(0.0, 110.0, g),
                        key(0.36, 110.0, g),
                        key(0.44, 110.0, g + 56.0),
                        key(0.95, 110.0, g + 56.0),
                        key(1.0, 110.0, g),
                    ],
                },
                Actor {
                    look: piece(images, 4, 2, 2),
                    keys: vec![
                        key(0.0, 6.0, g),
                        key(0.25, 34.0, g),
                        hide(0.28, 34.0, g),
                        hide(1.0, 34.0, g),
                    ],
                },
                Actor {
                    look: piece(images, 2, 1, 2),
                    keys: vec![
                        hide(0.0, 36.0, g),
                        hide(0.27, 36.0, g),
                        key(0.3, 36.0, g + 2.0),
                        hide(1.0, 36.0, g + 2.0),
                    ],
                },
                Actor {
                    look: pic(Pic::Zzz, v(18.0, 18.0)),
                    keys: vec![
                        hide(0.0, 50.0, 48.0),
                        hide(0.34, 50.0, 48.0),
                        key(0.38, 50.0, 50.0),
                        key(0.95, 50.0, 56.0),
                        hide(1.0, 50.0, 56.0),
                    ],
                },
                Actor {
                    look: piece(images, 2, 1, 2),
                    keys: vec![
                        hide(0.0, 52.0, g),
                        hide(0.27, 52.0, g),
                        key(0.3, 56.0, g),
                        key(0.44, 60.0, g),
                        key(0.9, 150.0, g),
                        hide(1.0, 150.0, g),
                    ],
                },
            ]
        }
        Tip::Door | Tip::Club => {
            let club = tip == Tip::Club;
            let (door_pic, need) = if club { (Pic::Club, 2) } else { (Pic::Door, 3) };
            let mut list = vec![
                Actor {
                    look: pic(door_pic, v(44.0, 44.0)),
                    keys: vec![key(0.0, 94.0, g)],
                },
                // The number on the door's plate.
                Actor {
                    look: Look::Number(need, 13.0),
                    keys: vec![key(0.0, 112.0, g + 23.0)],
                },
            ];
            if club {
                // 3 can't get in; one more block makes 4, in the 2s club.
                list.extend([
                    Actor {
                        look: pic(Pic::Collect, v(18.0, 18.0)),
                        keys: vec![
                            key(0.0, 40.0, 60.0),
                            key(0.38, 40.0, 60.0),
                            key(0.44, 72.0, g + 40.0),
                            hide(0.48, 76.0, g + 36.0),
                            hide(1.0, 40.0, 60.0),
                        ],
                    },
                    Actor {
                        look: piece(images, 3, 1, 3),
                        keys: vec![
                            key(0.0, 10.0, g),
                            key(0.25, 76.0, g),
                            key(0.3, 72.0, g),
                            key(0.45, 72.0, g),
                            hide(0.47, 72.0, g),
                            hide(1.0, 72.0, g),
                        ],
                    },
                    Actor {
                        look: piece(images, 4, 2, 2),
                        keys: vec![
                            hide(0.0, 68.0, g),
                            hide(0.46, 68.0, g),
                            key(0.48, 68.0, g),
                            key(0.92, 160.0, g),
                            hide(1.0, 160.0, g),
                        ],
                    },
                ]);
            } else {
                // 4 bumps the door for 3, splits off 1, and 3 walks in.
                list.extend([
                    Actor {
                        look: piece(images, 4, 2, 2),
                        keys: vec![
                            key(0.0, 10.0, g),
                            key(0.25, 66.0, g),
                            key(0.3, 62.0, g),
                            key(0.4, 62.0, g),
                            hide(0.42, 62.0, g),
                            hide(1.0, 62.0, g),
                        ],
                    },
                    Actor {
                        look: pic(Pic::Split, v(24.0, 24.0)),
                        keys: vec![
                            hide(0.0, 64.0, 62.0),
                            hide(0.3, 64.0, 62.0),
                            key(0.33, 64.0, 64.0),
                            key(0.42, 64.0, 64.0),
                            hide(0.45, 64.0, 64.0),
                            hide(1.0, 64.0, 64.0),
                        ],
                    },
                    Actor {
                        look: piece(images, 1, 1, 1),
                        keys: vec![
                            hide(0.0, 56.0, g),
                            hide(0.41, 56.0, g),
                            key(0.43, 52.0, g),
                            key(0.95, 52.0, g),
                            hide(1.0, 52.0, g),
                        ],
                    },
                    Actor {
                        look: piece(images, 3, 1, 3),
                        keys: vec![
                            hide(0.0, 72.0, g),
                            hide(0.41, 72.0, g),
                            key(0.43, 72.0, g),
                            key(0.92, 160.0, g),
                            hide(1.0, 160.0, g),
                        ],
                    },
                ]);
            }
            list
        }
        Tip::Lava => {
            // A hop over the pit, as a few points on an arc.
            let mut keys = vec![key(0.0, 10.0, g), key(0.3, 54.0, g)];
            for i in 1..=6 {
                let s = i as f32 / 6.0;
                keys.push(key(
                    0.3 + 0.3 * s,
                    54.0 + 58.0 * s,
                    g + 4.0 * 38.0 * s * (1.0 - s),
                ));
            }
            keys.extend([key(0.95, 150.0, g), hide(1.0, 150.0, g)]);
            vec![Actor {
                look: piece(images, 2, 1, 2),
                keys,
            }]
        }
        Tip::Stairs => {
            let mut list = Vec::new();
            for (i, h) in [1u32, 2, 3].iter().enumerate() {
                let x = 40.0 + i as f32 * B;
                let at = 0.1 + 0.22 * i as f32;
                list.push(Actor {
                    look: piece(images, *h, 1, *h),
                    keys: vec![
                        hide(0.0, x, g),
                        hide(at, x, g),
                        key(at + 0.04, x, g),
                        key(0.95, x, g),
                        hide(1.0, x, g),
                    ],
                });
                list.push(Actor {
                    look: Look::Number(*h, 14.0),
                    keys: vec![
                        hide(0.0, x + 4.0, g + *h as f32 * B + 2.0),
                        hide(at, x + 4.0, g + *h as f32 * B + 2.0),
                        key(at + 0.04, x + 4.0, g + *h as f32 * B + 2.0),
                        key(0.95, x + 4.0, g + *h as f32 * B + 2.0),
                        hide(1.0, x + 4.0, g + *h as f32 * B + 2.0),
                    ],
                });
            }
            list
        }
        Tip::Rocket => vec![
            Actor {
                look: pic(Pic::LaunchPad, v(40.0, 40.0)),
                keys: vec![key(0.0, 64.0, g - 6.0)],
            },
            Actor {
                look: Look::Image(
                    images.add(paint_piece(10, 2, 5, 11.0).into_image()),
                    v(22.0, 55.0),
                ),
                keys: vec![
                    key(0.0, 6.0, g + 6.0),
                    key(0.3, 73.0, g + 6.0),
                    key(0.42, 73.0, g + 6.0),
                    hide(0.44, 73.0, g + 6.0),
                    hide(1.0, 73.0, g + 6.0),
                ],
            },
            Actor {
                look: pic(Pic::Rocket, v(44.0, 44.0)),
                keys: vec![
                    hide(0.0, 62.0, g + 6.0),
                    hide(0.43, 62.0, g + 6.0),
                    key(0.46, 62.0, g + 6.0),
                    key(0.55, 62.0, g + 10.0),
                    key(0.85, 62.0, H + 10.0),
                    hide(1.0, 62.0, H + 10.0),
                ],
            },
        ],
    }
}

/// Show the level's tip (unless Twos are about: see `ui::tip`), and move its
/// actors.
#[allow(clippy::too_many_arguments)]
pub fn update_scene_tip(
    mut commands: Commands,
    time: Res<Time>,
    menu: Res<MenuOpen>,
    layout: Res<ScreenLayout>,
    game: Res<Game>,
    pics: Option<Res<Pics>>,
    mut images: ResMut<Assets<Image>>,
    naughty: Query<(), Or<(With<Octonaughty>, With<TerribleTwo>)>>,
    pads: Query<(), With<LaunchPad>>,
    stairs: Query<(), With<Staircase>>,
    doors: Query<&NumberDoor>,
    plates: Query<(), With<Plate>>,
    bars: Query<(), With<FireBar>>,
    root: Single<(Entity, &mut SceneRoot, &mut Node), Without<SceneActor>>,
    mut actors_q: Query<(&SceneActor, &mut Node, &mut ImageNode), Without<SceneRoot>>,
    mut numbers: Query<
        (&SceneActor, &mut Node, &mut TextColor),
        (Without<SceneRoot>, Without<ImageNode>),
    >,
) {
    let (root, mut scene, mut node) = root.into_inner();
    let Some(pics) = pics else { return };
    // Races show their goal sign instead.
    let show = !menu.0
        && layout.details
        && naughty.is_empty()
        && game.level.kind != crate::level::LevelKind::Race;
    let want = if show { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    if !show {
        return;
    }
    let grid = &game.level.grid;
    let everywhere = Aabb::new(Vec2::ZERO, grid.size_px());
    let rules: Vec<DoorRule> = doors.iter().map(|d| d.rule).collect();
    let tip = pick_tip(
        !pads.is_empty(),
        !stairs.is_empty(),
        &rules,
        !plates.is_empty(),
        grid.any_hazard(everywhere) || !bars.is_empty(),
        game.level.hint.contains("SHAPE"),
    );
    if scene.shown != Some(tip) {
        scene.shown = Some(tip);
        commands.entity(root).despawn_children();
        let backdrop = images.add(paint_backdrop(tip).into_image());
        let cast = actors(tip, &pics, &mut images);
        commands.entity(root).with_children(|c| {
            c.spawn((
                ImageNode::new(backdrop),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(W),
                    height: px(H),
                    ..default()
                },
            ));
            for a in cast {
                let place = Node {
                    position_type: PositionType::Absolute,
                    ..default()
                };
                match a.look {
                    Look::Image(h, size) => {
                        c.spawn((
                            SceneActor { keys: a.keys },
                            ImageNode::new(h),
                            Node {
                                width: px(size.x),
                                height: px(size.y),
                                ..place
                            },
                        ));
                    }
                    Look::Number(n, font) => {
                        c.spawn((
                            SceneActor { keys: a.keys },
                            Text::new(n.to_string()),
                            TextFont::from_font_size(font),
                            TextColor(INK),
                            place,
                        ));
                    }
                }
            }
        });
        return;
    }
    let u = (time.elapsed_secs() / LOOP).fract();
    for (actor, mut n, mut image) in &mut actors_q {
        let (at, alpha) = sample(&actor.keys, u);
        n.left = px(at.x);
        n.bottom = px(at.y);
        image.color = Color::WHITE.with_alpha(alpha);
    }
    for (actor, mut n, mut color) in &mut numbers {
        let (at, alpha) = sample(&actor.keys, u);
        n.left = px(at.x);
        n.bottom = px(at.y);
        color.0 = INK.with_alpha(alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_interpolate_and_hold() {
        let keys = [key(0.2, 0.0, 0.0), key(0.6, 40.0, 20.0)];
        assert_eq!(sample(&keys, 0.0).0, v(0.0, 0.0));
        assert!(sample(&keys, 0.4).0.distance(v(20.0, 10.0)) < 1e-3);
        assert_eq!(sample(&keys, 0.9).0, v(40.0, 20.0));
    }

    #[test]
    fn tips_follow_whats_in_the_level() {
        let club = [DoorRule::Club(2)];
        let equal = [DoorRule::Equal(3)];
        assert_eq!(pick_tip(true, false, &[], false, true, false), Tip::Rocket);
        assert_eq!(
            pick_tip(false, true, &equal, false, false, false),
            Tip::Stairs
        );
        assert_eq!(pick_tip(false, false, &club, true, false, false), Tip::Club);
        assert_eq!(
            pick_tip(false, false, &equal, true, false, false),
            Tip::Door
        );
        assert_eq!(pick_tip(false, false, &[], true, true, false), Tip::Plate);
        assert_eq!(pick_tip(false, false, &[], false, true, true), Tip::Shape);
        assert_eq!(pick_tip(false, false, &[], false, true, false), Tip::Lava);
        assert_eq!(pick_tip(false, false, &[], false, false, false), Tip::Grow);
    }
}
