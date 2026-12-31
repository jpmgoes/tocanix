//! Small, original UI sounds. Construct once, then let AppKit play asynchronously.
use objc2::{AnyThread, rc::Retained};
use objc2_app_kit::NSSound;
use objc2_foundation::NSData;
use std::{
    f32::consts::TAU,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Tap,
    Press,
    Switch,
    Ready,
    Close,
    Confirm,
    Warning,
}

const ALL: [Cue; 7] = [
    Cue::Tap,
    Cue::Press,
    Cue::Switch,
    Cue::Ready,
    Cue::Close,
    Cue::Confirm,
    Cue::Warning,
];
const RATE: u32 = 48000;

impl Cue {
    fn waveform(self) -> Vec<u8> {
        // Milliseconds, initial and final resonance, peak gain, impact noise.
        let (ms, start, end, gain, noise) = match self {
            Self::Tap => (41, 960., 630., 0.095, 0.36),
            Self::Press => (66, 565., 278., 0.15, 0.27),
            Self::Switch => (74, 480., 865., 0.12, 0.12),
            Self::Ready => (193, 490., 1130., 0.115, 0.03),
            Self::Close => (148, 630., 228., 0.11, 0.05),
            Self::Confirm => (106, 843., 1075., 0.105, 0.08),
            Self::Warning => (226, 376., 235., 0.15, 0.10),
        };
        let frames = RATE * ms / 1000;
        let bytes = frames * 2;
        let mut wave = Vec::with_capacity(44 + bytes as usize);
        wave.extend(b"RIFF");
        wave.extend((36 + bytes).to_le_bytes());
        wave.extend(b"WAVEfmt ");
        wave.extend(16u32.to_le_bytes());
        wave.extend([1, 0, 1, 0]); // PCM mono
        wave.extend(RATE.to_le_bytes());
        wave.extend((RATE * 2).to_le_bytes());
        wave.extend([2, 0, 16, 0]);
        wave.extend(b"data");
        wave.extend(bytes.to_le_bytes());

        let mut seed = 421u32;
        for i in 0..frames {
            let t = i as f32 / RATE as f32;
            let t = if matches!(self, Self::Warning) {
                t % 0.113
            } else {
                t
            };
            let length = if matches!(self, Self::Warning) {
                0.113
            } else {
                ms as f32 / 1000.
            };
            let x = t / length;
            let phase = TAU * t * (start + (end - start) * x * 0.5);
            let attack = if noise > 0.2 { 0.0008 } else { 0.004 };
            let envelope = (t / attack).min(1.) * (1. - x).powi(3);
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let grit = (seed as f32 / u32::MAX as f32 * 2. - 1.) * noise;
            let transient = (grit + 0.34 * (phase * 2.73).sin()) * (-t * 175.).exp();
            let value = (phase.sin() + transient) * envelope * gain;
            wave.extend(((value * i16::MAX as f32) as i16).to_le_bytes());
        }
        wave
    }
    fn load(self) -> Option<Retained<NSSound>> {
        NSSound::initWithData(NSSound::alloc(), &NSData::with_bytes(&self.waveform()))
    }
}

pub struct Sounds {
    bank: [Option<Retained<NSSound>>; ALL.len()],
    last_warning: Option<Instant>,
}

impl Sounds {
    pub fn new() -> Self {
        Self {
            bank: ALL.map(Cue::load),
            last_warning: None,
        }
    }

    pub fn play(&mut self, cue: Cue) {
        if matches!(cue, Cue::Warning) {
            if self
                .last_warning
                .is_some_and(|t| t.elapsed() < Duration::from_millis(850))
            {
                return;
            }
            self.last_warning = Some(Instant::now());
        }
        if let Some(sound) = &self.bank[cue as usize]
            && !sound.isPlaying()
        {
            sound.play();
        }
    }

    pub fn silence(&self) {
        for sound in self.bank.iter().flatten() {
            if sound.isPlaying() {
                sound.stop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_effects_decode_in_appkit_and_have_headroom() {
        for (index, cue) in ALL.into_iter().enumerate() {
            assert_eq!(cue as usize, index);
            let wave = cue.waveform();
            let samples = wave[44..]
                .chunks_exact(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
                .collect::<Vec<_>>();
            assert_eq!(samples[0], 0);
            assert_eq!(samples.last(), Some(&0));
            assert!((1700..9000).contains(samples.iter().max().unwrap()));
            let sound = cue.load().expect("AppKit should decode PCM");
            assert!((sound.duration() - samples.len() as f64 / RATE as f64).abs() < 0.001);
            assert!(sound.duration() < 0.25);
        }
    }
    #[test]
    #[ignore = "Plays a brief UI effect on the output device"]
    fn native_playback_and_mute() {
        let mut sounds = Sounds::new();
        sounds.play(Cue::Ready);
        let ready = sounds.bank[Cue::Ready as usize].as_ref().unwrap();
        assert!(ready.isPlaying());
        std::thread::sleep(Duration::from_millis(90));
        sounds.silence();
        assert!(!ready.isPlaying());
    }
}
