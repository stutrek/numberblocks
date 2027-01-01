//! Puts up the pictures (`pictures.rs`), and moves them to match the `Game`.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use kit::paint::v;
use kit::rng::XorShift;
use kit::theme::GOLD;

use crate::dino::Trick;
use crate::fossils;
use crate::game::{CRITTER_R, Game, Phase};
use crate::ground::{GroundMaterial, byte_image, grid_image, update_image};
use crate::level::{self, BOULDER_R, LEVELS};
use crate::pictures::*;
use crate::sand::WORLD;
use crate::session::{
    AGAIN, BACK, HOME, LEAVE, NEXT, ON, PAGES, RESTART, Session, TILE, page_of, tile_at,
};
use crate::water::Water;
use crate::worm::Worm;

/// The blob opens its mouth for a critter this near, and the critter cheers.
const NEAR: f32 = 110.0;

/// In front of everything else.
const MENU_Z: f32 = 40.0;

/// The blob and the bubbles wobble by flipping through pictures of a soft,
/// uneven outline, painted at startup. The last leads back to the first.
const WOBBLES: usize = 32;
const WOBBLES_PER_SECOND: f32 = 14.0;

/// Pictures to flip through, starting part way in.
#[derive(Component, Clone)]
pub struct Wobble(Vec<Handle<Image>>, usize);

/// Things that spring back after something happens: 1 just after, down to 0.
#[derive(Resource, Default)]
pub struct Mood {
    pub chomp: f32,
    pub rock: f32,
    pub boing: f32,
    pub clay: f32,
    pub toss: f32,
    /// Which dinosaur rattled, and how much it still does.
    pub rattle: Option<(usize, f32)>,
    /// How far the blob has turned.
    roll: f32,
}

#[derive(Component)]
pub struct SandPicture(Handle<Image>);
#[derive(Component)]
pub struct WaterPicture(Handle<Image>);
#[derive(Component)]
pub struct Clay(usize);
/// A ring of a worm: which worm, and how far back.
#[derive(Component)]
pub struct WormPart(usize, usize);
#[derive(Component)]
pub struct WormFace {
    of: usize,
    awake: bool,
}
/// A dot where a worm will go, and how far along its path.
#[derive(Component)]
pub struct Trail(usize, f32);
#[derive(Component)]
pub struct DinoPicture {
    of: usize,
    awake: bool,
}
/// The bubble a sleeping dinosaur snores.
#[derive(Component)]
pub struct DinoSnore(usize);
#[derive(Component)]
pub struct Rock;
#[derive(Component)]
pub struct Blob;
/// The blob's skin, which turns as it rolls. Its face stays upright.
#[derive(Component)]
pub struct Skin;
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Face {
    Happy,
    /// Happy, mid-blink.
    Blink,
    /// Mouth wide open: a critter is near.
    Open,
    /// Puzzled: stuck.
    Hmm,
    /// Big enough to smash the cracked rock.
    Mighty,
}
#[derive(Component)]
pub struct Critter(usize);
#[derive(Component)]
pub struct CritterFace {
    of: usize,
    cheering: bool,
}
/// Whose pupil this is.
#[derive(Clone, Copy)]
pub enum Looker {
    /// Looks at the nearest critter.
    Blob,
    /// These look at the blob.
    Critter(usize),
    Boulder(usize),
}
/// A pupil that moves about in the white of an eye.
#[derive(Component)]
pub struct Pupil {
    of: Looker,
    /// Where it is when it looks straight ahead, and how far it can go.
    home: Vec2,
    reach: f32,
}

/// The balloon around a critter, or the blob.
#[derive(Component)]
pub struct Balloon(Option<usize>);
#[derive(Component)]
pub enum Button {
    Home,
    Restart,
    Again,
    Next,
}
/// Anything that belongs to one level, cleared away when it changes.
#[derive(Component)]
pub struct LevelPicture;
#[derive(Component)]
pub struct Cracked {
    i: usize,
    /// As it was last drawn.
    whole: bool,
}
/// The light in the gaps of a cracked rock the blob can smash.
#[derive(Component)]
pub struct Glow;
/// A bit of smashed rock, flying.
#[derive(Component)]
pub struct Debris {
    speed: Vec2,
    spin: f32,
    age: f32,
}
#[derive(Component)]
pub struct Spring;
/// A mushroom's face: for bouncing, or not.
#[derive(Component)]
pub struct SpringFace(bool);
#[derive(Component)]
pub struct Boulder(usize);
/// The part of a boulder that turns. Its face stays upright.
#[derive(Component)]
pub struct BoulderSkin(usize);
#[derive(Component)]
pub enum BoulderFace {
    Asleep(usize),
    Awake(usize),
}
/// The bubble that grows and shrinks with a boulder's snores.
#[derive(Component)]
pub struct Snore(usize);
#[derive(Component)]
pub struct Menu;
/// An arrow that turns the menu's page: on, or back.
#[derive(Component)]
pub struct Turn(bool);
/// A dot for each page of the menu.
#[derive(Component)]
pub struct Dot(usize);
#[derive(Component)]
pub struct Tile(usize);
#[derive(Component)]
pub struct Frame(usize);
#[derive(Component)]
pub struct Tick(usize);

