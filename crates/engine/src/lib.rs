//! The engine: all the listening, deciding and sound-making.
//!
//! The engine never touches a device, a file, a clock, a thread or the
//! screen. It is handed blocks of microphone samples and fills blocks of
//! output samples, and it says what happened as a list of events. Because of
//! that the same code runs live, in tests on recorded files, and (later) in
//! export. The reasons are in `docs/adr/0003-engine-is-a-pure-library.md`.
//!
//! # The audio-thread rule
//!
//! [`Engine::process`], [`Engine::apply`], [`Engine::take_events`] and
//! [`Engine::reading`] run on the sound card's thread. They must never ask
//! the system for memory or give any back, never take a lock, and never read
//! or write files or print. Everything they need is set aside in
//! [`Engine::new`]. A test (`tests/no_allocation.rs`) fails if they allocate.
//!
//! # What the walking skeleton does
//!
//! It follows one sung pitch, decides which note it is, and plays a plain
//! tone at that note. Everything else in the spec is still to come.

#![forbid(unsafe_code)]

mod notes;
mod pitch;
mod tone;

use notes::{NoteChange, NoteTracker};
use pitch::{MultiWindowYin, PitchFollower};
use tone::Tone;

pub use pitch::{hz_to_midi, midi_to_hz};

/// The name of a MIDI note and its octave, in the convention where middle C
/// (note 60) is C4. Sharps only, for now: which spelling to show belongs with
/// key and scale (`KEY`).
pub fn note_name(note: u8) -> (&'static str, i8) {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    (NAMES[usize::from(note % 12)], (note / 12) as i8 - 1)
}

/// The engine takes a reading of the voice this often: 128 samples at
/// 44.1 kHz, which is 2.9 ms. The measurements in `docs/measurements.md` were
/// made at this spacing, and it is kept the same length of time at every
/// sample rate so that the engine behaves the same on every sound card.
const READING_SECONDS: f64 = 128.0 / 44_100.0;

/// Loudness is measured over this long.
const LEVEL_SECONDS: f64 = 0.005;

/// The quietest and fastest sound cards the engine accepts.
const SAMPLE_RATES: std::ops::RangeInclusive<u32> = 22_050..=192_000;

/// Until calibration exists (`SET-3`), the voice counts as present above this
/// level: about 46 dB below the loudest signal the microphone can deliver.
pub const DEFAULT_GATE: f32 = 0.005;

/// The tone's loudness until the interface says otherwise, from 0 to 1.
pub const DEFAULT_TONE_LEVEL: f32 = 0.2;

/// How many events the engine holds for the caller to collect. See
/// [`Engine::take_events`].
pub const EVENT_CAPACITY: usize = 256;

/// Something that happened, which must not be missed.
///
/// `at` counts samples since the engine was created: the event was decided
/// on the evidence of every sample before that one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A note started. `note` is a MIDI note number: 60 is middle C.
    NoteOn { note: u8, at: u64 },
    /// The note stopped.
    NoteOff { note: u8, at: u64 },
}

/// A snapshot of what the engine hears, for meters and displays. Unlike an
/// [`Event`], a reading may be skipped: only the latest one matters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    /// The pitch of the voice in hertz, when it is loud and clear enough.
    pub hz: Option<f32>,
    /// How loud the input is, from 0 (silence) to about 1 (as loud as the
    /// microphone can deliver).
    pub level: f32,
    /// The note sounding now.
    pub note: Option<u8>,
}

/// A request to change a setting. The interface never changes the engine's
/// state directly; it sends one of these and the engine carries it out
/// between samples (`docs/architecture.md`, section 4.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// The input level below which the voice is ignored.
    SetGate(f32),
    /// The tone's loudness, from 0 to 1.
    SetToneLevel(f32),
}

/// Why an engine could not be created.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineError {
    UnsupportedSampleRate(u32),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedSampleRate(rate) => write!(
                f,
                "a sample rate of {rate} Hz is not supported (it must be between {} and {} Hz)",
                SAMPLE_RATES.start(),
                SAMPLE_RATES.end()
            ),
        }
    }
}

impl std::error::Error for EngineError {}

pub struct Engine {
    /// The most recent input, kept so that a reading can look back.
    recent: Recent,
    /// Samples between readings, and how many are left until the next one.
    reading_every: usize,
    until_reading: usize,
    /// How many of the most recent samples the loudness is measured over.
    level_window: usize,
    follower: MultiWindowYin,
    tracker: NoteTracker,
    tone: Tone,
    gate: f32,
    /// Samples processed since the engine was created.
    clock: u64,
    reading: Reading,
    events: EventQueue,
    events_lost: u64,
}

