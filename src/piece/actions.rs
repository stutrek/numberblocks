//! What the leader can do: move and jump, reshape, split, merge, switch
//! pieces and put a piece to sleep, from the actions menu or shortcuts.

use bevy::prelude::*;

use super::follow::Trail;
use super::shape::{self, Shape};
use super::{
    Body, Intent, Leader, Piece, bottom_center, first_fit, rect_at, shape_size, spawn_piece,
};
use crate::game::{Game, Phase};
use crate::hazards::{FireBar, fireballs};
use crate::input::{Action, Actions};
use crate::physics::{Aabb, Solid, TILE, fits, move_and_collide};
use crate::rocket::{Countdown, LaunchPad, Rocket, jettison, try_launch};
use crate::sound::{Sfx, Sound};
use crate::util::XorShift;

pub fn leader_control(
    mut commands: Commands,
    mut actions: ResMut<Actions>,
    mut game: ResMut<Game>,
    mut trail: ResMut<Trail>,
    leader_q: Query<(Entity, Has<Rocket>, Has<Countdown>), With<Leader>>,
    pads: Query<&LaunchPad>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<crate::fx::Fx>,
    mut pieces: PieceQuery,
    bars: Query<&FireBar>,
    mut rng: Local<XorShift>,
) {
    let danger = fireballs(&bars);
    let Ok((leader, is_rocket, counting)) = leader_q.single() else {
        return;
    };
    // The leader's state before acting, to pick a sound afterwards.
    let before = pieces.get(leader).map(|(_, p, ..)| (p.value, p.shape)).ok();
    let after = |pieces: &PieceQuery| pieces.get(leader).map(|(_, p, ..)| (p.value, p.shape)).ok();
    let top = |pieces: &PieceQuery| {
        pieces
            .get(leader)
            .map(|(_, _, b, _)| super::top_center(&b.rect))
            .unwrap_or_default()
    };
    let playing = game.phase == Phase::Playing;

    // Movement intent (none while a menu is open, counting down, or after finishing).
    {
        let Ok((_, _, _, mut intent)) = pieces.get_mut(leader) else {
            return;
        };
        let free = playing && !game.choosing() && !counting;
        intent.dir = if free { actions.dir() } else { 0.0 };
        intent.jump_held = free && actions.held(Action::Jump);
        intent.jump_pressed = free && actions.take(Action::Jump);
        intent.rays = free && actions.held(Action::Rays);
    }
    if !playing || counting {
        return;
    }
    // A racer can only switch lanes, which `race::run_race` does on Jump.
    if game.level.kind == crate::level::LevelKind::Race {
        game.close_choosers();
        return;
    }

    // A rocket can only steer, thrust and drop boosters.
    if is_rocket {
        game.close_choosers();
        if (actions.take(Action::Menu) | actions.take(Action::Split))
            && let Ok((_, mut p, body, _)) = pieces.get_mut(leader)
        {
            jettison(
                &mut commands,
                &mut game,
                &mut sfx,
                &mut fx,
                &mut rng,
                &mut p,
                &body,
            );
        }
        return;
    }

    // Jumping on a launch pad as ten starts the countdown.
    let jumping = pieces
        .get(leader)
        .map(|(_, _, _, i)| i.jump_pressed)
        .unwrap_or(false);
    if jumping
        && let Ok((_, mut p, body, _)) = pieces.get_mut(leader)
        && try_launch(
            &mut commands,
            &mut game,
            &mut sfx,
            leader,
            &mut p,
            &body,
            &pads,
        )
        && let Ok((_, _, _, mut intent)) = pieces.get_mut(leader)
    {
        intent.jump_pressed = false;
        return;
    }

    let value = pieces.get(leader).map(|(_, p, ..)| p.value).unwrap_or(1);
    let count = pieces.iter().count();

    // Choosing how many blocks to split off.
    if let Some(k) = game.split_select {
        let mut k = k.clamp(1, value.saturating_sub(1).max(1));
        if actions.take(Action::Left) {
            k = (k - 1).max(1);
        }
        if actions.take(Action::Right) {
            k = (k + 1).min(value - 1);
        }
        if actions.take(Action::Cancel)
            | actions.take(Action::Menu)
            | actions.take(Action::Switch)
            | actions.take(Action::Sleep)
        {
            game.split_select = None;
        } else if actions.take(Action::Split) || actions.take(Action::Jump) {
            game.split_select = None;
            split(&mut commands, &mut game, leader, k, &mut pieces);
            let split_ok = matches!((before, after(&pieces)), (Some(b), Some(a)) if a.0 < b.0);
            sfx.play(if split_ok { Sound::Split } else { Sound::Nope });
            if split_ok {
                fx.say(top(&pieces), crate::numbers::split(value - k, k));
            } else {
                game.toast(format!(
                    "There's no room here to split {value} into {} + {k}.",
                    value - k
                ));
            }
        } else {
            game.split_select = Some(k);
        }
        return;
    }

    // Choosing a shape: < > to pick, Shape or Jump to take it.
    if let Some(sel) = game.shape_select {
        let all = shape::shapes_for(value);
        let mut i = all.iter().position(|s| *s == sel).unwrap_or(0);
        if actions.take(Action::Left) {
            i = i.saturating_sub(1);
        }
        if actions.take(Action::Right) {
            i = (i + 1).min(all.len().saturating_sub(1));
        }
        if all.len() < 2
            || actions.take(Action::Cancel)
                | actions.take(Action::Menu)
                | actions.take(Action::Switch)
                | actions.take(Action::Sleep)
        {
            game.shape_select = None;
        } else if actions.take(Action::Reshape) || actions.take(Action::Jump) {
            game.shape_select = None;
            let want = all[i];
            if before.is_some_and(|b| b.1 == want) {
                // Already that shape.
            } else if set_shape(&game, leader, &mut pieces, want, &danger) {
                sfx.play(Sound::Reshape);
                fx.say(top(&pieces), crate::numbers::times(want.cols, want.rows));
            } else {
                refuse(
                    &mut game,
                    &mut sfx,
                    leader,
                    &mut pieces,
                    &format!(
                        "There's no safe room here to be {} x {}.",
                        want.cols, want.rows
                    ),
                );
            }
        } else {
            game.shape_select = Some(all[i]);
        }
        return;
    }

    // The actions menu: < > to pick, Jump to do it, Menu or Cancel to close.
    // A shortcut key (R, S, M, Z) closes it and does its own thing.
    if let Some(i) = game.action_menu {
        let items = menu_items(value, count);
        let shortcut = MenuItem::ALL.iter().any(|m| actions.is_pressed(m.action()));
        let mut i = i.min(items.len().saturating_sub(1));
        if actions.take(Action::Left) {
            i = i.saturating_sub(1);
        }
        if actions.take(Action::Right) {
            i = (i + 1).min(items.len().saturating_sub(1));
        }
        if items.is_empty() || actions.take(Action::Cancel) | actions.take(Action::Menu) {
            game.action_menu = None;
            return;
        }
        if actions.take(Action::Jump) {
            game.action_menu = None;
            actions.press(items[i].action());
        } else if shortcut || actions.is_pressed(Action::Switch) {
            game.action_menu = None;
        } else {
            game.action_menu = Some(i);
            return;
        }
    } else if actions.take(Action::Menu) {
        if menu_items(value, count).is_empty() {
            refuse(
                &mut game,
                &mut sfx,
                leader,
                &mut pieces,
                "Collect more blocks, then you can change shape and split!",
            );
        } else {
            game.action_menu = Some(0);
            sfx.play(Sound::Beep);
        }
    }

    // On a ray your shape is set by the ray.
    let riding = pieces
        .get(leader)
        .map(|(_, p, ..)| p.riding.is_some())
        .unwrap_or(false);
    if riding {
        for a in [Action::Reshape, Action::Split, Action::Merge] {
            if actions.take(a) {
                refuse(
                    &mut game,
                    &mut sfx,
                    leader,
                    &mut pieces,
                    "The ray holds your shape. Get off first!",
                );
            }
        }
    }

    if actions.take(Action::Reshape) {
        if value < 2 {
            refuse(
                &mut game,
                &mut sfx,
                leader,
                &mut pieces,
                "1 is one block: it only has one shape.",
            );
        } else if let Ok((_, p, body, _)) = pieces.get(leader) {
            // Open the shape chooser on the next shape that fits here.
            game.shape_select = next_fitting_shape(&game, p.shape, body.rect, &danger);
            sfx.play(Sound::Beep);
        }
    }
    if actions.take(Action::Split) {
        if value >= 2 {
            game.split_select = Some(value / 2);
        } else {
            refuse(
                &mut game,
                &mut sfx,
                leader,
                &mut pieces,
                "1 can't split. Collect more blocks!",
            );
        }
    }
    if actions.take(Action::Merge) {
        let refusal = merge(&mut commands, &game, leader, &mut pieces);
        let grew = matches!((before, after(&pieces)), (Some(b), Some(a)) if a.0 > b.0);
        sfx.play(if grew { Sound::Merge } else { Sound::Nope });
        if let (true, Some(b), Some(a)) = (grew, before, after(&pieces)) {
            fx.say(top(&pieces), crate::numbers::plus(b.0, a.0 - b.0));
        }
        if let Some(why) = refusal {
            game.toast(why);
        }
    }
    let alone = "There's only one of you. Split first!";
    if actions.take(Action::Switch) {
        if switch_to_next(&mut commands, &mut trail, leader, &mut pieces, false) {
            sfx.play(Sound::Beep);
        } else {
            refuse(&mut game, &mut sfx, leader, &mut pieces, alone);
        }
    }
    if actions.take(Action::Sleep) {
        if switch_to_next(&mut commands, &mut trail, leader, &mut pieces, true) {
            fx.say(top(&pieces), "Zzz");
            sfx.play(Sound::Beep);
        } else {
            refuse(&mut game, &mut sfx, leader, &mut pieces, alone);
        }
    }
}

