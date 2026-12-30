#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    reason = "Bevy systems take many parameters with complex query types"
)]

//! Rub away sand with a finger so a hungry blob rolls down to eat every
//! little green critter.

mod dev;
mod game;
mod input;
mod level;
mod physics;
mod render;
mod sand;
mod sound;

use bevy::prelude::*;
use kit::fx::{Burst, Fx};

use game::{Event, Game};
use input::Input;
use sound::{Sfx, Sound};

fn main() {
    App::new()
        .add_plugins(kit::app::default_plugins(
            "Hungry Blobs",
            kit::dev::window_size(),
        ))
        .insert_resource(ClearColor(render::SKY))
        .insert_resource(Time::<Fixed>::from_hz(physics::TICKS as f64))
        .insert_resource(Game::new(&level::FIRST))
        .insert_resource(dev::Script::from_env())
        .insert_resource(dev::Dev(kit::dev::Shots::from_env()))
        .init_resource::<Input>()
        .init_resource::<Sfx>()
        .init_resource::<Fx>()
        .init_resource::<render::Mood>()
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
                render::draw_sand,
                render::draw_blob,
                render::draw_wobbles,
                render::draw_critters,
                render::draw_rock,
                render::draw_buttons,
                render::draw_hint,
                sound::play_sounds,
                kit::fx::spawn_bursts,
                kit::fx::update_particles,
            ),
        )
        .run();
}

/// One tick of the game, then show and sound what happened.
fn play(
    time: Res<Time>,
    mut script: ResMut<dev::Script>,
    mut input: ResMut<Input>,
    mut game: ResMut<Game>,
    mut mood: ResMut<render::Mood>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<Fx>,
    mut next_rub: Local<f32>,
    mut next_knock: Local<f32>,
) {
    if script.active() {
        script.play(&mut input, &game);
    }
    if std::mem::take(&mut input.restart) {
        game.restart();
        *mood = default();
        sfx.play(Sound::Restart);
    }
    let now = time.elapsed_secs();
    for event in game.tick(&std::mem::take(&mut input.strokes)) {
        match event {
            Event::Rub(p) => {
                if now >= *next_rub {
                    *next_rub = now + 0.08;
                    sfx.play(Sound::Rub);
                    fx.add(Burst {
                        count: 5,
                        size: 8.0,
                        drift: Vec2::new(0.0, -60.0),
                        ..Burst::puff(p, render::SAND)
                    });
                }
            }
            Event::Knock(p) => {
                if now >= *next_knock {
                    *next_knock = now + 0.35;
                    sfx.play(Sound::Knock);
                    fx.add(Burst::puff(p, render::ROCK_LIGHT));
                    mood.rock = 1.0;
                }
            }
            Event::Eat(p, n) => {
                sfx.play(Sound::Chomp(n - 1));
                fx.add(Burst::sparkle(p, render::CRITTER));
                fx.add(Burst::sparkle(p, kit::theme::GOLD));
                mood.chomp = 1.0;
            }
            Event::Win => {
                sfx.play(Sound::Win);
                let up = |x: f32| Vec2::new(x, 1.0);
                fx.add(Burst::cannon(Vec2::new(60.0, 120.0), up(0.5)));
                fx.add(Burst::cannon(Vec2::new(900.0, 120.0), up(-0.5)));
            }
        }
    }
}
