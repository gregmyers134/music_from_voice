//! Turning numbers into the words and figures the window shows.
//!
//! Kept apart from the drawing code so that it can be tested without a
//! window.

use std::time::Duration;

use devices::{SessionInfo, Snapshot};
use engine::{Reading, midi_to_hz, note_name};

/// The quietest level the meter and the sensitivity slider show, in
/// decibels below the loudest signal the microphone can deliver.
pub const QUIETEST_DB: f32 = -70.0;

/// A note's name with its octave, for example "A4".
pub fn note_text(note: u8) -> String {
    let (name, octave) = note_name(note);
    format!("{name}{octave}")
}

/// How far a pitch is from a note, in hundredths of a semitone. Positive is
/// sharp (too high).
pub fn cents_from_note(hz: f32, note: u8) -> f32 {
    1200.0 * (hz / midi_to_hz(f32::from(note))).log2()
}

/// What the voice is doing, for the line under the big note name.
pub fn pitch_text(reading: &Reading) -> String {
    match (reading.hz, reading.note) {
        (Some(hz), Some(note)) => {
            let cents = cents_from_note(hz, note).round();
            let tuning = if cents == 0.0 {
                "in tune".to_string()
            } else if cents > 0.0 {
                format!("{cents:.0} cents sharp")
            } else {
                format!("{:.0} cents flat", -cents)
            };
            format!("{hz:.1} Hz, {tuning}")
        }
        (Some(hz), None) => format!("{hz:.1} Hz"),
        (None, _) => "no pitch heard".to_string(),
    }
}

/// A level from 0 to 1 as decibels: 1 is 0 dB, and each halving is about
/// 6 dB less. Loudness is shown this way because hearing works in ratios.
pub fn decibels(level: f32) -> f32 {
    if level <= 0.0 {
        f32::NEG_INFINITY
    } else {
        20.0 * level.log10()
    }
}