/// Pictures that every level uses, painted once.
#[derive(Resource)]
pub struct Art {
    critter: (Wobble, Sprite),
    /// Calm, and cheering.
    critter_faces: [Sprite; 2],
    pupil: Handle<Image>,
    shards: [Handle<Image>; 3],
    /// Dozy, and bouncing.
    spring_faces: [Sprite; 2],
    balloon: Sprite,
    spring: Sprite,
    boulder: Sprite,
    asleep: Sprite,
    awake: Sprite,
    snore: Sprite,
    worm: Sprite,
    /// Asleep, and awake.
    worm_faces: [Sprite; 2],
    dot: Sprite,
}
/// The picture of what's buried in the level.
#[derive(Resource)]
pub struct Buried(Handle<Image>);
/// A rectangle the size of the world, to draw the ground on.
#[derive(Resource)]
pub struct WorldMesh(Handle<Mesh>);
/// A pair of pupils for eyes on a 128-pixel face, drawn `unit` units to a
/// pixel: where the eyes are, and how big their whites and pupils are.
fn pupils(
    image: &Handle<Image>,
    of: Looker,
    unit: f32,
    eyes: [Vec2; 2],
    white: f32,
    size: f32,
) -> [impl Bundle; 2] {
    eyes.map(|eye| {
        let home = Vec2::new(eye.x - 64.0, 64.0 - eye.y) * unit;
        (
            Pupil {
                of,
                home,
                reach: (white - size - 0.5) * unit,
            },
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::splat(size * 2.0 * unit)),
                ..default()
            },
            Transform::from_translation(home.extend(0.02)),
        )
    })
}

#[derive(Component)]
pub struct Hand;

pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut grounds: ResMut<Assets<GroundMaterial>>,
    game: Res<Game>,
    session: Res<Session>,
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

    let back = images.add(grid_image(&level::backdrop()));
    let sand = images.add(grid_image(&game.ground.sand));
    let empty = vec![0; (fossils::SIZE.x * fossils::SIZE.y) as usize];
    let buried = images.add(byte_image(fossils::SIZE, empty));
    commands.insert_resource(Buried(buried.clone()));
    let mut wobble = |paint: fn(f32) -> Image, size: f32| {
        let frames: Vec<_> = (0..WOBBLES)
            .map(|i| images.add(paint(i as f32 / WOBBLES as f32 * std::f32::consts::TAU)))
            .collect();
        let sprite = Sprite {
            image: frames[0].clone(),
            custom_size: Some(Vec2::splat(size)),
            ..default()
        };
        (Wobble(frames, 0), sprite)
    };
    // The painted circles are a bit smaller than their pictures.
    let critter = wobble(critter_picture, CRITTER_R * 2.4);
    // One unit in radius: the blob is scaled up to its size as it grows.
    let (skin_wobble, skin) = wobble(skin_picture, 128.0 / 58.0);
    let pupil = images.add(pupil_picture());
    let shards = [0, 1, 2].map(|kind| images.add(shard_picture(kind)));
    let mut picture = |image: Image, size: Vec2| Sprite {
        image: images.add(image),
        custom_size: Some(size),
        ..default()
    };
    let middle = |z: f32| Transform::from_translation((WORLD / 2.0).extend(z));

    let world = meshes.add(Rectangle::from_size(WORLD));
    commands.spawn((
        Mesh2d(world.clone()),
        MeshMaterial2d(
            grounds.add(
                GroundMaterial::new(back, HOLLOW, DEEP_HOLLOW, Color::WHITE, SHADOW)
                    .under(sand.clone())
                    .with_fossils(buried.clone(), OLD_BONE, OLD_BONE_EDGE),
            ),
        ),
        middle(0.0),
    ));
    commands.spawn((
        SandPicture(sand.clone()),
        Mesh2d(world.clone()),
        MeshMaterial2d(
            grounds.add(
                GroundMaterial::new(sand, SAND, DEEP_SAND, SAND_EDGE, SAND_LIGHT)
                    .with_fossils(buried, BONE, BONE_EDGE),
            ),
        ),
        middle(1.0),
    ));
    commands.insert_resource(WorldMesh(world));
    // Rock goes on past the world on a window of another shape. It overlaps
    // the world's edge a little, so no gap shows when the rock shakes.
    const FAR: f32 = 3000.0;
    const LAP: f32 = 7.0;
    let (w, h) = (WORLD.x, WORLD.y);
    for (min, max) in [
        (Vec2::new(-FAR, -FAR), Vec2::new(LAP, FAR)),
        (Vec2::new(w - LAP, -FAR), Vec2::new(w + FAR, FAR)),
        (Vec2::new(0.0, -FAR), Vec2::new(w, LAP)),
        // The walls, carried on up above the world.
        (Vec2::new(0.0, h), Vec2::new(level::WALL, FAR)),
        (Vec2::new(w - level::WALL, h), Vec2::new(w, FAR)),
    ] {
        commands.spawn((
            Sprite::from_color(ROCK, max - min),
            Transform::from_translation(((min + max) / 2.0).extend(2.5)),
        ));
    }

    let size = Vec2::splat(2.0);
    let faces = [
        Face::Happy,
        Face::Blink,
        Face::Open,
        Face::Hmm,
        Face::Mighty,
    ]
    .map(|f| (f, picture(face_picture(f), size * FACE as f32 / 128.0)));
    commands
        .spawn((
            Blob,
            Transform::from_translation(game.blob.pos.extend(4.0)).with_scale(Vec3::new(
                game.blob.r,
                game.blob.r,
                1.0,
            )),
            Visibility::default(),
        ))
        .with_children(|blob| {
            blob.spawn((Skin, skin_wobble, skin));
            for (face, sprite) in faces {
                let mut it = blob.spawn((face, sprite, Transform::from_xyz(0.0, 0.0, 0.1)));
                if face != Face::Blink {
                    let eyes = [v(43.0, 50.0), v(85.0, 50.0)];
                    for p in pupils(&pupil, Looker::Blob, 1.0 / 64.0, eyes, 18.0, 11.0) {
                        it.with_child(p);
                    }
                }
            }
        });

    for (button, (at, r), image, z) in [
        (Button::Home, HOME, home_picture(), 6.0),
        (Button::Restart, RESTART, again_picture(BUTTON), 6.0),
        (Button::Again, AGAIN, again_picture(GOLD), 25.0),
        (Button::Next, NEXT, next_picture(GO), 25.0),
    ] {
        commands.spawn((
            button,
            picture(image, Vec2::splat(r * 2.0)),
            Transform::from_translation(at.extend(z)),
        ));
    }
    commands.spawn((
        Hand,
        picture(hand_picture(), Vec2::new(72.0, 90.0)),
        Transform::from_xyz(0.0, 0.0, 7.0),
        Visibility::Hidden,
    ));

    let round = Vec2::splat(BOULDER_R * 2.0);
    let art = Art {
        critter,
        critter_faces: [false, true]
            .map(|cheering| picture(critter_face(cheering), Vec2::splat(CRITTER_R * 2.4))),
        pupil,
        shards,
        spring_faces: [false, true]
            .map(|bouncing| picture(spring_face(bouncing), Vec2::splat(120.0))),
        balloon: picture(balloon_picture(), Vec2::splat(CRITTER_R * 5.0)),
        spring: picture(spring_picture(), Vec2::splat(120.0)),
        boulder: picture(boulder_picture(), round),
        asleep: picture(boulder_face(false), round),
        awake: picture(boulder_face(true), round),
        snore: picture(snore_picture(), Vec2::splat(18.0)),
        worm: picture(worm_part(), Vec2::splat(Worm::R * 2.0)),
        worm_faces: [false, true]
            .map(|awake| picture(worm_face(awake), Vec2::splat(Worm::R * 2.6))),
        dot: Sprite {
            color: GOLDEN_EDGE.with_alpha(0.45),
            ..picture(dot_picture(), Vec2::splat(7.0))
        },
    };
    commands.insert_resource(art);

    let frame = picture(frame_picture(), TILE + FRAME * 2.0);
    let tick = picture(tick_picture(), Vec2::splat(50.0));
    let turn = picture(next_picture(BUTTON), Vec2::splat(ON.1 * 2.0));
    let dot = picture(dot_picture(), Vec2::splat(16.0));
    let leave = picture(kit::site::button_picture(), Vec2::splat(LEAVE.1 * 2.0));
    commands
        .spawn((
            Menu,
            Sprite::from_color(SKY, Vec2::splat(2.0 * FAR)),
            middle(MENU_Z),
        ))
        .with_children(|menu| {
            if session.can_leave {
                menu.spawn((
                    leave,
                    Transform::from_translation((LEAVE.0 - WORLD / 2.0).extend(0.1)),
                ));
            }
            for (on, (at, _)) in [(false, BACK), (true, ON)] {
                let sprite = Sprite {
                    flip_x: !on,
                    ..turn.clone()
                };
                let at = Transform::from_translation((at - WORLD / 2.0).extend(0.1));
                menu.spawn((Turn(on), sprite, at));
            }
            for i in 0..PAGES {
                let x = (i as f32 - (PAGES - 1) as f32 / 2.0) * 30.0;
                let at = Transform::from_xyz(x, 22.0 - WORLD.y / 2.0, 0.1);
                menu.spawn((Dot(i), dot.clone(), at));
            }
            for i in 0..LEVELS.len() {
                menu.spawn((
                    Tile(i),
                    Sprite::from_color(SAND, TILE),
                    Transform::from_translation((tile_at(i) - WORLD / 2.0).extend(0.1)),
                ))
                .with_children(|t| {
                    t.spawn((Frame(i), frame.clone(), Transform::from_xyz(0.0, 0.0, 0.1)));
                    t.spawn((
                        Tick(i),
                        tick.clone(),
                        Transform::from_translation((TILE / 2.0 - 8.0).extend(0.2)),
                    ));
                });
            }
        });
}

