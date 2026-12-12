//! Sound effects, synthesised at startup (no audio files to ship).
//! Systems call `Sfx::play`; a system drains the queue each frame.

use std::f32::consts::TAU;

use bevy::audio::Volume;
use bevy::prelude::*;

use crate::util::XorShift;

const RATE: u32 = 22_050;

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

/// One note of a C major scale, counting up from middle C.
fn scale_note(step: u32) -> f32 {
    const MAJOR: [u32; 7] = [0, 2, 4, 5, 7, 9, 11];
    let octave = step / 7;
    let semis = MAJOR[(step % 7) as usize] + 12 * octave;
    261.63 * 2f32.powf(semis as f32 / 12.0)
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Square,
    Triangle,
    Noise,
}

/// A note sliding from `f0` to `f1` Hz over `secs`, with a quick attack and fade.
fn tone(wave: Wave, f0: f32, f1: f32, secs: f32, vol: f32) -> Vec<f32> {
    let n = (secs * RATE as f32) as usize;
    let mut phase = 0.0f32;
    let mut rng = XorShift::new(0x1234_5678);
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let f = f0 + (f1 - f0) * t;
            phase = (phase + f / RATE as f32).fract();
            let s = match wave {
                Wave::Sine => (phase * TAU).sin(),
                Wave::Square => {
                    if phase < 0.5 {
                        0.6
                    } else {
                        -0.6
                    }
                }
                Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
                Wave::Noise => rng.signed(),
            };
            let env = (t * 40.0).min(1.0) * (1.0 - t).powf(1.5);
            s * env * vol
        })
        .collect()
}

fn concat(parts: &[Vec<f32>]) -> Vec<f32> {
    parts.iter().flatten().copied().collect()
}

fn mix(a: Vec<f32>, b: Vec<f32>) -> Vec<f32> {
    let n = a.len().max(b.len());
    (0..n)
        .map(|i| a.get(i).unwrap_or(&0.0) + b.get(i).unwrap_or(&0.0))
        .collect()
}

/// 16-bit mono WAV bytes.
fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 30_000.0) as i16).to_le_bytes());
    }
    out
}

pub fn setup_sounds(mut commands: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    let mut add = |samples: Vec<f32>| {
        assets.add(AudioSource {
            bytes: wav(&samples).into(),
        })
    };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_is_valid() {
        let w = wav(&tone(Wave::Sine, 440.0, 440.0, 0.1, 0.5));
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        let data_len = u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize;
        assert_eq!(w.len(), 44 + data_len);
    }

    #[test]
    fn scale_climbs() {
        assert!((scale_note(0) - 261.63).abs() < 0.01);
        assert!(scale_note(7) > scale_note(6));
        assert!((scale_note(7) - 523.26).abs() < 0.1);
    }
}
