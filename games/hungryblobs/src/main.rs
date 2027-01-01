#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    reason = "Bevy systems take many parameters with complex query types"
)]

//! Rub away sand with a finger so a hungry blob rolls down to eat every
//! little green critter, with trampolines, cracked rock and boulders on the way.

mod dev;
mod dino;
mod fossils;
mod game;
mod ground;
mod input;
mod level;
mod levels;
mod physics;
mod pictures;
mod render;
mod sand;
mod scene;
mod session;
mod sound;
mod water;
mod worm;

use bevy::prelude::*;
use kit::fx::{Burst, Fx};

use game::{Event, Game};
use input::Input;
use session::Session;
use sound::{Sfx, Sound};

fn main() {
    let mut session = Session::load();
    let mut game = Game::new(session.level());
    let script = dev::Script::from_env();
    let shots = kit::dev::Shots::from_env();
    if let Some(i) = dev::start_level() {
        session.open(i, &mut game);
    } else if script.active() || shots.active() {
        session.menu = false;
    }
    if std::env::var("NB_MENU").is_ok() {
        session.menu = true;
    }

    App::new()
        .add_plugins(kit::app::default_plugins(
            "Hungry Blobs",
            kit::dev::window_size(),
        ))
        .add_plugins(ground::plugin)
        .insert_resource(ClearColor(pictures::SKY))
        .insert_resource(Time::<Fixed>::from_hz(physics::TICKS as f64))
        // At most three ticks a frame. A slow tablet shows things in slow motion,
        // instead of falling further behind with every frame.
        .insert_resource(Time::<Virtual>::from_max_delta(
            std::time::Duration::from_millis(50),
        ))
        .insert_resource(session)
        .insert_resource(game)
        .insert_resource(script)
        .insert_resource(dev::Dev(shots))
        .init_resource::<Input>()
        .init_resource::<Sfx>()
        .init_resource::<Fx>()
        .init_resource::<render::Mood>()
        .add_systems(
            Startup,
            (
                render::setup,
                scene::setup,
                sound::setup_sounds,
                kit::dev::set_speed,
            ),
        )
        .add_systems(
            PreUpdate,
            input::gather_input.after(bevy::input::InputSystems),
        )
        .add_systems(FixedUpdate, play)
        .add_systems(FixedPostUpdate, dev::shots_and_exit)
        // Spawning and despawning sprites belongs in Update, not PostUpdate:
        // Bevy panics if a new sprite is despawned in the frame it was made.
        .add_systems(
            Update,
            (
                // First, so the rest never see another level's pictures.
                render::show_level,
                (
                    (
                        render::draw_sand,
                        render::draw_water,
                        render::draw_clay,
                        render::draw_worms,
                        render::draw_dinos,
                    ),
                    render::draw_blob,
                    render::draw_wobbles,
                    render::draw_critters,
                    render::draw_balloons,
                    render::draw_rock,
                    (
                        render::draw_cracked,
                        render::draw_debris,
                        render::draw_pupils,
                    ),
                    render::draw_trampolines,
                    render::draw_boulders,
                    render::draw_buttons,
                    render::draw_hint,
                    (scene::plant, scene::animate, scene::sway),
                    render::draw_menu,
                    render::paint_tiles,
                    sound::play_sounds,
                    kit::fx::spawn_bursts,
                    kit::fx::update_particles,
                ),
            )
                .chain(),
        )
        .run();
}