/// When the level changes, clear away the last one's pictures and put up the
/// new one's. (Starting a level again changes nothing here.)
pub fn show_level(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut grounds: ResMut<Assets<GroundMaterial>>,
    world: Res<WorldMesh>,
    buried: Res<Buried>,
    session: Res<Session>,
    game: Res<Game>,
    art: Res<Art>,
    old: Query<Entity, With<LevelPicture>>,
    mut shown: Local<Option<usize>>,
) {
    if *shown == Some(session.index) {
        return;
    }
    *shown = Some(session.index);
    for e in &old {
        commands.entity(e).despawn();
    }
    if let Some(mut image) = images.get_mut(&buried.0) {
        image.data = Some(fossils::paint(&game, session.index));
    }
    let rock = images.add(grid_image(&game.ground.rock));
    let at = |p: Vec2, z: f32| Transform::from_translation(p.extend(z));
    commands.spawn((
        LevelPicture,
        Rock,
        Mesh2d(world.0.clone()),
        MeshMaterial2d(grounds.add(GroundMaterial::new(rock, ROCK, ROCK, ROCK_EDGE, ROCK_TOP))),
        at(WORLD / 2.0, 2.0),
    ));
    if let Some(water) = &game.water {
        let mut data = vec![0; (Water::SIZE.x * Water::SIZE.y) as usize];
        water.write(&mut data);
        let water = images.add(byte_image(Water::SIZE, data));
        let look = GroundMaterial::new(water.clone(), WATER, DEEP_WATER, Color::WHITE, WATER_TOP);
        commands.spawn((
            LevelPicture,
            WaterPicture(water),
            Mesh2d(world.0.clone()),
            MeshMaterial2d(grounds.add(look.plain())),
            // Between the backs of the tunnels and the sand.
            at(WORLD / 2.0, 0.5),
        ));
    }
    let mut picture = |image: Image, size: Vec2| Sprite {
        image: images.add(image),
        custom_size: Some(size),
        ..default()
    };
    for (i, &c) in game.level.critters.iter().enumerate() {
        let (Wobble(frames, _), sprite) = &art.critter;
        commands
            .spawn((
                LevelPicture,
                Critter(i),
                Wobble(frames.clone(), i * 11),
                sprite.clone(),
                at(c, 3.0),
            ))
            .with_children(|critter| {
                for cheering in [false, true] {
                    critter.spawn((
                        CritterFace { of: i, cheering },
                        art.critter_faces[cheering as usize].clone(),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    ));
                }
                let (unit, eyes) = (CRITTER_R * 2.4 / 128.0, [v(52.0, 62.0), v(76.0, 62.0)]);
                for p in pupils(&art.pupil, Looker::Critter(i), unit, eyes, 11.0, 7.0) {
                    critter.spawn(p);
                }
            });
        if game.level.balloons.contains(&i) {
            commands.spawn((
                LevelPicture,
                Balloon(Some(i)),
                art.balloon.clone(),
                at(c, 2.9),
            ));
        }
    }
    commands.spawn((
        LevelPicture,
        Balloon(None),
        art.balloon.clone(),
        at(game.blob.pos, 2.95),
    ));
    for (i, &(a, b, r)) in game.level.cracked.iter().enumerate() {
        let long = a.distance(b);
        let size = Vec2::new(long + 2.0 * r, 2.0 * r);
        let [shards, glow] = cracked_pictures(long, r);
        commands
            .spawn((
                LevelPicture,
                Cracked { i, whole: true },
                picture(shards, size),
                at((a + b) / 2.0, 2.1).with_rotation(Quat::from_rotation_z((b - a).to_angle())),
            ))
            .with_child((
                Glow,
                picture(glow, size),
                Transform::from_xyz(0.0, 0.0, 0.01),
            ));
    }
    for (i, lump) in game.ground.clay.iter().enumerate() {
        let (a, b, r) = lump.shape;
        let long = a.distance(b);
        commands.spawn((
            LevelPicture,
            Clay(i),
            picture(clay_picture(long, r), Vec2::new(long + 2.0 * r, 2.0 * r)),
            at((a + b) / 2.0, 1.8).with_rotation(Quat::from_rotation_z((b - a).to_angle())),
        ));
    }
    for (i, worm) in game.worms.iter().enumerate() {
        for (far, p) in worm.trip.dots(26.0) {
            commands.spawn((LevelPicture, Trail(i, far), art.dot.clone(), at(p, 1.2)));
        }
        for (k, p) in worm.parts().into_iter().enumerate() {
            let mut part = commands.spawn((
                LevelPicture,
                WormPart(i, k),
                art.worm.clone(),
                at(p, 1.45 - 0.01 * k as f32),
            ));
            if k == 0 {
                for awake in [false, true] {
                    part.with_child((
                        WormFace { of: i, awake },
                        art.worm_faces[awake as usize].clone(),
                        Transform::from_xyz(0.0, 0.0, 0.005),
                    ));
                }
            }
        }
    }
    for (i, d) in game.level.dinos.iter().enumerate() {
        for awake in [false, true] {
            commands.spawn((
                LevelPicture,
                DinoPicture { of: i, awake },
                Sprite {
                    flip_x: d.right,
                    ..picture(dino_picture(d, awake), (d.half() + DINO_ROOM) * 2.0)
                },
                // In front of clay, as it charges through.
                at(d.at, 1.9),
            ));
        }
        let nose = d.eye(false).0 + Vec2::new(-16.0, -10.0);
        commands.spawn((
            LevelPicture,
            DinoSnore(i),
            art.snore.clone(),
            at(d.world(nose), 1.95),
        ));
    }
    for t in game.level.trampolines {
        commands
            .spawn((
                LevelPicture,
                Spring,
                art.spring.clone(),
                // Behind the rock, which hides the foot of its stem.
                at(t.at, 1.5).with_rotation(Quat::from_rotation_arc_2d(Vec2::Y, t.facing())),
            ))
            .with_children(|spring| {
                for bouncing in [false, true] {
                    spring.spawn((
                        SpringFace(bouncing),
                        art.spring_faces[bouncing as usize].clone(),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    ));
                }
            });
    }
    for (i, &p) in game.level.boulders.iter().enumerate() {
        commands
            .spawn((LevelPicture, Boulder(i), at(p, 2.8), Visibility::default()))
            .with_children(|b| {
                b.spawn((BoulderSkin(i), art.boulder.clone()));
                let front = Transform::from_xyz(0.0, 0.0, 0.05);
                b.spawn((BoulderFace::Asleep(i), art.asleep.clone(), front));
                let mut awake = b.spawn((BoulderFace::Awake(i), art.awake.clone(), front));
                let (unit, eyes) = (BOULDER_R / 64.0, [v(44.0, 56.0), v(84.0, 56.0)]);
                for p in pupils(&art.pupil, Looker::Boulder(i), unit, eyes, 15.0, 8.0) {
                    awake.with_child(p);
                }
                b.spawn((
                    Snore(i),
                    art.snore.clone(),
                    Transform::from_xyz(13.0, -13.0, 0.1),
                ));
            });
    }
}

