//! Sound effects, made at startup (there are no audio files). Systems call
//! `Sfx::play`, and `play_sounds` empties the queue each frame.

use bevy::audio::Volume;
use bevy::prelude::*;
use kit::synth::{Wave, concat, mix, scale_note, source, tone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// Sand being rubbed away.
    Rub,
    /// Rock can't be rubbed away.
    Knock,
    /// Ate a critter; higher for each one.
    Chomp(usize),
    Win,
    /// A button.
    Tap,
    /// A trampoline.
    Boing,
    /// Now big enough to smash things.
    Strong,
    Smash,
    /// A balloon bursting.
    Pop,
    /// A boulder waking up: "huh?"
    Huh,
    Splash,
    /// Water running.
    Gurgle,
    /// Clay can't be rubbed away.
    Squelch,
    /// Clay melting.
    Melt,
    /// A worm eating.
    Munch,
    /// Bones knocking together.
    Rattle,
    /// A dinosaur waking up.
    Roar,
    Stomp,
}

#[derive(Resource, Default)]
pub struct Sfx(Vec<Sound>);

impl Sfx {
    pub fn play(&mut self, s: Sound) {
        if !self.0.contains(&s) {
            self.0.push(s);
        }
    }
}

#[derive(Resource)]
pub struct SoundBank {
    rub: Handle<AudioSource>,
    knock: Handle<AudioSource>,
    chomp: Vec<Handle<AudioSource>>,
    win: Handle<AudioSource>,
    tap: Handle<AudioSource>,
    boing: Handle<AudioSource>,
    strong: Handle<AudioSource>,
    smash: Handle<AudioSource>,
    pop: Handle<AudioSource>,
    huh: Handle<AudioSource>,
    splash: Handle<AudioSource>,
    gurgle: Handle<AudioSource>,
    squelch: Handle<AudioSource>,
    melt: Handle<AudioSource>,
    munch: Handle<AudioSource>,
    rattle: Handle<AudioSource>,
    roar: Handle<AudioSource>,
    stomp: Handle<AudioSource>,
}