/// Say no to the leader (see `Game::refuse`).
fn refuse(game: &mut Game, sfx: &mut Sfx, leader: Entity, pieces: &mut PieceQuery, why: &str) {
    if let Ok((_, mut p, ..)) = pieces.get_mut(leader) {
        game.refuse(sfx, &mut p, why);
    }
}

/// Something in the actions menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuItem {
    Reshape,
    Split,
    Join,
    Sleep,
}

impl MenuItem {
    pub const ALL: [MenuItem; 4] = [Self::Reshape, Self::Split, Self::Join, Self::Sleep];

    pub fn action(self) -> Action {
        match self {
            Self::Reshape => Action::Reshape,
            Self::Split => Action::Split,
            Self::Join => Action::Merge,
            Self::Sleep => Action::Sleep,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Reshape => "Shape",
            Self::Split => "Split",
            Self::Join => "Join",
            Self::Sleep => "Sleep",
        }
    }
}

/// What the actions menu offers a leader worth `value`, with `count` pieces
/// in all: changing shape and splitting need 2 or more, and joining and
/// sleeping need someone else.
pub fn menu_items(value: u32, count: usize) -> Vec<MenuItem> {
    MenuItem::ALL
        .into_iter()
        .filter(|m| match m {
            MenuItem::Reshape | MenuItem::Split => value >= 2,
            MenuItem::Join | MenuItem::Sleep => count >= 2,
        })
        .collect()
}

