//! The walking skeleton's corpus test (`docs/architecture.md`, section 7):
//! a generated tone goes into a WAV file, the file goes through the same
//! engine that runs live, and the note is checked. The test corpus proper
//! (`TEST-2`) grows from here.

use std::path::{Path, PathBuf};
use std::process::Command;

use engine::Event;

/// Writes a file holding half a second of silence, a second of a tone and
/// half a second of silence.
fn write_tone(name: &str, hz: f64, spec: hound::WavSpec) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    let rate = f64::from(spec.sample_rate);
    for n in 0..spec.sample_rate * 2 {
        let t = f64::from(n) / rate;
        let value = if (0.5..1.5).contains(&t) {
            0.25 * (std::f64::consts::TAU * hz * t).sin()
        } else {
            0.0
        };
        for _ in 0..spec.channels {
            match spec.sample_format {
                hound::SampleFormat::Float => writer.write_sample(value as f32).unwrap(),
                hound::SampleFormat::Int => {
                    let full_scale = f64::from(1u32 << (spec.bits_per_sample - 1)) - 1.0;
                    writer
                        .write_sample((value * full_scale).round() as i32)
                        .unwrap();
                }
            }
        }
    }
    writer.finalize().unwrap();
    path
}

fn spec(channels: u16, sample_rate: u32, bits: u16, format: hound::SampleFormat) -> hound::WavSpec {
    hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: bits,
        sample_format: format,
    }
}

#[test]
fn a_tone_in_a_file_is_heard_as_its_note() {
    use hound::SampleFormat::{Float, Int};
    // The A at 440 Hz is MIDI note 69, in the file formats a recording is
    // likely to arrive in.
    for (name, spec) in [
        ("a440_16bit_mono.wav", spec(1, 48_000, 16, Int)),
        ("a440_24bit_stereo.wav", spec(2, 44_100, 24, Int)),
        ("a440_float_mono.wav", spec(1, 44_100, 32, Float)),
    ] {
        let path = write_tone(name, 440.0, spec);
        let audio = harness::read_wav(&path).unwrap();
        assert_eq!(audio.sample_rate, spec.sample_rate, "{name}");
        assert_eq!(audio.samples.len(), spec.sample_rate as usize * 2, "{name}");

        let run = harness::run(&audio, 128).unwrap();
        let [
            Event::NoteOn { note: 69, at: on },
            Event::NoteOff { note: 69, at: off },
        ] = run.events[..]
        else {
            panic!("{name} gave {:?}", run.events);
        };
        let rate = f64::from(spec.sample_rate);
        let (on, off) = (on as f64 / rate, off as f64 / rate);
        assert!((0.5..0.55).contains(&on), "{name}: note on at {on} s");
        assert!((1.5..1.56).contains(&off), "{name}: note off at {off} s");
    }
}

#[test]
fn the_command_prints_the_notes_it_heard() {
    use hound::SampleFormat::Int;
    // Middle C, 261.63 Hz, is MIDI note 60.
    let path = write_tone("middle_c.wav", 261.63, spec(1, 48_000, 16, Int));
    let output = Command::new(env!("CARGO_BIN_EXE_harness"))
        .arg(&path)
        .args(["--block", "256"])
        .output()
        .unwrap();
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "{printed}");

    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines.len(), 3, "{printed}");
    assert!(lines[0].contains("note on   C4   (60)"), "{printed}");
    assert!(lines[1].contains("note off  C4   (60)"), "{printed}");
    assert!(
        lines[2].starts_with("1 notes in 2.00 s of audio at 48000 Hz."),
        "{printed}"
    );
}

#[test]
fn the_command_explains_a_file_it_cannot_read() {
    let output = Command::new(env!("CARGO_BIN_EXE_harness"))
        .arg("no_such_file.wav")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let complaint = String::from_utf8(output.stderr).unwrap();
    assert!(
        complaint.contains("no_such_file.wav: could not read the audio file"),
        "{complaint}"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_harness"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr).unwrap().contains("Usage:"));
}