/// Visible or not, without a change if it was already.
fn show(shown: &mut Mut<Visibility>, yes: bool) {
    shown.set_if_neq(if yes {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

/// Cracked rock flies to bits when it's smashed. When the blob is big enough
/// to do it, it shivers and light shows through its gaps.
pub fn draw_cracked(
    mut commands: Commands,
    time: Res<Time>,
    mood: Res<Mood>,
    game: Res<Game>,
    art: Res<Art>,
    mut rocks: Query<(&mut Cracked, &mut Transform, &mut Visibility), Without<Glow>>,
    mut glows: Query<(&mut Sprite, &mut Visibility), With<Glow>>,
) {
    let t = time.elapsed_secs();
    let strong = game.is_strong();
    for (mut c, mut at, mut shown) in &mut rocks {
        let ((a, b, r), whole) = game.ground.cracked[c.i];
        show(&mut shown, whole);
        if c.whole && !whole {
            let mut rng = XorShift::new(0x5A5A + c.i as u32);
            let count = (a.distance(b) / 7.0) as usize + 6;
            for k in 0..count {
                let side = Vec2::new(rng.signed(), rng.signed()) * r * 0.6;
                let from = a.lerp(b, (k as f32 + 0.5) / count as f32) + side;
                let size = r * (0.8 + 0.8 * rng.unit());
                commands.spawn((
                    LevelPicture,
                    Debris {
                        speed: Vec2::new(rng.signed() * 170.0, 90.0 + 210.0 * rng.unit()),
                        spin: rng.signed() * 9.0,
                        age: 0.0,
                    },
                    Sprite {
                        image: art.shards[k % 3].clone(),
                        custom_size: Some(Vec2::splat(size)),
                        ..default()
                    },
                    Transform::from_translation(from.extend(5.0)),
                ));
            }
        }
        if c.whole != whole {
            c.whole = whole;
        }
        let mut shift = (mood.rock * 25.0).sin() * 5.0 * mood.rock;
        if strong {
            shift += (t * 40.0).sin() * 1.5;
        }
        at.translation.x = (a.x + b.x) / 2.0 + shift;
    }
    for (mut sprite, mut shown) in &mut glows {
        show(&mut shown, strong);
        if strong {
            sprite.color = Color::WHITE.with_alpha(0.8 + 0.2 * (t * 5.0).sin());
        }
    }
}

/// Bits of smashed rock tumble, fall and fade. They're only for show.
pub fn draw_debris(
    mut commands: Commands,
    time: Res<Time>,
    mut bits: Query<(Entity, &mut Debris, &mut Transform, &mut Sprite)>,
) {
    const LIFE: f32 = 1.1;
    let dt = time.delta_secs();
    for (e, mut bit, mut at, mut sprite) in &mut bits {
        bit.age += dt;
        if bit.age > LIFE {
            commands.entity(e).try_despawn();
            continue;
        }
        bit.speed.y -= 800.0 * dt;
        at.translation += (bit.speed * dt).extend(0.0);
        at.rotate_z(bit.spin * dt);
        sprite.color = Color::WHITE.with_alpha(((LIFE - bit.age) / 0.35).min(1.0));
    }
}

/// Trampolines squash and stretch when something bounces, and enjoy it.
pub fn draw_trampolines(
    time: Res<Time>,
    mut mood: ResMut<Mood>,
    mut springs: Query<&mut Transform, With<Spring>>,
    mut faces: Query<(&SpringFace, &mut Visibility)>,
) {
    mood.boing = (mood.boing - time.delta_secs() * 1.8).max(0.0);
    let squash = (mood.boing * 22.0).sin() * 0.25 * mood.boing;
    for mut at in &mut springs {
        at.scale = Vec3::new(1.0 + squash, 1.0 - squash, 1.0);
    }
    for (face, mut shown) in &mut faces {
        show(&mut shown, face.0 == (mood.boing > 0.0));
    }
}

/// Everyone's eyes: the blob watches the nearest critter, and the rest watch
/// the blob.
pub fn draw_pupils(time: Res<Time>, game: Res<Game>, mut pupils: Query<(&Pupil, &mut Transform)>) {
    /// Nearer than this, they look less far to the side.
    const CLOSE: f32 = 50.0;
    let blob = game.blob.pos;
    let food = game
        .left()
        .min_by(|a, b| a.distance(blob).total_cmp(&b.distance(blob)));
    let ease = (time.delta_secs() * 9.0).min(1.0);
    for (pupil, mut at) in &mut pupils {
        let look = match pupil.of {
            Looker::Blob => food.map_or(Vec2::ZERO, |f| f - blob),
            Looker::Critter(i) => blob - game.critters[i].body.pos,
            Looker::Boulder(i) => blob - game.boulders[i].body.pos,
        };
        let to = pupil.home + (look / CLOSE).clamp_length_max(1.0) * pupil.reach;
        let now = at.translation.truncate();
        at.translation = now.lerp(to, ease).extend(at.translation.z);
    }
}

pub fn draw_boulders(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut boulders: Query<(&Boulder, &mut Transform), Without<BoulderSkin>>,
    mut skins: Query<(&BoulderSkin, &mut Transform)>,
    mut faces: Query<(&BoulderFace, &mut Visibility), Without<Snore>>,
    mut snores: Query<
        (&Snore, &mut Transform, &mut Visibility),
        (Without<Boulder>, Without<BoulderSkin>),
    >,
) {
    // Slow breaths.
    let breath = (time.elapsed_secs() * 2.2).sin();
    for (b, mut at) in &mut boulders {
        let ball = &game.boulders[b.0];
        let pos = ball.last_pos.lerp(ball.body.pos, fixed.overstep_fraction());
        at.translation = pos.extend(at.translation.z);
        let puff = if ball.is_awake() { 0.0 } else { breath * 0.02 };
        at.scale = Vec3::new(1.0 - puff, 1.0 + puff, 1.0);
    }
    for (s, mut at) in &mut skins {
        // Turned by how far it has gone sideways, as if rolling.
        let gone = game.boulders[s.0].body.pos.x - game.level.boulders[s.0].x;
        at.rotation = Quat::from_rotation_z(-gone / BOULDER_R);
    }
    for (face, mut shown) in &mut faces {
        let yes = match face {
            BoulderFace::Asleep(i) => !game.boulders[*i].is_awake(),
            BoulderFace::Awake(i) => game.boulders[*i].is_awake(),
        };
        show(&mut shown, yes);
    }
    for (s, mut at, mut shown) in &mut snores {
        show(&mut shown, !game.boulders[s.0].is_awake());
        at.scale = Vec3::splat(0.65 + 0.35 * breath);
    }
}

/// Paint the menu's pictures of the levels, one a frame and only for the page
/// that's open, so the game isn't slow to start.
pub fn paint_tiles(
    mut images: ResMut<Assets<Image>>,
    session: Res<Session>,
    mut tiles: Query<(&Tile, &mut Sprite)>,
    mut painted: Local<Vec<usize>>,
) {
    if !session.menu {
        return;
    }
    let next = tiles
        .iter_mut()
        .filter(|(t, _)| page_of(t.0) == session.page && !painted.contains(&t.0))
        .min_by_key(|(t, _)| t.0);
    if let Some((t, mut sprite)) = next {
        sprite.image = images.add(level_picture(&LEVELS[t.0]));
        sprite.color = Color::WHITE;
        painted.push(t.0);
    }
}

/// The menu: finished levels have a gold frame and a tick, and the next one
/// to play beats, or the arrow towards its page does.
pub fn draw_menu(
    time: Res<Time>,
    session: Res<Session>,
    mut menu: Single<&mut Visibility, (With<Menu>, Without<Tick>)>,
    mut tiles: Query<(&Tile, &mut Transform, &mut Visibility), Without<Menu>>,
    mut frames: Query<(&Frame, &mut Sprite)>,
    mut ticks: Query<(&Tick, &mut Visibility), (Without<Menu>, Without<Tile>)>,
    mut turns: Query<
        (&Turn, &mut Transform, &mut Visibility),
        (Without<Menu>, Without<Tile>, Without<Tick>),
    >,
    mut dots: Query<
        (&Dot, &mut Sprite, &mut Transform),
        (Without<Frame>, Without<Tile>, Without<Turn>),
    >,
) {
    show(&mut menu, session.menu);
    if !session.menu {
        return;
    }
    let beat = (time.elapsed_secs() * 5.0).sin();
    let next = session.next_up();
    for (t, mut at, mut shown) in &mut tiles {
        show(&mut shown, page_of(t.0) == session.page);
        let next = next == Some(t.0);
        at.scale = Vec3::splat(if next { 1.02 + 0.025 * beat } else { 1.0 });
    }
    for (f, mut sprite) in &mut frames {
        sprite.color = if session.is_done(f.0) {
            GOLD
        } else {
            Color::WHITE
        };
    }
    for (t, mut shown) in &mut ticks {
        show(&mut shown, session.is_done(t.0));
    }
    let next_page = next.map_or(session.page, page_of);
    for (Turn(on), mut at, mut shown) in &mut turns {
        let (to, towards) = if *on {
            (session.page_on(), next_page > session.page)
        } else {
            (session.page_back(), next_page < session.page)
        };
        show(&mut shown, to.is_some());
        at.scale = Vec3::splat(if towards { 1.0 + 0.07 * beat } else { 0.9 });
    }
    for (d, mut sprite, mut at) in &mut dots {
        let here = d.0 == session.page;
        sprite.color = if here { BUTTON } else { Color::WHITE };
        at.scale = Vec3::splat(if here { 1.3 } else { 1.0 });
    }
}

pub fn draw_sand(
    mut game: ResMut<Game>,
    sand: Single<&SandPicture>,
    mut images: ResMut<Assets<Image>>,
) {
    if !game.ground.is_dirty() {
        return;
    }
    if let Some(area) = game.ground.take_dirty()
        && let Some(mut image) = images.get_mut(&sand.0)
    {
        update_image(&mut image, &game.ground.sand, area);
    }
}

pub fn draw_water(
    mut game: ResMut<Game>,
    picture: Option<Single<&WaterPicture>>,
    mut images: ResMut<Assets<Image>>,
) {
    if let Some(picture) = picture
        && let Some(water) = &mut game.water
        && water.take_dirty()
        && let Some(mut image) = images.get_mut(&picture.0)
        && let Some(data) = image.data.as_mut()
    {
        water.write(data);
    }
}

/// Clay wobbles when it's rubbed, and shrinks as it melts.
pub fn draw_clay(
    time: Res<Time>,
    mut mood: ResMut<Mood>,
    game: Res<Game>,
    mut lumps: Query<(&Clay, &mut Transform, &mut Visibility)>,
) {
    mood.clay = (mood.clay - time.delta_secs() * 2.0).max(0.0);
    let jelly = (mood.clay * 24.0).sin() * 0.12 * mood.clay;
    for (c, mut at, mut shown) in &mut lumps {
        let lump = &game.ground.clay[c.0];
        show(&mut shown, lump.left > 0.0);
        let ((a, b, r), long) = (lump.shape, lump.shape.0.distance(lump.shape.1));
        let wide = (long + 2.0 * r * lump.left) / (long + 2.0 * r);
        at.scale = Vec3::new(wide * (1.0 - jelly * 0.2), lump.left * (1.0 + jelly), 1.0);
        let drip = if lump.is_melting() { 1.5 } else { 0.0 };
        let shake = (time.elapsed_secs() * 45.0).sin() * drip;
        at.translation.x = (a.x + b.x) / 2.0 + shake;
    }
}

/// Worms breathe while they sleep and wriggle along when they're awake. The
/// dots show where one will go.
pub fn draw_worms(
    time: Res<Time>,
    game: Res<Game>,
    mut parts: Query<(&WormPart, &mut Transform)>,
    mut faces: Query<(&WormFace, &mut Visibility), Without<Trail>>,
    mut trail: Query<(&Trail, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let busy = |i: usize| game.worms[i].awake && !game.worms[i].trip.is_over();
    for (&WormPart(i, k), mut at) in &mut parts {
        let worm = &game.worms[i];
        let p = worm.parts()[k];
        let wave = t * if busy(i) { 16.0 } else { 2.2 } - k as f32 * 1.1;
        let (bob, puff) = if busy(i) {
            (wave.sin() * 2.5, 0.08)
        } else {
            (0.0, 0.05)
        };
        at.translation = (p + Vec2::Y * bob).extend(at.translation.z);
        // Thinner towards the tail.
        let size = if k == 0 { 1.25 } else { 1.0 - 0.06 * k as f32 };
        at.scale = Vec3::splat(size * (1.0 + puff * wave.sin())).with_z(1.0);
    }
    for (face, mut shown) in &mut faces {
        show(&mut shown, face.awake == busy(face.of));
    }
    for (&Trail(i, far), mut shown) in &mut trail {
        show(&mut shown, far > game.worms[i].trip.gone() + Worm::R);
    }
}

/// Skeletons snore, rattle as they're dug out, then get up and do their trick.
pub fn draw_dinos(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut mood: ResMut<Mood>,
    game: Res<Game>,
    mut dinos: Query<(&DinoPicture, &mut Transform, &mut Visibility)>,
    mut snores: Query<(&DinoSnore, &mut Transform, &mut Visibility), Without<DinoPicture>>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    mood.toss = (mood.toss - dt * 2.2).max(0.0);
    mood.rattle = mood
        .rattle
        .map(|(i, left)| (i, left - dt * 2.5))
        .filter(|(_, left)| *left > 0.0);
    for (pic, mut at, mut shown) in &mut dinos {
        let d = &game.dinos[pic.of];
        show(&mut shown, pic.awake == d.awake.is_some());
        let mut p = d.last_pos.lerp(d.pos(), fixed.overstep_fraction());
        let side = if d.dino.right { 1.0 } else { -1.0 };
        let mut turn = 0.0;
        if let Some((_, left)) = mood.rattle.filter(|(i, _)| *i == pic.of) {
            turn = (t * 50.0).sin() * 0.035 * left;
        }
        if let Some(ticks) = d.awake {
            match d.dino.trick {
                Trick::Stomp if d.is_busy() => {
                    // Up, and down just as each stomp lands.
                    let hop = (ticks as f32 % 30.0 - 10.0).rem_euclid(30.0) / 30.0;
                    p.y += 26.0 * (hop * std::f32::consts::PI).sin();
                }
                Trick::Charge(_) if d.is_busy() => {
                    // It scrapes the ground, then gallops.
                    turn = if d.is_ready() {
                        (t * 26.0).sin() * 0.07
                    } else {
                        (t * 18.0).sin() * 0.04
                    };
                    p.y += (t * 26.0).cos().abs() * 5.0;
                }
                Trick::Toss(_) => turn = -side * 0.5 * (mood.toss * 3.0).sin() * mood.toss,
                _ => p.y += (t * 3.0).sin().max(0.0) * 3.0,
            }
        }
        at.translation = p.extend(at.translation.z);
        at.rotation = Quat::from_rotation_z(turn);
    }
    for (s, mut at, mut shown) in &mut snores {
        show(&mut shown, game.dinos[s.0].awake.is_none());
        at.scale = Vec3::splat(0.9 + 0.5 * (t * 2.0).sin()).with_z(1.0);
    }
}

pub fn draw_blob(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut mood: ResMut<Mood>,
    mut blob: Single<&mut Transform, (With<Blob>, Without<Skin>)>,
    mut skin: Single<&mut Transform, With<Skin>>,
    mut faces: Query<(&Face, &mut Visibility)>,
) {
    let pos = game.last_pos.lerp(game.blob.pos, fixed.overstep_fraction());
    mood.roll -= (pos.x - blob.translation.x) / game.blob.r;
    blob.translation = pos.extend(4.0);
    skin.rotation = Quat::from_rotation_z(mood.roll);

    // A happy squash and stretch after eating, and a dance after winning.
    mood.chomp = (mood.chomp - time.delta_secs() * 2.0).max(0.0);
    let t = time.elapsed_secs();
    let mut squash = (mood.chomp * 18.0).sin() * 0.22 * mood.chomp;
    if game.phase == Phase::Complete {
        squash += (t * 9.0).sin() * 0.08;
    }
    blob.scale = Vec3::new(1.0 + squash, 1.0 - squash, 1.0);
    blob.scale *= Vec3::new(game.blob.r, game.blob.r, 1.0);

    let near = game.left().any(|c| c.distance(pos) < NEAR);
    let now = if near {
        Face::Open
    } else if game.stuck() {
        Face::Hmm
    } else if game.is_strong() && game.ground.cracked.iter().any(|c| c.1) {
        Face::Mighty
    } else if (t / 3.7).fract() < 0.04 {
        Face::Blink
    } else {
        Face::Happy
    };
    for (face, mut shown) in &mut faces {
        show(&mut shown, *face == now);
    }
}

pub fn draw_wobbles(time: Res<Time>, mut wobbly: Query<(&Wobble, &mut Sprite)>) {
    let now = (time.elapsed_secs() * WOBBLES_PER_SECOND) as usize;
    for (Wobble(frames, start), mut sprite) in &mut wobbly {
        let frame = &frames[(now + start) % frames.len()];
        if sprite.image != *frame {
            sprite.image = frame.clone();
        }
    }
}

/// Each balloon goes with its critter, until it pops or is eaten. Then the
/// blob has it for a while, and it shivers when it's about to pop.
pub fn draw_balloons(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut balloons: Query<(&Balloon, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    for (b, mut at, mut shown) in &mut balloons {
        let (body, last_pos, there) = match b.0 {
            Some(i) => {
                let c = &game.critters[i];
                (&c.body, c.last_pos, !game.eaten[i])
            }
            None => (&game.blob, game.last_pos, true),
        };
        show(&mut shown, there && body.floating);
        let pos = last_pos.lerp(body.pos, fixed.overstep_fraction());
        at.translation = pos.extend(at.translation.z);
        at.rotation = Quat::from_rotation_z((t * 1.6).sin() * 0.1);
        let mut size = body.r / CRITTER_R;
        if b.0.is_none() && game.lift_left() < 0.25 {
            size *= 1.0 + 0.07 * (t * 40.0).sin();
        }
        at.scale = Vec3::new(size, size, 1.0);
    }
}

pub fn draw_critters(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    game: Res<Game>,
    mut critters: Query<(&Critter, &mut Transform, &mut Visibility), Without<CritterFace>>,
    mut faces: Query<(&CritterFace, &mut Visibility)>,
) {
    let cheers = |i: usize| game.critters[i].body.pos.distance(game.blob.pos) < NEAR;
    for (face, mut shown) in &mut faces {
        show(&mut shown, face.cheering == cheers(face.of));
    }
    for (c, mut at, mut shown) in &mut critters {
        show(&mut shown, !game.eaten[c.0]);
        let t = time.elapsed_secs() * 2.5 + c.0 as f32 * 2.0;
        let critter = &game.critters[c.0];
        let pos = critter
            .last_pos
            .lerp(critter.body.pos, fixed.overstep_fraction());
        at.translation = pos.extend(at.translation.z);
        at.rotation = Quat::from_rotation_z((t * 0.7).sin() * 0.12);
        let hop = if cheers(c.0) {
            0.05 * (t * 5.0).sin()
        } else {
            0.0
        };
        at.scale = Vec3::new(1.0 - hop, 1.0 + hop, 1.0);
    }
}

/// Rock shakes when it's rubbed: it felt that, but it isn't going anywhere.
pub fn draw_rock(
    time: Res<Time>,
    mut mood: ResMut<Mood>,
    mut rock: Single<&mut Transform, With<Rock>>,
) {
    mood.rock = (mood.rock - time.delta_secs() * 3.0).max(0.0);
    rock.translation.x = WORLD.x / 2.0 + (mood.rock * 25.0).sin() * 5.0 * mood.rock;
}

pub fn draw_buttons(
    time: Res<Time>,
    game: Res<Game>,
    mut buttons: Query<(&Button, &mut Transform, &mut Visibility)>,
) {
    let beat = (time.elapsed_secs() * 6.0).sin();
    for (button, mut at, mut shown) in &mut buttons {
        let (show, scale) = match button {
            Button::Restart if game.stuck() => (true, 1.1 + 0.15 * beat),
            Button::Home | Button::Restart => (true, 1.0),
            Button::Again => (game.phase == Phase::Complete, 1.0),
            Button::Next => (game.phase == Phase::Complete, 1.0 + 0.05 * beat),
        };
        at.scale = Vec3::splat(scale);
        self::show(&mut shown, show);
    }
}

/// Until the player rubs some sand or pops a balloon, a hand shows how.
pub fn draw_hint(
    time: Res<Time>,
    game: Res<Game>,
    hand: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<Hand>>,
) {
    let (mut at, mut sprite, mut shown) = hand.into_inner();
    if game.dug {
        shown.set_if_neq(Visibility::Hidden);
        return;
    }
    shown.set_if_neq(Visibility::Inherited);
    // Slide along, then fade out and start over.
    let t = (time.elapsed_secs() / 2.2).fract();
    let slide = (t / 0.75).min(1.0);
    let (a, b) = game.level.hint;
    let tip = a.lerp(b, slide * slide * (3.0 - 2.0 * slide));
    // A hint that goes nowhere is a tap: down and up again.
    let lift = if a == b {
        (slide * std::f32::consts::PI).sin().mul_add(-34.0, 34.0)
    } else {
        0.0
    };
    // From the picture's middle to its fingertip.
    at.translation = (tip + Vec2::new(8.0 + lift, -40.0 - lift)).extend(7.0);
    let alpha = (t / 0.1).min((1.0 - t) / 0.15).clamp(0.0, 1.0);
    sprite.color = Color::WHITE.with_alpha(alpha);
}