/// How near another piece must be to join it: half a tile, so a follower
/// walking right behind you counts.
pub const JOIN_REACH: f32 = TILE * 0.5;

/// Whether `item` would work for the leader right now, so the menu and
/// toolbar can fade the ones that won't. Nothing changes shape on a ray,
/// and joining needs another piece within `JOIN_REACH` (`touching`).
pub fn item_ready(item: MenuItem, riding: bool, touching: bool) -> bool {
    match item {
        MenuItem::Reshape | MenuItem::Split => !riding,
        MenuItem::Join => !riding && touching,
        MenuItem::Sleep => true,
    }
}

type PieceQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Piece,
        &'static mut Body,
        &'static mut Intent,
    ),
>;

/// Where a piece at `rect` can become `s`, or `None` if there's no room.
/// It stays put if it can: first its bottom-left block stays where it is
/// (so it grows or shrinks to the right), then its right edge. Otherwise it
/// budges sideways a little. It never lands anywhere that would hurt it:
/// lava, spikes, or near a fireball in `danger` (centre, radius).
pub fn reshape_rect(game: &Game, rect: Aabb, s: Shape, danger: &[(Vec2, f32)]) -> Option<Aabb> {
    const BUDGES: [f32; 9] = [0.0, -0.5, 0.5, -1.0, 1.0, -1.5, 1.5, -2.0, 2.0];
    let size = shape_size(s);
    let keep_left = Aabb::new(rect.min, size);
    let keep_right = Aabb::new(Vec2::new(rect.max.x - size.x, rect.min.y), size);
    let centre = bottom_center(&rect);
    [keep_left, keep_right]
        .into_iter()
        .chain(
            BUDGES
                .iter()
                .map(|n| rect_at(centre + Vec2::new(n * TILE, 0.0), s)),
        )
        .find(|r| fits(&game.level.grid, *r, &game.gate_solids) && safe(game, *r, danger))
}

