#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    reason = "Bevy systems take many parameters with complex query types"
)]

//! Write letters, words and sentences, and a little rider takes a roller
//! coaster ride along the line you drew.

mod brush;
mod dev;
mod game;
mod input;
mod letters;
mod levels;
mod pictures;
mod render;
mod ride;
mod session;
mod sound;

use bevy::prelude::*;
use kit::fx::{Burst, Fx};
use kit::theme::GOLD;

use game::{Event, Game};
use input::Input;
use ride::RideEvent;
use session::Session;
use sound::{Sfx, Sound};

fn main() {
    let mut session = Session::load();
    let mut game = Game::new(session.level().text, session.style);
    let script = dev::Script::from_env();
    let shots = kit::dev::Shots::from_env();
    dev::start(&mut session, &mut game, script.active() || shots.active());

    App::new()
        .add_plugins(kit::app::default_plugins(
            "Ink Ride",
            kit::dev::window_size(),
        ))
        .insert_resource(ClearColor(render::SKY))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(session)
        .insert_resource(game)
        .insert_resource(script)
        .insert_resource(dev::Dev(shots))
        .init_resource::<Input>()
        .init_resource::<Sfx>()
        .init_resource::<Fx>()
        .add_systems(
            Startup,
            (render::setup, sound::setup_sounds, kit::dev::set_speed),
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
                render::draw_still,
                render::draw_moving,
                sound::play_sounds,
                kit::fx::spawn_bursts,
                kit::fx::update_particles,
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
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    mut next_rattle: Local<f32>,
) {
    if script.active() {
        script.play(&mut input, &session, &game);
    }
    if let Some(press) = input.pressed.take() {
        session.press(press, &mut game);
        sfx.play(Sound::Tap);
    }
    let pens = std::mem::take(&mut input.pens);
    if session.menu {
        return;
    }
    for event in game.tick(&pens) {
        match event {
            Event::Inked(p, n) => {
                sfx.play(Sound::Note(n - 1));
                fx.add(Burst {
                    count: 6,
                    ..Burst::sparkle(p, GOLD)
                });
            }
            Event::NotThere(_) => {
                sfx.play(Sound::No);
                fx.add(Burst::firework(game.home, GOLD));
            }
            Event::Dry(p) => {
                sfx.play(Sound::Dry);
                fx.add(Burst::puff(p, kit::theme::FAINT));
            }
            Event::SetOff => sfx.play(Sound::Whee),
            Event::Ride(what, p) => match what {
                RideEvent::Flip => sfx.play(Sound::Flip),
                RideEvent::Bounce => {
                    sfx.play(Sound::Bounce);
                    fx.add(Burst::sparkle(p, Color::WHITE));
                }
                RideEvent::Hop => sfx.play(Sound::Hop),
                RideEvent::Rattle => {
                    let now = time.elapsed_secs();
                    if now >= *next_rattle {
                        *next_rattle = now + 0.12;
                        sfx.play(Sound::Rattle);
                    }
                }
                RideEvent::Finished => {}
            },
            Event::Eat(p, n) => {
                sfx.play(Sound::Munch(n - 1));
                fx.add(Burst {
                    count: 5,
                    ..Burst::sparkle(p, Color::srgb(0.93, 0.25, 0.4))
                });
            }
            Event::Pop(p) => {
                sfx.play(Sound::Pop);
                fx.add(Burst::firework(p, GOLD));
            }
            Event::Missed => sfx.play(Sound::Huh),
            Event::Word => {
                sfx.play(Sound::Word);
                fx.add(Burst::confetti(Vec2::new(480.0, 400.0)));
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
