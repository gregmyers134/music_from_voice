//! Runs the engine over audio files, with no microphone, sound card or
//! window (`TEST-1`). Tests and measurements use this; so can a person, with
//! the `harness` command.
//!
//! The harness is allowed to do what the engine may not: read files, keep
//! growing lists and look at the clock.

use std::fmt;
use std::path::Path;

use engine::{Engine, EngineError, Event};

/// One channel of audio from a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Audio {
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}

impl Audio {
    pub fn seconds(&self) -> f64 {
        self.samples.len() as f64 / f64::from(self.sample_rate)
    }
}

/// What the engine made of a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub sample_rate: u32,
    pub events: Vec<Event>,
    /// What the engine played.
    pub output: Vec<f32>,
}

#[derive(Debug)]
pub enum HarnessError {
    File(hound::Error),
    Engine(EngineError),
    EmptyBlock,
}

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => write!(f, "could not read the audio file: {error}"),
            Self::Engine(error) => write!(f, "{error}"),
            Self::EmptyBlock => write!(f, "the block size must be at least 1"),
        }
    }
}

impl std::error::Error for HarnessError {}

impl From<hound::Error> for HarnessError {
    fn from(error: hound::Error) -> Self {
        Self::File(error)
    }
}

impl From<EngineError> for HarnessError {
    fn from(error: EngineError) -> Self {
        Self::Engine(error)
    }
}

/// Reads a WAV file. A file with several channels is mixed down to one,
/// because the engine listens to one voice.
pub fn read_wav(path: &Path) -> Result<Audio, HarnessError> {
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            // Whole-number samples run from -2^(bits-1) to 2^(bits-1) - 1.
            let full_scale = (1u64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|sample| sample.map(|value| value as f32 / full_scale))
                .collect::<Result<_, _>>()?
        }
    };
    let channels = usize::from(spec.channels.max(1));
    let samples = interleaved
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect();
    Ok(Audio {
        sample_rate: spec.sample_rate,
        samples,
    })
}

/// Feeds audio to a new engine in blocks of `block` samples, as a sound card
/// would, and collects everything the engine reports and plays.
pub fn run(audio: &Audio, block: usize) -> Result<Run, HarnessError> {
    if block == 0 {
        return Err(HarnessError::EmptyBlock);
    }
    let mut engine = Engine::new(audio.sample_rate)?;
    let mut events = Vec::new();
    let mut output = vec![0.0; audio.samples.len()];
    for (heard, played) in audio.samples.chunks(block).zip(output.chunks_mut(block)) {
        engine.process(heard, played);
        engine.take_events(|event| {
            events.push(event);
            true
        });
    }
    Ok(Run {
        sample_rate: audio.sample_rate,
        events,
        output,
    })
}

/// One line of text for an event, for example
/// `   1.012 s  note on   A4   (69)`.
pub fn describe(event: Event, sample_rate: u32) -> String {
    let (what, note, at) = match event {
        Event::NoteOn { note, at } => ("note on ", note, at),
        Event::NoteOff { note, at } => ("note off", note, at),
    };
    let (name, octave) = engine::note_name(note);
    let seconds = at as f64 / f64::from(sample_rate);
    format!(
        "{seconds:8.3} s  {what}  {:<4} ({note})",
        format!("{name}{octave}")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_described_with_time_and_note_name() {
        assert_eq!(
            describe(
                Event::NoteOn {
                    note: 69,
                    at: 48_576
                },
                48_000
            ),
            "   1.012 s  note on   A4   (69)"
        );
        assert_eq!(
            describe(
                Event::NoteOff {
                    note: 61,
                    at: 96_000
                },
                48_000
            ),
            "   2.000 s  note off  C#4  (61)"
        );
    }

    #[test]
    fn a_block_size_of_zero_is_refused() {
        let audio = Audio {
            sample_rate: 48_000,
            samples: vec![0.0; 10],
        };
        assert!(matches!(run(&audio, 0), Err(HarnessError::EmptyBlock)));
    }

    #[test]
    fn an_unsupported_sample_rate_is_reported_not_panicked_on() {
        let audio = Audio {
            sample_rate: 8_000,
            samples: vec![0.0; 10],
        };
        assert!(matches!(run(&audio, 128), Err(HarnessError::Engine(_))));
    }
}
