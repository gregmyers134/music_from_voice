//! Noticing a stream that has stopped.
//!
//! A sound card can stop calling the application without reporting an error:
//! the system has withheld microphone access, a driver has given up after a
//! dropout, or a device is asleep. The meters count the blocks each stream
//! has handled, so a count that stops rising means that stream has stalled.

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

#[cfg(test)]
mod tests {
    use super::*;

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
