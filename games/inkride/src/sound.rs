//! Sound effects, made at startup (there are no audio files). Systems call
//! `Sfx::play`, and `play_sounds` empties the queue each frame.

use std::collections::HashMap;

use bevy::audio::Volume;
use bevy::prelude::*;
use kit::synth::{Wave, concat, mix, scale_note, source, tone};

/// How many notes the tune has before it starts to repeat.
const NOTES: usize = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// The ink reached a treat: writing plays a tune.
    Note(usize),
    /// Ate one.
    Munch(usize),
    Pop,
    /// Not there.
    No,
    Dry,
    Whee,
    Flip,
    Bounce,
    Hop,
    Rattle,
    /// Missed some.
    Huh,
    Word,
    Win,
    Tap,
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
pub struct SoundBank(HashMap<Sound, Handle<AudioSource>>);

pub fn setup_sounds(mut commands: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    /// Five notes to an octave, so any run of them sounds like a tune.
    const SWEET: [u32; 5] = [0, 1, 2, 4, 5];
    let note = |i: usize, secs: f32, vol: f32| {
        let f = scale_note(SWEET[i % 5] + 7 * (i / 5) as u32);
        tone(Wave::Triangle, f, f, secs, vol)
    };
    let mut bank = HashMap::new();
    let mut add = |s: Sound, samples: Vec<f32>| {
        bank.insert(s, assets.add(source(&samples)));
    };
    for i in 0..NOTES {
        add(Sound::Note(i), note(i, 0.28, 0.4));
        let bite = tone(Wave::Sine, 420.0, 200.0, 0.06, 0.35);
        add(Sound::Munch(i), mix(bite, note(i, 0.16, 0.35)));
    }
    add(
        Sound::Pop,
        mix(
            tone(Wave::Noise, 0.0, 0.0, 0.05, 0.4),
            tone(Wave::Sine, 700.0, 1100.0, 0.14, 0.45),
        ),
    );
    add(
        Sound::No,
        concat(&[
            tone(Wave::Triangle, 220.0, 200.0, 0.11, 0.5),
            tone(Wave::Triangle, 180.0, 160.0, 0.16, 0.5),
        ]),
    );
    add(Sound::Dry, tone(Wave::Triangle, 400.0, 130.0, 0.35, 0.4));
    add(Sound::Whee, tone(Wave::Sine, 380.0, 900.0, 0.35, 0.4));
    add(Sound::Flip, tone(Wave::Sine, 500.0, 1050.0, 0.22, 0.35));
    add(
        Sound::Bounce,
        concat(&[
            tone(Wave::Triangle, 150.0, 520.0, 0.14, 0.6),
            tone(Wave::Triangle, 420.0, 560.0, 0.08, 0.3),
        ]),
    );
    add(Sound::Hop, tone(Wave::Sine, 300.0, 640.0, 0.16, 0.35));
    add(
        Sound::Rattle,
        concat(&[
            tone(Wave::Triangle, 300.0, 260.0, 0.04, 0.25),
            tone(Wave::Triangle, 240.0, 210.0, 0.04, 0.25),
        ]),
    );
    add(
        Sound::Huh,
        concat(&[
            tone(Wave::Triangle, 170.0, 150.0, 0.12, 0.5),
            tone(Wave::Triangle, 160.0, 290.0, 0.2, 0.5),
        ]),
    );
    let run = |steps: &[usize]| {
        concat(
            &steps
                .iter()
                .map(|&i| note(i, 0.13, 0.5))
                .collect::<Vec<_>>(),
        )
    };
    add(Sound::Word, run(&[5, 7, 10]));
    add(
        Sound::Win,
        concat(&[run(&[5, 7, 8, 10, 8]), note(10, 0.5, 0.5)]),
    );
    add(Sound::Tap, tone(Wave::Sine, 300.0, 620.0, 0.16, 0.35));
    commands.insert_resource(SoundBank(bank));
}

pub fn play_sounds(mut commands: Commands, mut sfx: ResMut<Sfx>, bank: Res<SoundBank>) {
    for s in sfx.0.drain(..) {
        // The tune climbs, then carries on round its top octave.
        let round = |n: usize| if n < NOTES { n } else { NOTES - 5 + n % 5 };
        let s = match s {
            Sound::Note(n) => Sound::Note(round(n)),
            Sound::Munch(n) => Sound::Munch(round(n)),
            s => s,
        };
        commands.spawn((
            AudioPlayer(bank.0[&s].clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.6)),
        ));
    }
}
