//! Counters and meters the audio threads keep and the interface reads.
//!
//! The audio threads may never wait, so they cannot hand these over through
//! anything that locks. Each value is an "atomic": a single number that one
//! thread can write and another read at the same moment without either
//! waiting. These are the "may be skipped" messages of
//! `docs/architecture.md`, section 4.3: the interface sees the latest value
//! whenever it looks, and it does not matter if it misses one.
//!
//! This is where the dropout counter (`PERF-1`) and the load meter (`PERF-2`)
//! live, because `devices` is the part with a clock.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Duration;

use engine::Reading;

/// Marks "no note" in a slot that otherwise holds a MIDI note number.
const NO_NOTE: u32 = u32::MAX;

/// Marks "not known" in a slot that otherwise holds microseconds.
const UNKNOWN: u32 = u32::MAX;

#[derive(Debug)]
pub struct Meters {
    // What the engine hears. A pitch of zero means none.
    level: AtomicU32,
    hz: AtomicU32,
    note: AtomicU32,

    // The load meter: how long the audio work took, against how long the
    // audio it produced lasts.
    busy_nanos: AtomicU64,
    audio_nanos: AtomicU64,
    peak_load: AtomicU32,
    blocks: AtomicU64,

    // The dropout counter, by cause.
    late_blocks: AtomicU64,
    input_gaps: AtomicU64,
    input_skips: AtomicU64,
    input_overflows: AtomicU64,
    system_dropouts: AtomicU64,

    // The hand-over between the two streams.
    waiting_frames: AtomicU32,
    input_blocks: AtomicU64,
    recent_input_block: AtomicU32,
    largest_input_block: AtomicU32,
    largest_output_block: AtomicU32,

    // The delays the system reports for the hardware, in microseconds.
    input_delay_micros: AtomicU32,
    output_delay_micros: AtomicU32,

    events_lost: AtomicU64,
    device_lost: AtomicBool,
    other_errors: AtomicU64,
}

/// One look at the meters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// What the engine hears.
    pub reading: Reading,
    /// The share of the available time the audio work has used since the
    /// start, from 0 to 1 (`PERF-2`). `None` before any audio has run.
    pub average_load: Option<f32>,
    /// The worst single block: 1.0 or more means it was late.
    pub peak_load: f32,
    /// How many blocks of audio have been produced for the output.
    pub blocks: u64,
    /// How many blocks the microphone has delivered. If either count stops
    /// rising, that stream has stalled.
    pub input_blocks: u64,
    /// Blocks whose audio work took longer than the block lasts, so the
    /// sound card went without (`PERF-1`).
    pub late_blocks: u64,
    /// Times the loudspeaker needed audio the microphone had not yet
    /// delivered. Silence was played in the gap.
    pub input_gaps: u64,
    /// Times microphone audio was thrown away because it had piled up and
    /// playing it all would have added delay.
    pub input_skips: u64,
    /// Times the microphone delivered audio that there was no room for.
    pub input_overflows: u64,
    /// Dropouts the operating system itself reported.
    pub system_dropouts: u64,
    /// Microphone audio waiting to be used after the latest block, in frames.
    /// This is the delay the hand-over between the two streams adds.
    pub waiting_frames: u32,
    /// The largest block each stream has ever delivered or asked for, in
    /// frames.
    pub largest_input_block: u32,
    pub largest_output_block: u32,
    /// The delays the system reports for the microphone and loudspeaker
    /// hardware, when it reports them.
    pub input_delay: Option<Duration>,
    pub output_delay: Option<Duration>,
    /// Events the engine dropped because nobody collected them. Zero in a
    /// correctly working program.
    pub events_lost: u64,
    /// A device has been unplugged or switched off (`SET-7`).
    pub device_lost: bool,
    /// Other faults the system reported on a stream.
    pub other_errors: u64,
}

impl Default for Meters {
    fn default() -> Self {
        Self::new()
    }
}

