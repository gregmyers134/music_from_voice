//! Noticing a stream that has stopped, or a microphone that hears nothing.
//!
//! A sound card can stop calling the application without reporting an error:
//! a driver has given up after a dropout, or a device is asleep. The meters
//! count the blocks each stream has handled, so a count that stops rising
//! means that stream has stalled.
//!
//! A microphone can also keep delivering blocks that hold nothing at all.
//! That is what macOS does when the user has not allowed microphone access:
//! no error, only perfect silence. A real microphone in a quiet room still
//! delivers a little noise, so a level of exactly zero that lasts is the
//! sign to look for.

use std::time::{Duration, Instant};

/// A stream is treated as stalled after this long with nothing from it. Far
/// longer than any real block, short enough to tell the user promptly.
const STALLED_AFTER: Duration = Duration::from_secs(1);

pub struct StallWatch {
    count: u64,
    last_change: Instant,
}

impl StallWatch {
    pub fn new(now: Instant) -> Self {
        Self {
            count: 0,
            last_change: now,
        }
    }

    /// Takes the latest count, and says whether the stream has stalled.
    pub fn stalled(&mut self, count: u64, now: Instant) -> bool {
        if count != self.count {
            self.count = count;
            self.last_change = now;
        }
        now.duration_since(self.last_change) > STALLED_AFTER
    }
}

/// How long the level must stay at exactly zero before the user is told.
const SILENT_AFTER: Duration = Duration::from_secs(2);

pub struct SilenceWatch {
    last_sound: Instant,
}

impl SilenceWatch {
    pub fn new(now: Instant) -> Self {
        Self { last_sound: now }
    }

    /// Takes the latest input level, and says whether the microphone has
    /// delivered nothing at all for long enough to say so.
    pub fn silent(&mut self, level: f32, now: Instant) -> bool {
        if level != 0.0 {
            self.last_sound = now;
        }
        now.duration_since(self.last_sound) > SILENT_AFTER
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quiet_room_is_not_silence() {
        let start = Instant::now();
        let mut watch = SilenceWatch::new(start);
        for step in 1..=50u64 {
            let now = start + Duration::from_millis(100 * step);
            // About 100 dB below full level: far too quiet to sing over,
            // but not nothing.
            assert!(!watch.silent(0.00001, now));
        }
    }

    #[test]
    fn nothing_at_all_for_two_seconds_is_reported_until_sound_arrives() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut watch = SilenceWatch::new(start);
        assert!(!watch.silent(0.0, at(500)));
        assert!(!watch.silent(0.0, at(1_900)));
        assert!(watch.silent(0.0, at(2_100)));
        assert!(!watch.silent(0.02, at(2_200)));
        assert!(!watch.silent(0.0, at(4_100)));
        assert!(watch.silent(0.0, at(4_300)));
    }

    #[test]
    fn a_count_that_keeps_rising_is_not_stalled() {
        let start = Instant::now();
        let mut watch = StallWatch::new(start);
        for step in 1..=50u64 {
            let now = start + Duration::from_millis(100 * step);
            assert!(!watch.stalled(step, now));
        }
    }

    #[test]
    fn a_count_that_stops_is_stalled_after_a_second_and_recovers() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut watch = StallWatch::new(start);
        assert!(!watch.stalled(10, at(100)));
        assert!(!watch.stalled(10, at(900)));
        assert!(!watch.stalled(10, at(1_100)));
        assert!(watch.stalled(10, at(1_200)));
        // The stream starts again.
        assert!(!watch.stalled(11, at(1_300)));
    }

    #[test]
    fn a_stream_that_never_starts_is_stalled() {
        let start = Instant::now();
        let mut watch = StallWatch::new(start);
        assert!(!watch.stalled(0, start + Duration::from_millis(500)));
        assert!(watch.stalled(0, start + Duration::from_millis(1_500)));
    }
}
