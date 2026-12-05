//! The engine on generated tones: the right note, started and ended once,
//! whatever the block size. These are the engine's share of `PIT-1`,
//! `PIT-7` and `TEST-1`, and they report the figures for `LAT-2` and `PIT-6`,
//! which are provisional and so measured, not judged (`TEST-3`).

mod common;

use common::{median, milliseconds, run};
use engine::{Command, Engine, Event, midi_to_hz};
use test_support::{silence, tone};

const RATES: [u32; 2] = [44_100, 48_000];

/// A second of silence, a tone, and a second of silence.
fn one_note(hz: f64, sample_rate: u32, seconds: f64) -> (Vec<f32>, u64, u64) {
    let mut audio = silence(sample_rate, 1.0);
    let starts = audio.len() as u64;
    audio.extend(tone(hz, sample_rate, seconds));
    let stops = audio.len() as u64;
    audio.extend(silence(sample_rate, 1.0));
    (audio, starts, stops)
}

/// `PIT-1`: every note from E2 to C6 is heard as itself, once.
#[test]
fn every_note_from_e2_to_c6_is_heard_as_itself() {
    let mut low_note_delays = Vec::new();
    let mut high_note_delays = Vec::new();
    let mut ending_delays = Vec::new();

    for sample_rate in RATES {
        for note in 40..=84u8 {
            let hz = f64::from(midi_to_hz(f32::from(note)));
            let (audio, starts, stops) = one_note(hz, sample_rate, 0.5);
            let mut engine = Engine::new(sample_rate).unwrap();
            let (events, _) = run(&mut engine, &audio, 128);

            let [
                Event::NoteOn {
                    note: on,
                    at: on_at,
                },
                Event::NoteOff {
                    note: off,
                    at: off_at,
                },
            ] = events[..]
            else {
                panic!("note {note} at {sample_rate} Hz gave {events:?}");
            };
            assert_eq!((on, off), (note, note), "at {sample_rate} Hz");
            assert!(on_at > starts && off_at > stops);

            let delay = milliseconds(on_at - starts, sample_rate);
            if hz >= 150.0 {
                high_note_delays.push(delay);
            } else {
                low_note_delays.push(delay);
            }
            ending_delays.push(milliseconds(off_at - stops, sample_rate));
        }
    }

    println!(
        "LAT-2 (provisional, reported): median delay to a note starting is {:.1} ms at 150 Hz \
         and above (limit 25) and {:.1} ms below 150 Hz (limit 40)",
        median(&mut high_note_delays),
        median(&mut low_note_delays),
    );
    ending_delays.sort_by(f64::total_cmp);
    println!(
        "PIT-6 (provisional, reported): a note ends {:.1} ms after the tone stops at the median, \
         {:.1} ms at worst (limit 60)",
        ending_delays[ending_delays.len() / 2],
        ending_delays[ending_delays.len() - 1],
    );
}

/// `docs/architecture.md`, 4.2: the result must not depend on how the sound
/// card cuts the audio into blocks.
#[test]
fn the_block_size_does_not_change_the_result() {
    let sample_rate = 48_000;
    let mut audio = Vec::new();
    for hz in [110.0, 440.0, 261.63, 880.0] {
        audio.extend(silence(sample_rate, 0.1));
        audio.extend(tone(hz, sample_rate, 0.3));
    }
    audio.extend(silence(sample_rate, 0.2));

    let mut engine = Engine::new(sample_rate).unwrap();
    let (expected_events, expected_output) = run(&mut engine, &audio, audio.len());
    assert_eq!(expected_events.len(), 8, "{expected_events:?}");

    for block in [1, 64, 127, 128, 139, 480, 4_096] {
        let mut engine = Engine::new(sample_rate).unwrap();
        let (events, output) = run(&mut engine, &audio, block);
        assert_eq!(events, expected_events, "events with blocks of {block}");
        assert!(output == expected_output, "output with blocks of {block}");
    }
}

/// The tone that comes out is at the pitch of the note that was heard.
#[test]
fn the_tone_played_is_at_the_pitch_of_the_note() {
    let sample_rate = 48_000;
    // A voice a third of a semitone sharp of the A at 220 Hz.
    let sung = 220.0 * 2f64.powf(0.33 / 12.0);
    let (audio, _, _) = one_note(sung, sample_rate, 1.0);
    let mut engine = Engine::new(sample_rate).unwrap();
    let (events, output) = run(&mut engine, &audio, 256);
    assert!(matches!(events[0], Event::NoteOn { note: 57, .. }));

    // Count the upward zero crossings in the middle half second of the tone.
    let middle = &output[sample_rate as usize * 5 / 4..sample_rate as usize * 7 / 4];
    let crossings = middle
        .windows(2)
        .filter(|pair| pair[0] <= 0.0 && pair[1] > 0.0)
        .count();
    assert!(
        (109..=111).contains(&crossings),
        "{crossings} cycles in half a second, expected 110"
    );
    assert!(output.iter().all(|sample| sample.abs() <= 0.2));
}

