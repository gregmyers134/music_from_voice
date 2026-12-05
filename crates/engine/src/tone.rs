//! Sound: the plain tone the walking skeleton plays.
//!
//! One sine wave at the pitch of the current note. It stands in for the
//! instruments of `SND`, which come later.

use crate::pitch::midi_to_hz;

/// How long the tone takes to fade in or out. Starting or stopping a wave
/// abruptly makes a click; a few milliseconds of fade removes it.
const FADE_SECONDS: f32 = 0.005;

pub struct Tone {
    sample_rate: f32,
    /// Where in its cycle the wave is, from 0 to 1.
    phase: f64,
    /// How far the phase moves each sample.
    phase_step: f64,
    /// Whether a note is sounding.
    sounding: bool,
    /// The loudness asked for, from 0 to 1.
    level: f32,
    /// The loudness right now, which moves towards the one asked for.
    gain: f32,
    /// The most the loudness may move in one sample.
    gain_step: f32,
}

impl Tone {
    pub fn new(sample_rate: u32, level: f32) -> Self {
        let sample_rate = sample_rate as f32;
        Self {
            sample_rate,
            phase: 0.0,
            phase_step: 0.0,
            sounding: false,
            level,
            gain: 0.0,
            gain_step: 1.0 / (FADE_SECONDS * sample_rate),
        }
    }

    /// Starts a note, or moves to a new one. The wave carries on from where
    /// it was in its cycle, so a change of note does not click.
    pub fn start(&mut self, note: u8) {
        self.phase_step = f64::from(midi_to_hz(f32::from(note)) / self.sample_rate);
        self.sounding = true;
    }

    pub fn stop(&mut self) {
        self.sounding = false;
    }

    pub fn set_level(&mut self, level: f32) {
        self.level = level.clamp(0.0, 1.0);
    }

    /// The next sample of output.
    pub fn next_sample(&mut self) -> f32 {
        let wanted = if self.sounding { self.level } else { 0.0 };
        self.gain += (wanted - self.gain).clamp(-self.gain_step, self.gain_step);
        if self.gain <= 0.0 {
            // Silent: keep the output at exactly zero.
            return 0.0;
        }
        let sample = (self.phase * std::f64::consts::TAU).sin() as f32 * self.gain;
        self.phase += self.phase_step;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_until_a_note_starts_and_silent_again_after_it_stops() {
        let mut tone = Tone::new(48_000, 0.5);
        assert!((0..100).all(|_| tone.next_sample() == 0.0));
        tone.start(69);
        let playing: Vec<f32> = (0..4_800).map(|_| tone.next_sample()).collect();
        assert!(playing.iter().any(|s| s.abs() > 0.4));
        tone.stop();
        let fading: Vec<f32> = (0..480).map(|_| tone.next_sample()).collect();
        assert_eq!(fading.last(), Some(&0.0));
        assert!((0..100).all(|_| tone.next_sample() == 0.0));
    }

    #[test]
    fn never_louder_than_its_level() {
        let mut tone = Tone::new(44_100, 0.25);
        tone.start(40);
        assert!((0..44_100).all(|_| tone.next_sample().abs() <= 0.25));
    }

    /// Starting, changing and stopping a note must not make a click. A click
    /// is a jump between neighbouring samples far larger than the wave itself
    /// ever makes.
    #[test]
    fn no_jump_when_a_note_starts_changes_or_stops() {
        let sample_rate = 48_000;
        let mut tone = Tone::new(sample_rate, 1.0);
        let mut output = Vec::new();
        tone.start(60);
        output.extend((0..3_333).map(|_| tone.next_sample()));
        tone.start(84);
        output.extend((0..3_333).map(|_| tone.next_sample()));
        tone.stop();
        output.extend((0..3_333).map(|_| tone.next_sample()));

        // The steepest a full-level C6 sine gets, plus the fade's own step.
        let steepest = std::f32::consts::TAU * midi_to_hz(84.0) / sample_rate as f32;
        let fade_step = 1.0 / (FADE_SECONDS * sample_rate as f32);
        let largest_jump = output
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f32::max);
        assert!(
            largest_jump <= steepest + fade_step,
            "jump of {largest_jump} between samples"
        );
    }
}