impl Meters {
    pub fn new() -> Self {
        Self {
            level: AtomicU32::new(0),
            hz: AtomicU32::new(0),
            note: AtomicU32::new(NO_NOTE),
            busy_nanos: AtomicU64::new(0),
            audio_nanos: AtomicU64::new(0),
            peak_load: AtomicU32::new(0),
            blocks: AtomicU64::new(0),
            late_blocks: AtomicU64::new(0),
            input_gaps: AtomicU64::new(0),
            input_skips: AtomicU64::new(0),
            input_overflows: AtomicU64::new(0),
            system_dropouts: AtomicU64::new(0),
            waiting_frames: AtomicU32::new(0),
            input_blocks: AtomicU64::new(0),
            recent_input_block: AtomicU32::new(0),
            largest_input_block: AtomicU32::new(0),
            largest_output_block: AtomicU32::new(0),
            input_delay_micros: AtomicU32::new(UNKNOWN),
            output_delay_micros: AtomicU32::new(UNKNOWN),
            events_lost: AtomicU64::new(0),
            device_lost: AtomicBool::new(false),
            other_errors: AtomicU64::new(0),
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        let hz = f32::from_bits(self.hz.load(Relaxed));
        let note = self.note.load(Relaxed);
        let busy = self.busy_nanos.load(Relaxed);
        let audio = self.audio_nanos.load(Relaxed);
        let delay = |slot: &AtomicU32| match slot.load(Relaxed) {
            UNKNOWN => None,
            micros => Some(Duration::from_micros(u64::from(micros))),
        };
        Snapshot {
            reading: Reading {
                hz: (hz > 0.0).then_some(hz),
                level: f32::from_bits(self.level.load(Relaxed)),
                note: u8::try_from(note).ok(),
            },
            average_load: (audio > 0).then(|| (busy as f64 / audio as f64) as f32),
            peak_load: f32::from_bits(self.peak_load.load(Relaxed)),
            blocks: self.blocks.load(Relaxed),
            input_blocks: self.input_blocks.load(Relaxed),
            late_blocks: self.late_blocks.load(Relaxed),
            input_gaps: self.input_gaps.load(Relaxed),
            input_skips: self.input_skips.load(Relaxed),
            input_overflows: self.input_overflows.load(Relaxed),
            system_dropouts: self.system_dropouts.load(Relaxed),
            waiting_frames: self.waiting_frames.load(Relaxed),
            largest_input_block: self.largest_input_block.load(Relaxed),
            largest_output_block: self.largest_output_block.load(Relaxed),
            input_delay: delay(&self.input_delay_micros),
            output_delay: delay(&self.output_delay_micros),
            events_lost: self.events_lost.load(Relaxed),
            device_lost: self.device_lost.load(Relaxed),
            other_errors: self.other_errors.load(Relaxed),
        }
    }

    pub(crate) fn set_reading(&self, reading: Reading) {
        self.level.store(reading.level.to_bits(), Relaxed);
        self.hz.store(reading.hz.unwrap_or(0.0).to_bits(), Relaxed);
        self.note
            .store(reading.note.map_or(NO_NOTE, u32::from), Relaxed);
    }

    /// Records that producing `frames` frames of audio took `took`.
    pub(crate) fn record_block(&self, took: Duration, frames: usize, sample_rate: u32) {
        if frames == 0 {
            return;
        }
        let lasts = frames as f64 / f64::from(sample_rate);
        let load = (took.as_secs_f64() / lasts) as f32;
        self.busy_nanos.fetch_add(took.as_nanos() as u64, Relaxed);
        self.audio_nanos.fetch_add((lasts * 1e9) as u64, Relaxed);
        self.blocks.fetch_add(1, Relaxed);
        // Only the output thread writes the peak, so reading it and then
        // writing it cannot lose another thread's update.
        if load > f32::from_bits(self.peak_load.load(Relaxed)) {
            self.peak_load.store(load.to_bits(), Relaxed);
        }
        if load >= 1.0 {
            self.late_blocks.fetch_add(1, Relaxed);
        }
    }

    pub(crate) fn count_input_gap(&self) {
        self.input_gaps.fetch_add(1, Relaxed);
    }

    pub(crate) fn count_input_skip(&self) {
        self.input_skips.fetch_add(1, Relaxed);
    }

    pub(crate) fn count_input_overflow(&self) {
        self.input_overflows.fetch_add(1, Relaxed);
    }

    pub(crate) fn count_system_dropout(&self) {
        self.system_dropouts.fetch_add(1, Relaxed);
    }

    pub(crate) fn count_other_error(&self) {
        self.other_errors.fetch_add(1, Relaxed);
    }

    pub(crate) fn set_device_lost(&self) {
        self.device_lost.store(true, Relaxed);
    }

    pub(crate) fn set_waiting_frames(&self, frames: usize) {
        self.waiting_frames.store(frames as u32, Relaxed);
    }

    pub(crate) fn set_events_lost(&self, lost: u64) {
        self.events_lost.store(lost, Relaxed);
    }

    /// Notes a block of `frames` frames the microphone delivered, and the
    /// largest block it has delivered recently.
    pub(crate) fn note_input_block(&self, frames: usize, recent_largest: u32) {
        self.input_blocks.fetch_add(1, Relaxed);
        self.recent_input_block.store(recent_largest, Relaxed);
        self.largest_input_block.fetch_max(frames as u32, Relaxed);
    }

    /// Notes the size of a block the loudspeaker asked for.
    pub(crate) fn note_output_block(&self, frames: usize) {
        self.largest_output_block.fetch_max(frames as u32, Relaxed);
    }

    /// The largest block the microphone has delivered recently, in frames.
    /// The loudspeaker thread reads this to size its safety margin.
    pub(crate) fn recent_input_block(&self) -> usize {
        self.recent_input_block.load(Relaxed) as usize
    }

    pub(crate) fn set_input_delay(&self, delay: Duration) {
        self.input_delay_micros.store(micros(delay), Relaxed);
    }

    pub(crate) fn set_output_delay(&self, delay: Duration) {
        self.output_delay_micros.store(micros(delay), Relaxed);
    }
}

fn micros(delay: Duration) -> u32 {
    u32::try_from(delay.as_micros()).map_or(UNKNOWN - 1, |micros| micros.min(UNKNOWN - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_set_of_meters_reads_as_nothing_yet() {
        assert_eq!(Meters::new().snapshot(), Snapshot::default());
    }

    #[test]
    fn a_reading_comes_back_as_it_went_in() {
        let meters = Meters::new();
        let reading = Reading {
            hz: Some(441.5),
            level: 0.25,
            note: Some(69),
        };
        meters.set_reading(reading);
        assert_eq!(meters.snapshot().reading, reading);
        meters.set_reading(Reading::default());
        assert_eq!(meters.snapshot().reading, Reading::default());
    }

    #[test]
    fn the_load_is_the_work_time_over_the_audio_time() {
        let meters = Meters::new();
        // 480 frames at 48 kHz last 10 ms.
        meters.record_block(Duration::from_millis(1), 480, 48_000);
        meters.record_block(Duration::from_millis(3), 480, 48_000);
        let seen = meters.snapshot();
        assert_eq!(seen.blocks, 2);
        assert!((seen.average_load.unwrap() - 0.2).abs() < 1e-4);
        assert!((seen.peak_load - 0.3).abs() < 1e-4);
        assert_eq!(seen.late_blocks, 0);
    }

    #[test]
    fn a_block_that_takes_longer_than_it_lasts_is_counted_as_late() {
        let meters = Meters::new();
        meters.record_block(Duration::from_millis(12), 480, 48_000);
        meters.record_block(Duration::from_millis(2), 480, 48_000);
        let seen = meters.snapshot();
        assert_eq!(seen.late_blocks, 1);
        assert!((seen.peak_load - 1.2).abs() < 1e-4);
    }

    #[test]
    fn delays_are_unknown_until_reported() {
        let meters = Meters::new();
        assert_eq!(meters.snapshot().output_delay, None);
        meters.set_output_delay(Duration::from_micros(7_250));
        meters.set_input_delay(Duration::from_secs(100_000));
        let seen = meters.snapshot();
        assert_eq!(seen.output_delay, Some(Duration::from_micros(7_250)));
        // Far too long to be real, but it must not turn into "unknown".
        assert!(seen.input_delay.is_some());
    }

    #[test]
    fn the_block_sizes_of_each_stream_are_remembered() {
        let meters = Meters::new();
        meters.note_input_block(128, 128);
        meters.note_input_block(64, 128);
        meters.note_output_block(512);
        meters.note_output_block(256);
        assert_eq!(meters.recent_input_block(), 128);
        let seen = meters.snapshot();
        assert_eq!(
            (seen.largest_input_block, seen.largest_output_block),
            (128, 512)
        );
        assert_eq!(seen.input_blocks, 2);
    }
}
