//! Draws everything from `Game` and `Session`. One mesh has what changes when
//! the player does something (the land, the word, the ink, the menu), and one
//! has what moves all the time.

use bevy::camera::ScalingMode;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use bevy::sprite_render::AlphaMode2d;
use kit::paint::v;
use kit::theme::GOLD;

use crate::brush::{Brush, Place};
use crate::game::{Game, Phase, WORLD, What};
use crate::letters::{Style, layout};
use crate::levels::Kind;
use crate::pictures::{face, picture};
use crate::session::{
    AGAIN, GO, HOME, LEAVE, NEXT, Round, STYLE, Session, TAB, style_at, tab_at, tile,
};

pub const SKY: Color = Color::srgb(0.749, 0.902, 0.98);
const HILLS: Color = Color::srgb(0.87, 0.95, 0.99);
const GRASS: Color = Color::srgb(0.42, 0.76, 0.36);
const EARTH: Color = Color::srgb(0.8, 0.62, 0.44);
const DEEP: Color = Color::srgb(0.72, 0.53, 0.36);
const INK: Color = Color::srgb(0.16, 0.14, 0.42);
const GUIDE: Color = Color::srgb(0.99, 0.99, 0.97);
/// Words still to come.
const LATER: Color = Color::srgb(0.72, 0.72, 0.8);
const GHOST: Color = Color::srgba(0.16, 0.14, 0.42, 0.14);
const BERRY: Color = Color::srgb(0.93, 0.25, 0.4);
const BUTTON: Color = Color::srgb(0.2, 0.55, 0.9);
const GREEN: Color = Color::srgb(0.24, 0.71, 0.29);
const RIDER: Color = Color::srgb(1.0, 0.62, 0.15);
const FAR: f32 = 4000.0;

#[derive(Component)]
pub struct Still;
#[derive(Component)]
pub struct Moving;
#[derive(Component)]
pub struct Leave;

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn((
        Camera2d,
        // The whole world always shows, whatever the window's shape.
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: WORLD.x,
                min_height: WORLD.y,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_translation((WORLD / 2.0).extend(0.0)),
    ));
    let material = materials.add(ColorMaterial {
        alpha_mode: AlphaMode2d::Blend,
        ..default()
    });
    let mut layer = |z: f32| {
        let mut b = Brush::default();
        b.disc(Vec2::ZERO, 1.0, SKY);
        (
            Mesh2d(meshes.add(b.mesh())),
            MeshMaterial2d(material.clone()),
            Transform::from_xyz(0.0, 0.0, z),
            NoFrustumCulling,
        )
    };
    commands.spawn((Still, layer(0.0)));
    commands.spawn((Moving, layer(1.0)));
    commands.spawn((
        Leave,
        Sprite {
            image: images.add(kit::site::button_picture()),
            custom_size: Some(Vec2::splat(LEAVE.1 * 2.0)),
            ..default()
        },
        Transform::from_translation(LEAVE.0.extend(5.0)),
        Visibility::Hidden,
    ));
}

