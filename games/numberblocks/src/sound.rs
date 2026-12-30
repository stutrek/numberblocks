//! Sound effects, synthesised at startup (no audio files to ship).
//! Systems call `Sfx::play`; a system drains the queue each frame.

use bevy::audio::Volume;
use bevy::prelude::*;
use kit::synth::{Wave, concat, mix, scale_note, source, tone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Jump,
    /// Collected a block; the pitch climbs with the new number.
    Collect(u32),
    Hurt,
    Reshape,
    Split,
    Merge,
    /// Can't do that.
    Nope,
    RayOn,
    Beep,
    BlastOff,
    Planet,
    Complete,
    Plate,
    /// A Terrible Two (or Octonaughty) being cheeky.
    Giggle,
    /// A crowd going "yay!" for a finished level.
    Cheer,
    /// A firework bursting.
    Pop,
    /// A checkpoint flag going up.
    Chime,
    /// A gold star, twinkling.
    Star,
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
    jump: Handle<AudioSource>,
    collect: Vec<Handle<AudioSource>>,
    hurt: Handle<AudioSource>,
    reshape: Handle<AudioSource>,
    split: Handle<AudioSource>,
    merge: Handle<AudioSource>,
    nope: Handle<AudioSource>,
    ray_on: Handle<AudioSource>,
    beep: Handle<AudioSource>,
    blast_off: Handle<AudioSource>,
    planet: Handle<AudioSource>,
    complete: Handle<AudioSource>,
    plate: Handle<AudioSource>,
    giggle: Handle<AudioSource>,
    cheer: Handle<AudioSource>,
    pop: Handle<AudioSource>,
    chime: Handle<AudioSource>,
    star: Handle<AudioSource>,
}

pub fn setup_sounds(mut commands: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    let mut add = |samples: Vec<f32>| assets.add(source(&samples));
    let note = |step: u32, secs: f32| {
        tone(
            Wave::Triangle,
            scale_note(step),
            scale_note(step),
            secs,
            0.5,
        )
    };
    let bank = SoundBank {
        jump: add(tone(Wave::Sine, 330.0, 660.0, 0.12, 0.35)),
        collect: (0..=40u32)
            .map(|n| add(concat(&[note(n + 4, 0.06), note(n + 7, 0.12)])))
            .collect(),
        hurt: add(mix(
            tone(Wave::Square, 420.0, 140.0, 0.28, 0.3),
            tone(Wave::Noise, 0.0, 0.0, 0.18, 0.15),
        )),
        reshape: add(tone(Wave::Triangle, 520.0, 780.0, 0.09, 0.45)),
        split: add(concat(&[
            tone(Wave::Sine, 700.0, 400.0, 0.07, 0.4),
            tone(Wave::Sine, 500.0, 300.0, 0.07, 0.4),
        ])),
        merge: add(concat(&[
            tone(Wave::Sine, 300.0, 500.0, 0.07, 0.4),
            tone(Wave::Sine, 450.0, 750.0, 0.09, 0.4),
        ])),
        nope: add(tone(Wave::Square, 180.0, 150.0, 0.15, 0.25)),
        ray_on: add(mix(
            tone(Wave::Sine, 392.0, 523.0, 0.3, 0.3),
            tone(Wave::Sine, 523.0, 659.0, 0.3, 0.2),
        )),
        beep: add(tone(Wave::Square, 880.0, 880.0, 0.09, 0.25)),
        blast_off: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 1.4, 0.4),
            tone(Wave::Sine, 80.0, 220.0, 1.4, 0.4),
        )),
        planet: add(concat(&[
            note(7, 0.1),
            note(9, 0.1),
            note(11, 0.1),
            note(14, 0.25),
        ])),
        complete: add(concat(&[
            note(7, 0.12),
            note(9, 0.12),
            note(11, 0.12),
            note(14, 0.12),
            note(11, 0.1),
            note(14, 0.4),
        ])),
        plate: add(tone(Wave::Triangle, 300.0, 200.0, 0.1, 0.4)),
        // "Hee hee hee!", each one a little higher.
        giggle: add(concat(&[
            tone(Wave::Triangle, 900.0, 1250.0, 0.07, 0.35),
            tone(Wave::Sine, 0.0, 0.0, 0.03, 0.0),
            tone(Wave::Triangle, 980.0, 1350.0, 0.07, 0.35),
            tone(Wave::Sine, 0.0, 0.0, 0.03, 0.0),
            tone(Wave::Triangle, 1060.0, 1500.0, 0.1, 0.35),
        ])),
        // A rush of noise like clapping, under two rising "yay!"s.
        cheer: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 1.1, 0.16),
            concat(&[
                tone(Wave::Triangle, 520.0, 880.0, 0.22, 0.4),
                tone(Wave::Sine, 0.0, 0.0, 0.05, 0.0),
                tone(Wave::Triangle, 620.0, 1180.0, 0.4, 0.4),
            ]),
        )),
        pop: add(mix(
            tone(Wave::Noise, 0.0, 0.0, 0.1, 0.35),
            tone(Wave::Sine, 900.0, 180.0, 0.16, 0.3),
        )),
        chime: add(concat(&[note(14, 0.09), note(16, 0.09), note(18, 0.3)])),
        star: add(concat(&[
            note(14, 0.06),
            note(16, 0.06),
            note(18, 0.06),
            note(21, 0.35),
        ])),
    };
    commands.insert_resource(bank);
}

pub fn play_sounds(mut commands: Commands, mut sfx: ResMut<Sfx>, bank: Res<SoundBank>) {
    for s in sfx.0.drain(..) {
        let handle = match s {
            Sound::Jump => &bank.jump,
            Sound::Collect(n) => &bank.collect[(n as usize).min(bank.collect.len() - 1)],
            Sound::Hurt => &bank.hurt,
            Sound::Reshape => &bank.reshape,
            Sound::Split => &bank.split,
            Sound::Merge => &bank.merge,
            Sound::Nope => &bank.nope,
            Sound::RayOn => &bank.ray_on,
            Sound::Beep => &bank.beep,
            Sound::BlastOff => &bank.blast_off,
            Sound::Planet => &bank.planet,
            Sound::Complete => &bank.complete,
            Sound::Plate => &bank.plate,
            Sound::Giggle => &bank.giggle,
            Sound::Cheer => &bank.cheer,
            Sound::Pop => &bank.pop,
            Sound::Chime => &bank.chime,
            Sound::Star => &bank.star,
        };
        commands.spawn((
            AudioPlayer(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.6)),
        ));
    }
}
