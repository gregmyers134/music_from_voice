//! The largest and smallest of a value over the recent past.
//!
//! The hand-over between the two streams (`bridge.rs`) needs to know what
//! each stream has been doing lately, not what it has ever done: one odd,
//! oversized block must stop mattering once it is a second or two old.
//!
//! Remembering every value from the last second would need a list. This
//! keeps two "buckets" instead: one being filled, and the one filled before
//! it. Each covers one span, so together they describe the last one to two
//! spans. It is coarse, and it is four numbers, which never ask for memory:
//! this runs on the audio threads.

/// The smallest and largest value put into one bucket.
type Extent = (u32, u32);

pub(crate) struct Recent {
    /// How much audio one bucket covers, in frames.
    span: usize,
    /// How much audio the bucket being filled has covered so far.
    age: usize,
    filling: Option<Extent>,
    filled: Option<Extent>,
}

impl Recent {
    pub(crate) fn new(span: usize) -> Self {
        Self {
            span,
            age: 0,
            filling: None,
            filled: None,
        }
    }

    /// Notes `value`, seen while `frames` more frames of audio went by.
    pub(crate) fn note(&mut self, value: u32, frames: usize) {
        self.filling = Some(match self.filling {
            Some((smallest, largest)) => (smallest.min(value), largest.max(value)),
            None => (value, value),
        });
        self.age += frames;
        if self.age >= self.span {
            self.filled = self.filling.take();
            self.age = 0;
        }
    }

    /// The largest value noted recently, or zero if there is none.
    pub(crate) fn largest(&self) -> u32 {
        let largest = |bucket: Option<Extent>| bucket.map_or(0, |(_, largest)| largest);
        largest(self.filling).max(largest(self.filled))
    }

    /// The smallest value noted recently, once at least one whole span has
    /// been seen. Before that it is `None`: a few values are too little to
    /// say what the smallest "usually" is.
    pub(crate) fn smallest(&self) -> Option<u32> {
        let (filled, _) = self.filled?;
        Some(match self.filling {
            Some((filling, _)) => filled.min(filling),
            None => filled,
        })
    }

    /// Forgets everything noted so far.
    pub(crate) fn forget(&mut self) {
        self.age = 0;
        self.filling = None;
        self.filled = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_noted_reads_as_nothing() {
        let recent = Recent::new(1_000);
        assert_eq!(recent.largest(), 0);
        assert_eq!(recent.smallest(), None);
    }

    #[test]
    fn the_largest_is_known_at_once_and_forgotten_within_two_spans() {
        let mut recent = Recent::new(1_000);
        recent.note(1_056, 100);
        assert_eq!(recent.largest(), 1_056);

        // Smaller values follow. After one span the large one is still
        // remembered, in the bucket filled before; after two it is gone.
        for _ in 0..10 {
            recent.note(480, 100);
        }
        assert_eq!(recent.largest(), 1_056);
        for _ in 0..10 {
            recent.note(480, 100);
        }
        assert_eq!(recent.largest(), 480);
    }

    #[test]
    fn the_smallest_waits_for_a_whole_span() {
        let mut recent = Recent::new(1_000);
        for value in [700, 500, 900] {
            recent.note(value, 300);
            assert_eq!(recent.smallest(), None);
        }
        recent.note(800, 300);
        assert_eq!(recent.smallest(), Some(500));
        recent.note(450, 300);
        assert_eq!(recent.smallest(), Some(450));
    }

    #[test]
    fn forgetting_starts_again_from_nothing() {
        let mut recent = Recent::new(100);
        recent.note(5, 100);
        recent.note(7, 50);
        recent.forget();
        assert_eq!(recent.largest(), 0);
        assert_eq!(recent.smallest(), None);
    }
}