/// The other way: decibels as a level from 0 to 1.
pub fn level_from_decibels(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// How much of the level meter to fill, from 0 to 1.
pub fn meter_fraction(level: f32) -> f32 {
    ((decibels(level) - QUIETEST_DB) / -QUIETEST_DB).clamp(0.0, 1.0)
}

fn milliseconds(frames: u32, sample_rate: u32) -> f32 {
    1000.0 * frames as f32 / sample_rate as f32
}

fn frames_text(frames: u32, sample_rate: u32) -> String {
    format!(
        "{frames} frames ({:.1} ms)",
        milliseconds(frames, sample_rate)
    )
}

fn delay_text(delay: Option<Duration>) -> String {
    match delay {
        Some(delay) => format!("{:.1} ms", delay.as_secs_f64() * 1000.0),
        None => "not reported".to_string(),
    }
}

fn percent(share: f32) -> String {
    format!("{:.1}%", share * 100.0)
}

/// The figures under "Audio health": a label and a value on each line.
pub fn health_lines(seen: &Snapshot, info: &SessionInfo) -> Vec<(&'static str, String)> {
    let rate = info.sample_rate;
    let dropouts = seen.late_blocks + seen.input_gaps + seen.system_dropouts;
    vec![
        ("Microphone", info.input_name.clone()),
        ("Output", info.output_name.clone()),
        ("Sample rate", format!("{rate} Hz")),
        (
            "Microphone block",
            frames_text(seen.largest_input_block, rate),
        ),
        ("Output block", frames_text(seen.largest_output_block, rate)),
        (
            "Processor load",
            match seen.average_load {
                Some(load) => format!(
                    "{} average, {} at worst",
                    percent(load),
                    percent(seen.peak_load)
                ),
                None => "no audio yet".to_string(),
            },
        ),
        (
            "Dropouts",
            format!(
                "{dropouts} ({} late blocks, {} microphone gaps, {} reported by the system)",
                seen.late_blocks, seen.input_gaps, seen.system_dropouts
            ),
        ),
        (
            "Microphone audio skipped",
            format!(
                "{} times to keep the delay short, {} times for lack of room",
                seen.input_skips, seen.input_overflows
            ),
        ),
        (
            "Delay added between microphone and output",
            frames_text(seen.waiting_frames, rate),
        ),
        (
            "Hardware delay, as the system reports it",
            format!(
                "microphone {}, output {}",
                delay_text(seen.input_delay),
                delay_text(seen.output_delay)
            ),
        ),
        (
            "Faults",
            format!(
                "{} events lost, {} other stream errors",
                seen.events_lost, seen.other_errors
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_written_with_their_octave() {
        assert_eq!(note_text(69), "A4");
        assert_eq!(note_text(61), "C#4");
        assert_eq!(note_text(40), "E2");
    }

    #[test]
    fn cents_are_measured_from_the_note() {
        assert_eq!(cents_from_note(440.0, 69), 0.0);
        // One semitone up is 100 cents.
        assert!((cents_from_note(466.164, 69) - 100.0).abs() < 0.01);
        assert!((cents_from_note(880.0, 69) - 1200.0).abs() < 0.01);
        assert!(cents_from_note(435.0, 69) < 0.0);
    }

    #[test]
    fn the_pitch_line_says_how_far_off_the_note_the_voice_is() {
        let reading = |hz, note| Reading {
            hz,
            note,
            level: 0.1,
        };
        assert_eq!(
            pitch_text(&reading(Some(440.0), Some(69))),
            "440.0 Hz, in tune"
        );
        assert_eq!(
            pitch_text(&reading(Some(445.0), Some(69))),
            "445.0 Hz, 20 cents sharp"
        );
        assert_eq!(
            pitch_text(&reading(Some(435.0), Some(69))),
            "435.0 Hz, 20 cents flat"
        );
        assert_eq!(pitch_text(&reading(Some(300.0), None)), "300.0 Hz");
        assert_eq!(pitch_text(&reading(None, Some(69))), "no pitch heard");
    }

    #[test]
    fn decibels_and_levels_convert_both_ways() {
        assert_eq!(decibels(1.0), 0.0);
        assert!((decibels(0.5) + 6.02).abs() < 0.01);
        assert_eq!(decibels(0.0), f32::NEG_INFINITY);
        assert!((level_from_decibels(-20.0) - 0.1).abs() < 1e-6);
        assert!((decibels(level_from_decibels(-46.0)) + 46.0).abs() < 1e-4);
    }

    #[test]
    fn the_meter_runs_from_the_quietest_level_to_full() {
        assert_eq!(meter_fraction(0.0), 0.0);
        assert_eq!(meter_fraction(level_from_decibels(-90.0)), 0.0);
        assert!((meter_fraction(level_from_decibels(-35.0)) - 0.5).abs() < 1e-4);
        assert_eq!(meter_fraction(1.0), 1.0);
        assert_eq!(meter_fraction(4.0), 1.0);
    }

    #[test]
    fn the_health_lines_show_the_figures_the_owner_measures() {
        let info = SessionInfo {
            input_name: "Built-in Microphone".to_string(),
            output_name: "Headphones".to_string(),
            sample_rate: 48_000,
            input_channels: 1,
            output_channels: 2,
            buffer_frames: Some(128),
        };
        let seen = Snapshot {
            average_load: Some(0.031),
            peak_load: 0.25,
            late_blocks: 1,
            input_gaps: 2,
            system_dropouts: 3,
            waiting_frames: 128,
            largest_input_block: 128,
            largest_output_block: 128,
            output_delay: Some(Duration::from_micros(7_300)),
            ..Snapshot::default()
        };
        let lines = health_lines(&seen, &info);
        let value = |label: &str| {
            let (_, value) = lines.iter().find(|(l, _)| *l == label).unwrap();
            value.as_str()
        };
        assert_eq!(value("Output block"), "128 frames (2.7 ms)");
        assert_eq!(value("Processor load"), "3.1% average, 25.0% at worst");
        assert_eq!(
            value("Dropouts"),
            "6 (1 late blocks, 2 microphone gaps, 3 reported by the system)"
        );
        assert_eq!(
            value("Delay added between microphone and output"),
            "128 frames (2.7 ms)"
        );
        assert_eq!(
            value("Hardware delay, as the system reports it"),
            "microphone not reported, output 7.3 ms"
        );
    }
}