pub fn draw_still(
    session: Res<Session>,
    game: Res<Game>,
    layer: Single<&Mesh2d, With<Still>>,
    mut leave: Single<&mut Visibility, With<Leave>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shown: Local<Option<(bool, Kind, Style, u32, bool)>>,
) {
    let now = (
        session.menu,
        session.kind,
        session.style,
        game.version,
        game.phase == Phase::Complete,
    );
    if *shown == Some(now) {
        return;
    }
    *shown = Some(now);
    let mut b = Brush::default();
    if session.menu {
        menu(&mut b, &session);
    } else {
        land(&mut b, &game);
        written(&mut b, &game);
    }
    **leave = if session.menu && session.can_leave {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let _ = meshes.insert(&layer.0, b.mesh());
}

/// Tall letters reach up into the sky, small ones stand on the grass, and
/// tails go down in the earth.
fn land(b: &mut Brush, game: &Game) {
    let x = WORLD.x / 2.0;
    let band = |b: &mut Brush, top: f32, bottom: f32, color| {
        b.rect(v(x, (top + bottom) / 2.0), v(FAR, top - bottom), color);
    };
    band(b, FAR, -FAR, SKY);
    for (x, y, s) in [
        (210.0, 590.0, 1.0),
        (760.0, 560.0, 1.2),
        (-120.0, 480.0, 1.3),
        (1090.0, 610.0, 1.0),
    ] {
        for (dx, dy, r) in [(-34.0, 0.0, 20.0), (0.0, 9.0, 29.0), (34.0, 0.0, 21.0)] {
            b.disc(
                v(x + dx * s, y + dy * s),
                r * s,
                Color::srgb(0.9, 0.97, 1.0),
            );
        }
    }
    let Some(rows) = &game.finale else {
        let (ground, u) = (game.origin.y, game.unit);
        band(b, ground + u, ground, HILLS);
        // The top of small letters.
        let mut dash = -600.0;
        while dash < 1600.0 {
            b.rect(
                v(dash, ground + u),
                v(16.0, 3.0),
                Color::srgb(0.55, 0.76, 0.9),
            );
            dash += 32.0;
        }
        band(b, ground, ground - u * 1.15, EARTH);
        band(b, ground - u * 1.15, -FAR, DEEP);
        band(b, ground + 3.0, ground - 11.0, GRASS);
        return;
    };
    for &row in rows {
        band(b, row - 8.0, row - 18.0, GRASS);
    }
}

fn ink_width(game: &Game) -> f32 {
    (game.unit * 0.14).clamp(7.0, 18.0)
}

fn written(b: &mut Brush, game: &Game) {
    let width = ink_width(game);
    if game.finale.is_none() {
        b.word(&game.shape, width * 2.3, Style::Print, GUIDE);
        for line in &game.ghost {
            b.line(line, width * 0.6, GHOST);
        }
    }
    for line in &game.lines {
        let soft = crate::ride::soften(&line.points);
        b.ink(&soft, width, game.style, INK);
    }
    // What's being written, with the word it has got to underlined.
    if game.words().len() > 1 && game.finale.is_none() {
        let shapes: Vec<_> = game.words().iter().map(|w| layout(w, game.style)).collect();
        let size = 15.0;
        let gap = 1.0;
        let all: f32 = shapes.iter().map(|s| s.width + gap).sum::<f32>() - gap;
        let mut at = v(480.0 - all * size / 2.0, 662.0);
        b.card(
            v(480.0, 670.0),
            v(all * size + 50.0, 70.0),
            20.0,
            Color::WHITE,
        );
        for (i, s) in shapes.iter().enumerate() {
            let color = if i <= game.word { INK } else { LATER };
            if i == game.word {
                let middle = at + v(s.width * size / 2.0, -18.0);
                b.card(middle, v(s.width * size + 8.0, 5.0), 2.4, GOLD);
            }
            b.word(&s.placed(at, size), 3.2, game.style, color);
            at.x += (s.width + gap) * size;
        }
    }
}

fn tile_back(b: &mut Brush, at: Vec2, size: Vec2, edge: Color) {
    b.card(
        at - v(0.0, 5.0),
        size + 8.0,
        24.0,
        Color::srgba(0.1, 0.1, 0.3, 0.12),
    );
    b.card(at, size + 8.0, 24.0, edge);
    b.card(at, size, 20.0, Color::WHITE);
}

/// A word, fitted in a box.
fn fitted(b: &mut Brush, text: &str, style: Style, at: Vec2, room: Vec2) {
    let words: Vec<_> = text.split(' ').map(|w| layout(w, style)).collect();
    let all: f32 = words.iter().map(|s| s.width + 0.9).sum::<f32>() - 0.9;
    let low = words
        .iter()
        .flat_map(|s| s.points())
        .map(|p| p.y)
        .fold(0.0, f32::min);
    let high = words
        .iter()
        .flat_map(|s| s.points())
        .map(|p| p.y)
        .fold(1.0, f32::max);
    let unit = (room.x / all.max(0.1))
        .min(room.y / (high - low))
        .min(room.y / 1.9);
    let mut from = at - v(all, high + low) * unit / 2.0;
    for s in words {
        b.word(&s.placed(from, unit), (unit * 0.15).max(2.6), style, INK);
        from.x += (s.width + 0.9) * unit;
    }
}

fn menu(b: &mut Brush, session: &Session) {
    b.rect(WORLD / 2.0, Vec2::splat(FAR), SKY);
    b.rect(v(480.0, 20.0 - FAR / 2.0), v(FAR, FAR), GRASS);
    let edge = |on: bool| if on { GOLD } else { Color::WHITE };
    for (i, text) in ["a", "cat", "I am."].into_iter().enumerate() {
        tile_back(b, tab_at(i), TAB, edge(session.kind == Kind::ALL[i]));
        fitted(b, text, session.style, tab_at(i), TAB - v(34.0, 36.0));
    }
    for (i, style) in Style::ALL.into_iter().enumerate() {
        tile_back(b, style_at(i), STYLE, edge(session.style == style));
        fitted(b, "ab", style, style_at(i), STYLE - v(24.0, 30.0));
    }
    for (i, level) in session.levels().iter().enumerate() {
        let (at, size) = tile(session.kind, i);
        tile_back(b, at, size, edge(session.is_done(i)));
        if level.picture.is_empty() {
            fitted(b, level.text, session.style, at, size - 36.0);
        } else {
            b.place = Place {
                at: at + v(0.0, 24.0),
                scale: Vec2::splat(0.72),
                turn: 0.0,
            };
            picture(b, level.picture, 1.0);
            b.place = Place::default();
            fitted(
                b,
                level.text,
                session.style,
                at - v(0.0, 42.0),
                v(size.x - 34.0, 46.0),
            );
        }
        if session.is_done(i) {
            let c = at + size / 2.0 - 10.0;
            b.disc(c, 17.0, GREEN);
            b.line(
                &[c + v(-8.0, 0.0), c + v(-2.0, -7.0), c + v(9.0, 7.0)],
                5.0,
                Color::WHITE,
            );
        }
    }
}

pub fn draw_moving(
    time: Res<Time>,
    session: Res<Session>,
    game: Res<Game>,
    layer: Single<&Mesh2d, With<Moving>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let t = time.elapsed_secs();
    let mut b = Brush::default();
    // Something must always be drawn.
    b.disc(v(0.0, -FAR), 1.0, SKY);
    if session.menu {
        // The next one to do has a beating edge.
        if let Some(i) = session.next_up() {
            let (at, size) = tile(session.kind, i);
            let wide = 6.0 + 2.5 * (t * 5.0).sin();
            b.card_outline(at, size + 6.0, 22.0, wide, GREEN);
        }
    } else {
        alive(&mut b, &game, &session, t);
        treats(&mut b, &game, t);
        rider(&mut b, &game, t);
        buttons(&mut b, &game, t);
    }
    let _ = meshes.insert(&layer.0, b.mesh());
}

/// The picture of the word: small and waiting, then dancing once it's done.
fn alive(b: &mut Brush, game: &Game, session: &Session, t: f32) {
    let name = session.level().picture;
    let done = game.phase == Phase::Complete;
    if name.is_empty() || (game.words().len() > 1 && !done) {
        return;
    }
    let hop = if done { (t * 5.0).sin().abs() } else { 0.0 };
    b.place = if done {
        Place {
            at: v(480.0, 622.0 + 30.0 * hop),
            scale: v(1.25 - 0.1 * hop, 1.15 + 0.15 * hop),
            turn: 0.12 * (t * 5.0).cos(),
        }
    } else {
        Place {
            at: v(480.0, 642.0),
            scale: Vec2::splat(1.15),
            turn: 0.0,
        }
    };
    picture(b, name, if done { t } else { 1.0 });
    b.place = Place::default();
}

fn treats(b: &mut Brush, game: &Game, t: f32) {
    let size = (game.unit * 0.085).clamp(6.5, 12.0);
    for (i, treat) in game.treats.iter().enumerate().filter(|(_, t)| !t.eaten) {
        let bob = (t * 4.0 + i as f32 * 0.7).sin();
        match treat.what {
            What::Berry(_) => {
                let r = size * if treat.inked { 1.25 + 0.1 * bob } else { 1.0 };
                if treat.inked {
                    b.disc(treat.at, r + 4.0, GOLD);
                }
                b.disc(treat.at, r, BERRY);
                b.disc(treat.at + v(-0.3, 0.35) * r, r * 0.28, Color::WHITE);
            }
            What::Balloon => {
                let at = treat.at + v(0.0, if treat.inked { 4.0 * bob } else { 0.0 });
                let r = size * 1.7;
                if treat.inked {
                    b.disc(at, r + 4.0, GOLD);
                }
                b.oval(at, v(r, r * 1.15), BUTTON);
                b.disc(at + v(-0.35, 0.4) * r, r * 0.24, Color::WHITE);
            }
            What::Plank(from, to) => {
                let wood = if treat.inked {
                    GOLD
                } else {
                    Color::srgb(0.72, 0.5, 0.3)
                };
                let width = size * if treat.inked { 0.6 } else { 1.0 };
                b.line(&[from, to], width, wood);
                for end in [from, to] {
                    b.disc(end, size * 0.95, wood);
                    b.disc(end, size * 0.4, Color::WHITE);
                }
            }
        }
    }
    if let Some(at) = game.hint() {
        for k in 0..3 {
            let r = size * (1.9 - 0.5 * k as f32) * (1.0 + 0.1 * (t * 9.0).sin());
            b.disc(at, r, GOLD.with_alpha(0.3 + 0.3 * k as f32));
        }
    }
}

fn rider(b: &mut Brush, game: &Game, t: f32) {
    let r = (game.unit * 0.19).clamp(12.0, 26.0);
    let (at, spin, stretch) = match &game.ride {
        Some(ride) => {
            // The rainbow: longer the further it goes without a stop.
            let trail = &ride.trail;
            for (i, pair) in trail.windows(2).enumerate() {
                let (from, streak) = pair[0];
                let to = pair[1].0;
                if streak <= 0.0 || from.distance(to) > r * 3.0 {
                    continue;
                }
                let fresh = i as f32 / trail.len() as f32;
                let long = (streak / 6.0).min(1.0);
                let color = Color::hsla((streak * 50.0) % 360.0, 0.9, 0.62, 0.9 * fresh);
                let wide = r * (0.9 + 1.1 * long) * fresh;
                b.line(&[from, to], wide, color);
            }
            (ride.at, ride.spin, ride.stretch)
        }
        None => (game.home, 0.0, 1.0 + 0.04 * (t * 4.0).sin()),
    };
    let shake = (game.no * 26.0).sin() * game.no * r * 0.5;
    let cheer = match game.phase {
        Phase::After(true, _) | Phase::Complete => (t * 9.0).sin().abs() * r * 0.8,
        _ => 0.0,
    };
    // While waiting, show where to begin.
    if game.phase == Phase::Draw && game.lines.is_empty() {
        let ring = (t * 0.8).fract();
        let wide = r * (1.3 + 1.4 * ring);
        let edge: Vec<Vec2> = (0..=32)
            .map(|i| game.home + Vec2::from_angle(i as f32 / 32.0 * std::f32::consts::TAU) * wide)
            .collect();
        b.line(&edge, 5.0, GREEN.with_alpha(1.0 - ring));
    }
    b.place = Place {
        at: at + v(shake, cheer),
        scale: v(2.0 - stretch.clamp(0.5, 1.5), stretch) * r,
        turn: spin,
    };
    for side in [-1.0, 1.0] {
        b.line(&[v(side * 0.3, 0.8), v(side * 0.55, 1.35)], 0.14, INK);
        b.disc(v(side * 0.55, 1.4), 0.19, BERRY);
    }
    b.disc(Vec2::ZERO, 1.12, INK);
    b.disc(Vec2::ZERO, 0.98, RIDER);
    face(b, Vec2::ZERO, 1.0, t);
    b.place = Place::default();
}

fn button(b: &mut Brush, (at, r): Round, color: Color, scale: f32) {
    b.disc(at, r * scale, Color::WHITE);
    b.disc(at, (r - 5.0) * scale, color);
}

fn arrow(b: &mut Brush, at: Vec2, size: f32) {
    let points = [v(-0.3, 0.5), v(-0.3, -0.5), v(0.55, 0.0)];
    b.poly(&points.map(|p| at + p * size), Color::WHITE);
}

fn buttons(b: &mut Brush, game: &Game, t: f32) {
    let beat = (t * 6.0).sin();
    button(b, HOME, BUTTON, 1.0);
    for (x, y) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        b.card(
            HOME.0 + v(x, y) * 11.0,
            Vec2::splat(17.0),
            4.0,
            Color::WHITE,
        );
    }
    button(b, AGAIN, BUTTON, 1.0);
    let round: Vec<Vec2> = (0..=20)
        .map(|i| AGAIN.0 + Vec2::from_angle(2.6 - 4.6 * i as f32 / 20.0) * 19.0)
        .collect();
    b.line(&round, 7.0, Color::WHITE);
    let (end, way) = (round[20], (round[20] - round[19]).normalize());
    let side = way.perp() * 13.0;
    b.poly(&[end + way * 17.0, end + side, end - side], Color::WHITE);

    if game.phase == Phase::Complete {
        button(b, NEXT, GREEN, 1.0 + 0.05 * beat);
        arrow(b, NEXT.0, NEXT.1);
    } else if game.can_go() {
        button(b, GO, GREEN, 1.0);
        arrow(b, GO.0, GO.1);
    }
    // The ink bottle.
    if game.finale.is_none() {
        let (at, size) = (v(42.0, 84.0), v(44.0, 84.0));
        b.card(at + v(0.0, 48.0), v(24.0, 18.0), 4.0, INK);
        b.card(at, size + 8.0, 12.0, INK);
        b.card(at, size, 9.0, Color::WHITE);
        let full = size.y * game.ink_left();
        if full > 18.0 {
            b.card(
                at - v(0.0, (size.y - full) / 2.0),
                v(size.x, full),
                9.0,
                BUTTON,
            );
        }
    }
}