pub fn setup_sounds(mut commands: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    let mut add = |samples: Vec<f32>| assets.add(source(&samples));
    let note = |step: u32, secs: f32| {
        let f = scale_note(step);
        tone(Wave::Triangle, f, f, secs, 0.5)
    };
    let bank = SoundBank {
        rub: add(tone(Wave::Noise, 0.0, 0.0, 0.12, 0.09)),
        knock: add(concat(&[
            tone(Wave::Sine, 190.0, 120.0, 0.08, 0.7),
            tone(Wave::Sine, 170.0, 100.0, 0.1, 0.6),
        ])),
        chomp: (0..8)
            .map(|n| {
                add(concat(&[
                    mix(
                        tone(Wave::Noise, 0.0, 0.0, 0.07, 0.25),
                        tone(Wave::Sine, 420.0, 180.0, 0.07, 0.4),
                    ),
                    note(4 + n * 2, 0.08),
                    note(7 + n * 2, 0.16),
                ]))
            })
            .collect(),
        win: add(concat(&[
            // Let the last chomp finish first.
            tone(Wave::Sine, 0.0, 0.0, 0.35, 0.0),
            note(7, 0.12),
            note(9, 0.12),
            note(11, 0.12),
            note(14, 0.12),
            note(11, 0.1),
            note(14, 0.45),
        ])),
        tap: add(tone(Wave::Sine, 300.0, 620.0, 0.16, 0.35)),
        // Up, then wobbling like a spring.
        boing: add(concat(&[
            tone(Wave::Triangle, 140.0, 520.0, 0.14, 0.6),
            tone(Wave::Triangle, 420.0, 560.0, 0.07, 0.4),
            tone(Wave::Triangle, 440.0, 580.0, 0.07, 0.28),
            tone(Wave::Triangle, 460.0, 600.0, 0.09, 0.18),
        ])),
        strong: add(concat(&[
            tone(Wave::Sine, 0.0, 0.0, 0.25, 0.0),
            tone(Wave::Triangle, 200.0, 420.0, 0.16, 0.5),
            tone(Wave::Triangle, 300.0, 840.0, 0.3, 0.5),
        ])),
        smash: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 0.45, 0.45),
            tone(Wave::Sine, 170.0, 50.0, 0.4, 0.7),
        )),
        pop: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 0.05, 0.4),
            tone(Wave::Sine, 700.0, 250.0, 0.09, 0.5),
        )),
        huh: add(concat(&[
            tone(Wave::Triangle, 170.0, 150.0, 0.12, 0.5),
            tone(Wave::Triangle, 160.0, 290.0, 0.2, 0.5),
        ])),
        splash: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 0.3, 0.22),
            concat(&[
                tone(Wave::Sine, 260.0, 120.0, 0.1, 0.5),
                tone(Wave::Sine, 300.0, 700.0, 0.12, 0.35),
            ]),
        )),
        squelch: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 0.12, 0.1),
            tone(Wave::Sine, 130.0, 260.0, 0.14, 0.6),
        )),
        melt: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 0.7, 0.08),
            tone(Wave::Sine, 320.0, 110.0, 0.7, 0.35),
        )),
        munch: add(concat(&[
            tone(Wave::Noise, 0.0, 0.0, 0.03, 0.16),
            tone(Wave::Sine, 360.0, 240.0, 0.05, 0.25),
        ])),
        rattle: add(concat(&[
            tone(Wave::Triangle, 900.0, 820.0, 0.03, 0.3),
            tone(Wave::Sine, 0.0, 0.0, 0.03, 0.0),
            tone(Wave::Triangle, 1100.0, 980.0, 0.03, 0.3),
            tone(Wave::Sine, 0.0, 0.0, 0.02, 0.0),
            tone(Wave::Triangle, 800.0, 740.0, 0.04, 0.3),
        ])),
        // Friendly: a yawn that goes up at the end.
        roar: add(concat(&[
            tone(Wave::Triangle, 150.0, 210.0, 0.25, 0.55),
            tone(Wave::Triangle, 210.0, 170.0, 0.15, 0.55),
            tone(Wave::Triangle, 180.0, 400.0, 0.22, 0.5),
        ])),
        stomp: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 0.12, 0.25),
            tone(Wave::Sine, 120.0, 45.0, 0.28, 0.9),
        )),
        // Little bubbles, each rising.
        gurgle: add(concat(&[
            tone(Wave::Sine, 260.0, 420.0, 0.06, 0.16),
            tone(Wave::Sine, 340.0, 560.0, 0.05, 0.12),
            tone(Wave::Sine, 220.0, 380.0, 0.07, 0.16),
        ])),
    };
    commands.insert_resource(bank);
}

pub fn play_sounds(mut commands: Commands, mut sfx: ResMut<Sfx>, bank: Res<SoundBank>) {
    for s in sfx.0.drain(..) {
        let handle = match s {
            Sound::Rub => &bank.rub,
            Sound::Knock => &bank.knock,
            Sound::Chomp(n) => &bank.chomp[n.min(bank.chomp.len() - 1)],
            Sound::Win => &bank.win,
            Sound::Tap => &bank.tap,
            Sound::Boing => &bank.boing,
            Sound::Strong => &bank.strong,
            Sound::Smash => &bank.smash,
            Sound::Pop => &bank.pop,
            Sound::Huh => &bank.huh,
            Sound::Splash => &bank.splash,
            Sound::Gurgle => &bank.gurgle,
            Sound::Squelch => &bank.squelch,
            Sound::Melt => &bank.melt,
            Sound::Munch => &bank.munch,
            Sound::Rattle => &bank.rattle,
            Sound::Roar => &bank.roar,
            Sound::Stomp => &bank.stomp,
        };
        commands.spawn((
            AudioPlayer(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.6)),
        ));
    }
}