/// `PIT-7`: every note that starts is ended, here through a run of notes
/// that follow each other with no gap.
#[test]
fn notes_sung_without_a_gap_change_cleanly() {
    let sample_rate = 44_100;
    let melody = [60u8, 62, 64, 65, 67, 72, 60];
    let mut audio = silence(sample_rate, 0.2);
    for note in melody {
        audio.extend(tone(
            f64::from(midi_to_hz(f32::from(note))),
            sample_rate,
            0.25,
        ));
    }
    audio.extend(silence(sample_rate, 0.5));

    let mut engine = Engine::new(sample_rate).unwrap();
    let (events, _) = run(&mut engine, &audio, 256);

    let mut sounding = None;
    let mut heard = Vec::new();
    for event in events {
        match event {
            Event::NoteOn { note, .. } => {
                assert_eq!(sounding, None, "a note started while {sounding:?} sounded");
                sounding = Some(note);
                heard.push(note);
            }
            Event::NoteOff { note, .. } => {
                assert_eq!(sounding, Some(note), "a note ended that was not sounding");
                sounding = None;
            }
        }
    }
    assert_eq!(sounding, None, "a note was left sounding");
    assert_eq!(heard, melody);
}

#[test]
fn silence_and_sound_below_the_gate_start_nothing() {
    let sample_rate = 48_000;
    let mut engine = Engine::new(sample_rate).unwrap();
    let (events, output) = run(&mut engine, &silence(sample_rate, 1.0), 128);
    assert_eq!(events, []);
    assert!(output.iter().all(|&sample| sample == 0.0));

    // A clear tone, but far quieter than the gate.
    let quiet: Vec<f32> = tone(220.0, sample_rate, 1.0)
        .iter()
        .map(|sample| sample * 0.01)
        .collect();
    let (events, _) = run(&mut engine, &quiet, 128);
    assert_eq!(events, []);
    assert!(engine.reading().level > 0.0);
    assert_eq!(engine.reading().hz, None);

    // Lowering the gate lets the same tone through.
    engine.apply(Command::SetGate(0.0005));
    let (events, _) = run(&mut engine, &quiet, 128);
    assert!(matches!(events[..], [Event::NoteOn { note: 57, .. }]));
}

#[test]
fn the_tone_level_command_sets_how_loud_the_tone_is() {
    let sample_rate = 48_000;
    let audio = tone(440.0, sample_rate, 0.5);
    let mut engine = Engine::new(sample_rate).unwrap();
    engine.apply(Command::SetToneLevel(0.5));
    let (_, output) = run(&mut engine, &audio, 128);
    let peak = output.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
    assert!((0.49..=0.5).contains(&peak), "peak {peak}");

    engine.apply(Command::SetToneLevel(0.0));
    let (_, output) = run(&mut engine, &audio, 128);
    assert!(
        output[sample_rate as usize / 10..]
            .iter()
            .all(|&s| s == 0.0)
    );
}

/// A faulty driver can deliver values that are not numbers. They must not
/// reach the output or stop the engine hearing what follows.
#[test]
fn input_that_is_not_a_number_does_no_harm() {
    let sample_rate = 48_000;
    let mut audio = vec![f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
    audio.extend(tone(440.0, sample_rate, 0.3));
    let mut engine = Engine::new(sample_rate).unwrap();
    let (events, output) = run(&mut engine, &audio, 128);
    assert!(matches!(events[..], [Event::NoteOn { note: 69, .. }]));
    assert!(output.iter().all(|sample| sample.is_finite()));
}

/// Events that the caller has no room for are kept, in order, for next time.
#[test]
fn events_that_are_refused_are_offered_again() {
    let sample_rate = 48_000;
    let (audio, _, _) = one_note(330.0, sample_rate, 0.3);
    let mut engine = Engine::new(sample_rate).unwrap();
    let mut output = vec![0.0; audio.len()];
    engine.process(&audio, &mut output);

    let mut offered = Vec::new();
    engine.take_events(|event| {
        offered.push(event);
        false
    });
    assert!(matches!(offered[..], [Event::NoteOn { .. }]));

    let mut taken = Vec::new();
    engine.take_events(|event| {
        taken.push(event);
        true
    });
    assert!(matches!(
        taken[..],
        [Event::NoteOn { .. }, Event::NoteOff { .. }]
    ));
    assert_eq!(taken[0], offered[0]);
    assert_eq!(engine.events_lost(), 0);
}