impl Engine {
    /// Prepares an engine for audio at `sample_rate` samples per second. All
    /// the memory the engine will ever use is set aside here.
    pub fn new(sample_rate: u32) -> Result<Self, EngineError> {
        if !SAMPLE_RATES.contains(&sample_rate) {
            return Err(EngineError::UnsupportedSampleRate(sample_rate));
        }
        let rate = f64::from(sample_rate);
        let follower = MultiWindowYin::new(sample_rate);
        let reading_every = (rate * READING_SECONDS).round() as usize;
        let level_window = (rate * LEVEL_SECONDS).round() as usize;
        Ok(Self {
            recent: Recent::new(follower.window().max(level_window)),
            reading_every,
            until_reading: reading_every,
            level_window,
            follower,
            tracker: NoteTracker::new(),
            tone: Tone::new(sample_rate, DEFAULT_TONE_LEVEL),
            gate: DEFAULT_GATE,
            clock: 0,
            reading: Reading::default(),
            events: EventQueue::new(),
            events_lost: 0,
        })
    }

    /// Carries out a command. Call it between calls to [`process`](Self::process).
    pub fn apply(&mut self, command: Command) {
        match command {
            Command::SetGate(gate) if gate.is_finite() => self.gate = gate.max(0.0),
            Command::SetToneLevel(level) if level.is_finite() => self.tone.set_level(level),
            // A setting that is not a number is ignored, not obeyed.
            Command::SetGate(_) | Command::SetToneLevel(_) => {}
        }
    }

    /// Listens to `input` and fills `output`, which must be the same length.
    /// Both are one channel.
    ///
    /// The result does not depend on how the audio is cut into blocks: the
    /// engine counts samples itself and takes a reading every 2.9 ms, so one
    /// call with a thousand samples gives exactly what a thousand calls with
    /// one sample give. Sound cards differ in block size, and tests and
    /// export must match live playing (`docs/architecture.md`, section 4.2).
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(
            input.len(),
            output.len(),
            "the input and output blocks must be the same length"
        );
        for (&heard, played) in input.iter().zip(output.iter_mut()) {
            // A faulty driver can deliver values that are not numbers. One of
            // those would poison every later reading, so it becomes silence.
            self.recent
                .push(if heard.is_finite() { heard } else { 0.0 });
            self.clock += 1;
            self.until_reading -= 1;
            if self.until_reading == 0 {
                self.until_reading = self.reading_every;
                self.take_reading();
            }
            *played = self.tone.next_sample();
        }
    }

    /// Hands over the events that have happened since the last call, oldest
    /// first. `accept` returns `false` to say it has no room for more; the
    /// event it refused and any after it are kept for the next call, so
    /// nothing is lost when a queue to another thread is briefly full.
    ///
    /// The engine holds up to [`EVENT_CAPACITY`] events. If the caller stops
    /// collecting for so long that even this fills, the newest events are
    /// counted in [`events_lost`](Self::events_lost) and dropped. That is a
    /// fault in the caller, made visible instead of silent. The recorder
    /// (build step 3) is where the sizes and the full rule get settled.
    pub fn take_events(&mut self, mut accept: impl FnMut(Event) -> bool) {
        while let Some(event) = self.events.front() {
            if !accept(event) {
                break;
            }
            self.events.pop_front();
        }
    }

    /// The latest snapshot of what the engine hears.
    pub fn reading(&self) -> Reading {
        self.reading
    }

    /// How many events were dropped because nobody collected them. Zero in a
    /// correctly working program.
    pub fn events_lost(&self) -> u64 {
        self.events_lost
    }

    /// How many samples have been processed.
    pub fn clock(&self) -> u64 {
        self.clock
    }

    fn take_reading(&mut self) {
        let level = rms(self.recent.latest(self.level_window));
        let hz = if level > self.gate {
            self.follower
                .read(self.recent.latest(self.follower.window()))
        } else {
            None
        };

        match self.tracker.step(hz.map(hz_to_midi)) {
            NoteChange::None => {}
            NoteChange::Started(note) => {
                self.tone.start(note);
                self.emit(Event::NoteOn {
                    note,
                    at: self.clock,
                });
            }
            NoteChange::Ended(note) => {
                self.tone.stop();
                self.emit(Event::NoteOff {
                    note,
                    at: self.clock,
                });
            }
            NoteChange::Changed { from, to } => {
                self.tone.start(to);
                self.emit(Event::NoteOff {
                    note: from,
                    at: self.clock,
                });
                self.emit(Event::NoteOn {
                    note: to,
                    at: self.clock,
                });
            }
        }

        self.reading = Reading {
            hz,
            level,
            note: self.tracker.current(),
        };
    }

    fn emit(&mut self, event: Event) {
        if !self.events.push_back(event) {
            self.events_lost += 1;
        }
    }
}

