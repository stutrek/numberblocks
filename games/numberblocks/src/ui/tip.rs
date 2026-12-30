//! A moving picture under the hint, for things words can't teach a child who
//! can't read yet. When a level has Octonaughty or Terrible Twos in it, a
//! little block runs along and hops over a Two running the other way, with a
//! dotted line showing the jump.

use bevy::prelude::*;

use crate::naughty::{MASK_PINK, Octonaughty, TWO_PURPLE, TerribleTwo};
use crate::ui::controls::PaintPiece;
use crate::ui::hud::HudColumn;
use crate::ui::menu::MenuOpen;
use crate::ui::toolbar::ScreenLayout;
use kit::paint::{Canvas, arc, circle, rbox, v};
use kit::theme::{FAINT, INK};

const W: f32 = 170.0;
const H: f32 = 96.0;
/// Height of the ground the figures stand on, from the panel's bottom.
const GROUND: f32 = 12.0;
const HOPPER: f32 = 20.0;
/// The Two's picture, shoes and all, drawn at half size.
const TWO: Vec2 = Vec2::new(20.0, 38.0);
/// How high the hop goes, in px.
const HOP: f32 = 56.0;
/// Seconds for one loop of the picture.
const LOOP: f32 = 2.6;
/// The hop, as a fraction of the loop.
const HOP_START: f32 = 0.52;
const HOP_END: f32 = 0.86;

#[derive(Component)]
pub struct TipRoot;

#[derive(Component)]
pub struct TipHopper;

#[derive(Component)]
pub struct TipTwo;

/// Where the hopper's left edge and the Two's left edge are, and how high
/// the hopper is off the ground, at `u` (0..1) through the loop.
fn pose(u: f32) -> (f32, f32, f32) {
    let hopper_x = 15.0 + 110.0 * u;
    let two_x = 175.0 - 120.0 * u;
    let s = (u - HOP_START) / (HOP_END - HOP_START);
    let y = if (0.0..=1.0).contains(&s) {
        4.0 * HOP * s * (1.0 - s)
    } else {
        0.0
    };
    (hopper_x, two_x, y)
}

/// Runs after `spawn_hud`: the panel goes at the end of the HUD column, so it
/// sits under the hint however many lines that takes.
pub fn spawn_tip(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    column: Single<Entity, With<HudColumn>>,
) {
    let hopper = images.add(paint_hopper().into_image());
    let two = images.add(paint_two().into_image());
    let path = images.add(paint_path().into_image());
    let tip = commands
        .spawn((
            TipRoot,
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
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.55)),
        ))
        .with_children(|c| {
            c.spawn((
                ImageNode::new(path),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(W),
                    height: px(H),
                    ..default()
                },
            ));
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    bottom: px(GROUND - 4.0),
                    width: px(W),
                    height: px(4),
                    ..default()
                },
                BackgroundColor(INK.with_alpha(0.6)),
            ));
            c.spawn((
                TipTwo,
                ImageNode::new(two),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(GROUND),
                    width: px(TWO.x),
                    height: px(TWO.y),
                    ..default()
                },
            ));
            c.spawn((
                TipHopper,
                ImageNode::new(hopper),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(HOPPER),
                    height: px(HOPPER),
                    ..default()
                },
            ));
        })
        .id();
    commands.entity(*column).add_child(tip);
}

pub fn update_tip(
    time: Res<Time>,
    menu: Res<MenuOpen>,
    layout: Res<ScreenLayout>,
    naughty: Query<(), Or<(With<Octonaughty>, With<TerribleTwo>)>>,
    mut root: Single<&mut Node, (With<TipRoot>, Without<TipHopper>, Without<TipTwo>)>,
    mut hopper: Single<&mut Node, (With<TipHopper>, Without<TipTwo>, Without<TipRoot>)>,
    mut two: Single<&mut Node, (With<TipTwo>, Without<TipHopper>, Without<TipRoot>)>,
) {
    // In the compact layout's chip, only while the level is introduced.
    let show = !menu.0 && layout.details && !naughty.is_empty();
    let want = if show { Display::Flex } else { Display::None };
    if root.display != want {
        root.display = want;
    }
    if !show {
        return;
    }
    let u = (time.elapsed_secs() / LOOP).fract();
    let (hx, tx, y) = pose(u);
    hopper.left = px(hx);
    hopper.bottom = px(GROUND + y);
    two.left = px(tx);
}

/// A red 1 looking ahead to the right.
fn paint_hopper() -> Canvas {
    let mut cv = Canvas::new(40, 40);
    cv.piece(v(0.0, 0.0), 1, 1, 40.0, 1);
    for x in [16.0, 28.0] {
        cv.fill(Color::WHITE, |p| circle(p, v(x, 15.0), 5.0));
        cv.fill(INK, |p| circle(p, v(x + 1.5, 15.0), 2.5));
    }
    cv.fill(INK, |p| arc(p, v(21.0, 24.0), 6.0, 0.4, 2.7, 1.2));
    cv
}

/// A Terrible Two running left, dressed as in the game (see
/// `naughty::build_two`): pink mask, purple legs, pink shoes.
pub(crate) fn paint_two() -> Canvas {
    let mut cv = Canvas::new(40, 76);
    for x in [13.0, 27.0] {
        cv.fill(TWO_PURPLE, |p| rbox(p, v(x, 67.0), v(2.5, 4.0), 1.0));
        cv.fill(MASK_PINK, |p| rbox(p, v(x - 2.0, 72.0), v(5.5, 3.0), 2.0));
    }
    cv.piece(v(4.0, 0.0), 1, 2, 32.0, 2);
    cv.fill(MASK_PINK, |p| rbox(p, v(20.0, 12.0), v(18.0, 7.5), 2.0));
    for x in [13.0, 27.0] {
        cv.fill(Color::WHITE, |p| rbox(p, v(x, 12.0), v(4.5, 5.0), 1.0));
        cv.fill(INK, |p| rbox(p, v(x - 2.5, 12.5), v(2.0, 3.0), 0.5));
    }
    cv.fill(Color::srgb(0.9, 0.45, 0.45), |p| {
        arc(p, v(18.0, 19.0), 6.0, 0.3, 2.85, 1.5)
    });
    cv
}

/// Dots along the hopper's jump, the same path `pose` takes it on.
fn paint_path() -> Canvas {
    let mut cv = Canvas::new(W as usize, H as usize);
    let steps = 11;
    for i in 0..=steps {
        let u = HOP_START + (HOP_END - HOP_START) * i as f32 / steps as f32;
        let (hx, _, y) = pose(u);
        // Canvas y points down; centre of the hopper.
        let c = v(hx + HOPPER / 2.0, H - (GROUND + y + HOPPER / 2.0));
        cv.fill(FAINT, |p| circle(p, c, 2.2));
    }
    cv
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The picture must show a clean jump: whenever the hopper and the Two
    /// overlap side to side, the hopper is above the Two's head.
    #[test]
    fn hopper_clears_the_two() {
        let mut passed = false;
        for i in 0..=1000 {
            let (hx, tx, y) = pose(i as f32 / 1000.0);
            let overlap = hx + HOPPER > tx && hx < tx + TWO.x;
            if overlap {
                passed = true;
                assert!(y > TWO.y, "hopper hits the Two at u={}", i as f32 / 1000.0);
            }
        }
        assert!(passed, "the hopper never meets the Two");
    }
}
