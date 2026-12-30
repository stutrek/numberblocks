//! Sounds made from scratch, so there are no audio files to ship: build
//! samples with `tone`, `concat` and `mix`, then turn them into a `source`.

use std::f32::consts::TAU;

use bevy::audio::AudioSource;

use crate::rng::XorShift;

const RATE: u32 = 22_050;

/// One note of a C major scale, counting up from middle C.
pub fn scale_note(step: u32) -> f32 {
    const MAJOR: [u32; 7] = [0, 2, 4, 5, 7, 9, 11];
    let octave = step / 7;
    let semis = MAJOR[(step % 7) as usize] + 12 * octave;
    261.63 * 2f32.powf(semis as f32 / 12.0)
}

#[derive(Clone, Copy)]
pub enum Wave {
    Sine,
    Square,
    Triangle,
    Noise,
}

/// A note sliding from `f0` to `f1` Hz over `secs`, with a quick attack and fade.
pub fn tone(wave: Wave, f0: f32, f1: f32, secs: f32, vol: f32) -> Vec<f32> {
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

/// One after another.
pub fn concat(parts: &[Vec<f32>]) -> Vec<f32> {
    parts.iter().flatten().copied().collect()
}

/// Both at once.
pub fn mix(a: Vec<f32>, b: Vec<f32>) -> Vec<f32> {
    let n = a.len().max(b.len());
    (0..n)
        .map(|i| a.get(i).unwrap_or(&0.0) + b.get(i).unwrap_or(&0.0))
        .collect()
}

/// 16-bit mono WAV bytes.
pub fn wav(samples: &[f32]) -> Vec<u8> {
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

/// Samples as a sound Bevy can play.
pub fn source(samples: &[f32]) -> AudioSource {
    AudioSource {
        bytes: wav(samples).into(),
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