/// Nothing here would hurt a piece at `r` (with the same slack as
/// `hazards::hazard_damage`, plus half a tile round fireballs, which move).
fn safe(game: &Game, r: Aabb, danger: &[(Vec2, f32)]) -> bool {
    let hit = r.shrunk(3.0);
    !game.level.grid.tiles_in(hit).any(|(_, _, t)| t.is_hazard())
        && !danger
            .iter()
            .any(|&(c, radius)| hit.overlaps_circle(c, radius + TILE / 2.0))
}

/// The next shape after `current` in the reshape cycle that has room here,
/// or just the next one if none does.
fn next_fitting_shape(
    game: &Game,
    current: Shape,
    rect: Aabb,
    danger: &[(Vec2, f32)],
) -> Option<Shape> {
    let mut s = current;
    while let Some(next) = shape::next_shape(s) {
        if next == current {
            break;
        }
        if reshape_rect(game, rect, next, danger).is_some() {
            return Some(next);
        }
        s = next;
    }
    shape::next_shape(current)
}

/// Make the leader `want`, if there's a safe place for it. Returns whether
/// it changed.
fn set_shape(
    game: &Game,
    leader: Entity,
    pieces: &mut PieceQuery,
    want: Shape,
    danger: &[(Vec2, f32)],
) -> bool {
    let Ok((_, mut piece, mut body, _)) = pieces.get_mut(leader) else {
        return false;
    };
    match reshape_rect(game, body.rect, want, danger) {
        Some(rect) => {
            piece.shape = want;
            body.rect = rect;
            true
        }
        None => false,
    }
}

/// Peel `k` blocks off the leader into a new piece beside it.
fn split(
    commands: &mut Commands,
    game: &mut Game,
    leader: Entity,
    k: u32,
    pieces: &mut PieceQuery,
) {
    let Ok((_, mut piece, mut body, _)) = pieces.get_mut(leader) else {
        return;
    };
    if k == 0 || k >= piece.value {
        return;
    }
    let Some(plan) = plan_split(game, &piece, body.rect, k) else {
        piece.wobble = 0.3;
        return;
    };
    piece.value -= k;
    piece.shape = plan.leader_shape;
    body.rect = plan.leader_rect;
    let facing = piece.facing;
    let order = game.take_order();
    spawn_piece(
        commands,
        k,
        plan.new_shape,
        plan.new_rect,
        order,
        false,
        facing,
    );
}

/// Where the two pieces of a split would go.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SplitPlan {
    pub leader_shape: Shape,
    pub leader_rect: Aabb,
    pub new_shape: Shape,
    pub new_rect: Aabb,
}

/// Work out a split of `k` blocks off `piece` (at `rect`) without doing it.
/// Used both to split and to preview the result while choosing.
pub fn plan_split(game: &Game, piece: &Piece, rect: Aabb, k: u32) -> Option<SplitPlan> {
    if k == 0 || k >= piece.value {
        return None;
    }
    let grid = &game.level.grid;
    let solids = &game.gate_solids;
    let remaining = piece.value - k;
    let (leader_shape, leader_rect) = first_fit(
        grid,
        bottom_center(&rect),
        &shape::resize_candidates(piece.shape, remaining),
        solids,
    )?;

    // Put the new piece behind the leader, else in front, else on top,
    // preferring spots with something to stand on (not over a pit).
    let behind = -piece.facing.signum();
    let leader_top = [Solid {
        rect: leader_rect,
        one_way: true,
    }];
    let supported = |r: &Aabb| {
        let mut probe = *r;
        let mut extra = solids.clone();
        extra.extend_from_slice(&leader_top);
        move_and_collide(grid, &mut probe, Vec2::new(0.0, -2.0), &extra).hit_down
    };
    let mut options: Vec<(Shape, Aabb)> = Vec::new();
    for s in shape::fresh_candidates(k) {
        let size = shape_size(s);
        let side_x = |dir: f32| {
            if dir < 0.0 {
                leader_rect.min.x - size.x / 2.0
            } else {
                leader_rect.max.x + size.x / 2.0
            }
        };
        for anchor in [
            Vec2::new(side_x(behind), leader_rect.min.y),
            Vec2::new(side_x(-behind), leader_rect.min.y),
            Vec2::new(leader_rect.center().x, leader_rect.max.y),
        ] {
            let r = rect_at(anchor, s);
            if fits(grid, r, solids) {
                options.push((s, r));
            }
        }
    }
    let (new_shape, new_rect) = options
        .iter()
        .find(|(_, r)| supported(r))
        .or(options.first())
        .copied()?;
    Some(SplitPlan {
        leader_shape,
        leader_rect,
        new_shape,
        new_rect,
    })
}