/// One tick of the game, then show and sound what happened.
fn play(
    time: Res<Time>,
    mut script: ResMut<dev::Script>,
    mut input: ResMut<Input>,
    mut session: ResMut<Session>,
    mut game: ResMut<Game>,
    mut mood: ResMut<render::Mood>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    mut next_rub: Local<f32>,
    mut next_knock: Local<f32>,
    mut next_jiggle: Local<f32>,
    mut next_gurgle: Local<f32>,
) {
    if script.active() {
        script.play(&mut input, &session, &game);
    }
    if let Some(press) = input.pressed.take() {
        session.press(press, &mut game);
        *mood = default();
        sfx.play(Sound::Tap);
    }
    let strokes = std::mem::take(&mut input.strokes);
    if session.menu {
        return;
    }
    let now = time.elapsed_secs();
    /// This much water on the move, in cells, can be heard.
    const LOUD: f32 = 30.0;
    if now >= *next_gurgle && game.water.as_ref().is_some_and(|w| w.moved() > LOUD) {
        *next_gurgle = now + 0.28;
        sfx.play(Sound::Gurgle);
    }
    for event in game.tick(&strokes) {
        match event {
            Event::Rub(p) => {
                if now >= *next_rub {
                    *next_rub = now + 0.08;
                    sfx.play(Sound::Rub);
                    fx.add(Burst {
                        count: 5,
                        size: 8.0,
                        drift: Vec2::new(0.0, -60.0),
                        ..Burst::puff(p, pictures::SAND)
                    });
                }
            }
            Event::Knock(p) => {
                if now >= *next_knock {
                    *next_knock = now + 0.35;
                    sfx.play(Sound::Knock);
                    fx.add(Burst::puff(p, pictures::ROCK_LIGHT));
                    mood.rock = 1.0;
                }
            }
            Event::Boing(i) => {
                sfx.play(Sound::Boing);
                let at = game.level.trampolines[i].at;
                fx.add(Burst::sparkle(at, Color::WHITE));
                mood.boing = 1.0;
            }
            Event::Jiggle(_) => {
                if now >= *next_jiggle {
                    *next_jiggle = now + 0.5;
                    sfx.play(Sound::Boing);
                    mood.boing = 0.6;
                }
            }
            Event::Strong => {
                sfx.play(Sound::Strong);
                fx.add(Burst::firework(game.blob.pos, kit::theme::GOLD));
            }
            Event::Bump(p) => {
                sfx.play(Sound::Knock);
                fx.add(Burst::puff(p, pictures::ROCK_LIGHT));
                mood.rock = 1.0;
            }
            Event::Smash(i) => {
                sfx.play(Sound::Smash);
                let ((a, b, r), _) = game.ground.cracked[i];
                for k in 0..=4 {
                    fx.add(Burst {
                        // Just dust: render.rs throws the bigger bits.
                        count: 4,
                        size: r * 0.35,
                        speed: 200.0,
                        life: 0.6,
                        ..Burst::puff(a.lerp(b, k as f32 / 4.0), pictures::ROCK_LIGHT)
                    });
                }
            }
            Event::Pop(p) => {
                sfx.play(Sound::Pop);
                fx.add(Burst::sparkle(p, pictures::BALLOON));
            }
            Event::Wake(_) => sfx.play(Sound::Huh),
            Event::Squelch(p) => {
                if now >= *next_knock {
                    *next_knock = now + 0.35;
                    sfx.play(Sound::Squelch);
                    fx.add(Burst::puff(p, pictures::CLAY_LIGHT));
                    mood.clay = 1.0;
                }
            }
            Event::Melt(i) => {
                sfx.play(Sound::Melt);
                let (a, b, _) = game.ground.clay[i].shape;
                for k in 0..=3 {
                    let p = a.lerp(b, k as f32 / 3.0);
                    fx.add(Burst::puff(p, pictures::CLAY_LIGHT));
                }
            }
            Event::Wiggle(i) => {
                sfx.play(Sound::Huh);
                let head = game.worms[i].trip.here();
                fx.add(Burst::sparkle(head, pictures::WORM));
            }
            Event::Munch(p) => {
                sfx.play(Sound::Munch);
                fx.add(Burst {
                    count: 5,
                    size: 8.0,
                    ..Burst::puff(p, pictures::SAND)
                });
            }
            Event::Rattle(i) => {
                sfx.play(Sound::Rattle);
                mood.rattle = Some((i, 1.0));
            }
            Event::Rise(i) => {
                sfx.play(Sound::Roar);
                let at = game.dinos[i].dino.at;
                fx.add(Burst::firework(at, kit::theme::GOLD));
            }
            Event::Stomp(p, last) => {
                sfx.play(Sound::Stomp);
                mood.rock = if last { 1.0 } else { 0.6 };
                for x in [-50.0, 0.0, 50.0] {
                    fx.add(Burst::puff(p + Vec2::X * x, pictures::SAND));
                }
            }
            Event::Charge(p) => {
                sfx.play(Sound::Stomp);
                fx.add(Burst::puff(p, pictures::SAND));
            }
            Event::Toss(i) => {
                sfx.play(Sound::Boing);
                let d = &game.dinos[i].dino;
                let head = d.world(dino::Dino::HEAD.0);
                fx.add(Burst::sparkle(head, Color::WHITE));
                mood.toss = 1.0;
            }
            Event::Splash(p) => {
                sfx.play(Sound::Splash);
                fx.add(Burst {
                    drift: Vec2::new(0.0, 120.0),
                    ..Burst::puff(p, pictures::WATER)
                });
            }
            Event::Eat(p, n) => {
                sfx.play(Sound::Chomp(n - 1));
                fx.add(Burst::sparkle(p, pictures::CRITTER));
                fx.add(Burst::sparkle(p, kit::theme::GOLD));
                mood.chomp = 1.0;
            }
            Event::Win => {
                session.finish();
                sfx.play(Sound::Win);
                let up = |x: f32| Vec2::new(x, 1.0);
                fx.add(Burst::cannon(Vec2::new(60.0, 120.0), up(0.5)));
                fx.add(Burst::cannon(Vec2::new(900.0, 120.0), up(-0.5)));
            }
        }
    }
}