/// The root-mean-square level of a stretch of audio: its loudness.
fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let energy: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    (energy / samples.len() as f64).sqrt() as f32
}

/// The most recent samples, always available as one unbroken stretch.
///
/// Every sample is written twice, `capacity` apart, so that the latest
/// `capacity` samples always lie side by side with no wrap-around to handle.
struct Recent {
    samples: Box<[f32]>,
    capacity: usize,
    /// Where the next sample goes, from 0 to `capacity`.
    next: usize,
}

impl Recent {
    fn new(capacity: usize) -> Self {
        Self {
            samples: vec![0.0; 2 * capacity].into_boxed_slice(),
            capacity,
            next: 0,
        }
    }

    fn push(&mut self, sample: f32) {
        self.samples[self.next] = sample;
        self.samples[self.next + self.capacity] = sample;
        self.next = (self.next + 1) % self.capacity;
    }

    /// The latest `count` samples, oldest first. Before that many have
    /// arrived, the earlier ones are silence.
    fn latest(&self, count: usize) -> &[f32] {
        let end = self.next + self.capacity;
        &self.samples[end - count..end]
    }
}

/// A fixed-size queue of events, so that queueing one never asks for memory.
struct EventQueue {
    slots: [Event; EVENT_CAPACITY],
    first: usize,
    len: usize,
}

impl EventQueue {
    fn new() -> Self {
        Self {
            slots: [Event::NoteOff { note: 0, at: 0 }; EVENT_CAPACITY],
            first: 0,
            len: 0,
        }
    }

    /// Adds an event, or returns `false` if the queue is full.
    fn push_back(&mut self, event: Event) -> bool {
        if self.len == EVENT_CAPACITY {
            return false;
        }
        self.slots[(self.first + self.len) % EVENT_CAPACITY] = event;
        self.len += 1;
        true
    }

    fn front(&self) -> Option<Event> {
        (self.len > 0).then(|| self.slots[self.first])
    }

    fn pop_front(&mut self) {
        if self.len > 0 {
            self.first = (self.first + 1) % EVENT_CAPACITY;
            self.len -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_gives_the_latest_samples_in_order() {
        let mut recent = Recent::new(4);
        assert_eq!(recent.latest(4), [0.0; 4]);
        for n in 1..=6 {
            recent.push(n as f32);
        }
        assert_eq!(recent.latest(4), [3.0, 4.0, 5.0, 6.0]);
        assert_eq!(recent.latest(2), [5.0, 6.0]);
    }

    #[test]
    fn the_event_queue_keeps_order_and_refuses_when_full() {
        let mut queue = EventQueue::new();
        for at in 0..EVENT_CAPACITY as u64 + 10 {
            let stored = queue.push_back(Event::NoteOn { note: 60, at });
            assert_eq!(stored, at < EVENT_CAPACITY as u64);
        }
        for at in 0..EVENT_CAPACITY as u64 {
            assert_eq!(queue.front(), Some(Event::NoteOn { note: 60, at }));
            queue.pop_front();
        }
        assert_eq!(queue.front(), None);
    }

    #[test]
    fn notes_are_named_with_middle_c_as_c4() {
        assert_eq!(note_name(60), ("C", 4));
        assert_eq!(note_name(69), ("A", 4));
        assert_eq!(note_name(40), ("E", 2));
        assert_eq!(note_name(61), ("C#", 4));
        assert_eq!(note_name(0), ("C", -1));
        assert_eq!(note_name(127), ("G", 9));
    }

    #[test]
    fn rms_of_a_full_scale_square_wave_is_one() {
        assert_eq!(rms(&[1.0, -1.0, 1.0, -1.0]), 1.0);
        assert_eq!(rms(&[]), 0.0);
    }

    #[test]
    fn sample_rates_outside_the_supported_range_are_refused() {
        assert!(Engine::new(8_000).is_err());
        assert!(Engine::new(400_000).is_err());
        assert!(Engine::new(44_100).is_ok());
        assert!(Engine::new(96_000).is_ok());
    }
}