/// Join the leader with the nearest piece touching it, or say why not.
fn merge(
    commands: &mut Commands,
    game: &Game,
    leader: Entity,
    pieces: &mut PieceQuery,
) -> Option<&'static str> {
    let Ok((_, _, lbody, _)) = pieces.get(leader) else {
        return None;
    };
    let lrect = lbody.rect;
    let other = pieces
        .iter()
        .filter(|(e, _, b, _)| *e != leader && b.rect.near(&lrect, JOIN_REACH))
        .min_by(|a, b| {
            let da = a.2.rect.center().distance(lrect.center());
            let db = b.2.rect.center().distance(lrect.center());
            da.total_cmp(&db)
        })
        .map(|(e, p, ..)| (e, p.value));
    let Ok((_, mut piece, mut body, _)) = pieces.get_mut(leader) else {
        return None;
    };
    let Some((other, other_value)) = other else {
        piece.wobble = 0.3;
        return Some("To join, stand right next to another piece.");
    };
    let total = piece.value + other_value;
    let candidates = shape::resize_candidates(piece.shape, total);
    match first_fit(
        &game.level.grid,
        bottom_center(&body.rect),
        &candidates,
        &game.gate_solids,
    ) {
        Some((s, rect)) => {
            piece.value = total;
            piece.shape = s;
            body.rect = rect;
            commands.entity(other).despawn();
            None
        }
        None => {
            piece.wobble = 0.3;
            Some("There's no room here to join up.")
        }
    }
}

/// Hand control to the next piece in the chain. With `park`, the current
/// leader falls asleep where it is instead of following. False if there's
/// nobody to hand over to.
fn switch_to_next(
    commands: &mut Commands,
    trail: &mut Trail,
    leader: Entity,
    pieces: &mut PieceQuery,
    park: bool,
) -> bool {
    let mut order: Vec<(Entity, u32, bool)> = pieces
        .iter()
        .map(|(e, p, ..)| (e, p.order, p.parked))
        .collect();
    order.sort_by_key(|o| o.1);
    let Some(i) = order.iter().position(|o| o.0 == leader) else {
        return false;
    };
    if order.len() < 2 {
        return false;
    }
    // When parking, prefer a piece that isn't parked itself.
    let rotated = order.iter().cycle().skip(i + 1).take(order.len() - 1);
    let next = if park {
        rotated
            .clone()
            .find(|o| !o.2)
            .or_else(|| rotated.clone().next())
    } else {
        rotated.clone().next()
    };
    let Some(&(next, ..)) = next else {
        return false;
    };

    if let Ok((_, mut p, _, mut intent)) = pieces.get_mut(leader) {
        p.parked = park;
        p.ray_pass = None;
        *intent = Intent::default();
    }
    if let Ok((_, mut p, body, _)) = pieces.get_mut(next) {
        p.parked = false;
        p.ray_pass = None;
        trail.reset(bottom_center(&body.rect));
    }
    commands.entity(leader).remove::<Leader>();
    commands.entity(next).insert(Leader);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_offers_what_you_can_do() {
        assert!(menu_items(1, 1).is_empty());
        assert_eq!(menu_items(3, 1), vec![MenuItem::Reshape, MenuItem::Split]);
        assert_eq!(menu_items(1, 2), vec![MenuItem::Join, MenuItem::Sleep]);
        assert_eq!(menu_items(4, 3), MenuItem::ALL.to_vec());
    }
}
