//! Deciding: turning a wobbling pitch into steady notes.
//!
//! A sung pitch never sits still, so a note is not started or changed on a
//! single reading. This is a port of the note decisions measured in
//! `docs/measurements.md` (section 6), with the settings that report used.
//! Later features add to it: key and scale (`KEY`), a stickiness the user can
//! set (`STK`) and bend (`BND`).
//!
//! Times here are counted in readings. The engine takes a reading every
//! 2.9 ms whatever the sample rate, so a count is also a length of time.

/// A note starts when this many readings in a row agree on it (5.8 ms).
const CONFIRM_READINGS: u32 = 2;

/// To leave the current note, the pitch must be closer to another note than
/// to the current one by more than this many semitones...
const LEAVE_MARGIN_SEMITONES: f32 = 0.4;

/// ...for this many readings in a row (35 ms). Together these two are the
/// "stickiness 0.5" of the measurements.
const LEAVE_READINGS: u32 = 12;

/// A note ends after this many readings in a row with no voice (14.5 ms).
const SILENT_READINGS: u32 = 5;

/// What one reading did to the current note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteChange {
    /// Nothing changed.
    None,
    /// A note started from silence.
    Started(u8),
    /// The note that was sounding ended.
    Ended(u8),
    /// One note ended and another started in the same moment.
    Changed { from: u8, to: u8 },
}

/// Follows the readings and decides when notes start, change and end.
#[derive(Debug, Default)]
pub struct NoteTracker {
    current: Option<u8>,
    /// The note the voice seems to be starting, and for how many readings.
    candidate: Option<(u8, u32)>,
    /// The note the voice seems to be moving to, and for how many readings.
    /// A few readings with no pitch in between do not start the count
    /// again: a brief break in the voice on the way to the new note is
    /// common, and this is how the measured baseline counted.
    leaving_for: Option<(u8, u32)>,
    silent_readings: u32,
}

impl NoteTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// The note sounding now, if any.
    pub fn current(&self) -> Option<u8> {
        self.current
    }

    /// Takes one reading: the voice's pitch as a fractional MIDI note number,
    /// or `None` when there is no voice (too quiet, or no clear pitch).
    pub fn step(&mut self, pitch: Option<f32>) -> NoteChange {
        let Some(pitch) = pitch else {
            return self.step_silent();
        };
        let nearest = pitch.round().clamp(0.0, 127.0) as u8;
        self.silent_readings = 0;

        let Some(current) = self.current else {
            let agreeing = match self.candidate {
                Some((note, count)) if note == nearest => count + 1,
                _ => 1,
            };
            if agreeing < CONFIRM_READINGS {
                self.candidate = Some((nearest, agreeing));
                return NoteChange::None;
            }
            self.candidate = None;
            self.leaving_for = None;
            self.current = Some(nearest);
            return NoteChange::Started(nearest);
        };

        let closer_by = (pitch - f32::from(current)).abs() - (pitch - f32::from(nearest)).abs();
        if nearest == current || closer_by <= LEAVE_MARGIN_SEMITONES {
            self.leaving_for = None;
            return NoteChange::None;
        }
        let agreeing = match self.leaving_for {
            Some((note, count)) if note == nearest => count + 1,
            _ => 1,
        };
        if agreeing < LEAVE_READINGS {
            self.leaving_for = Some((nearest, agreeing));
            return NoteChange::None;
        }
        self.leaving_for = None;
        self.current = Some(nearest);
        NoteChange::Changed {
            from: current,
            to: nearest,
        }
    }

    fn step_silent(&mut self) -> NoteChange {
        self.candidate = None;
        let Some(current) = self.current else {
            return NoteChange::None;
        };
        self.silent_readings += 1;
        if self.silent_readings < SILENT_READINGS {
            return NoteChange::None;
        }
        self.current = None;
        self.leaving_for = None;
        NoteChange::Ended(current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(tracker: &mut NoteTracker, pitch: Option<f32>, readings: u32) -> Vec<NoteChange> {
        (0..readings)
            .map(|_| tracker.step(pitch))
            .filter(|change| *change != NoteChange::None)
            .collect()
    }

    #[test]
    fn a_note_needs_two_agreeing_readings_to_start() {
        let mut tracker = NoteTracker::new();
        assert_eq!(tracker.step(Some(60.1)), NoteChange::None);
        assert_eq!(tracker.step(Some(59.9)), NoteChange::Started(60));
        assert_eq!(tracker.current(), Some(60));
    }

    #[test]
    fn one_stray_reading_starts_nothing() {
        let mut tracker = NoteTracker::new();
        assert_eq!(tracker.step(Some(72.0)), NoteChange::None);
        assert_eq!(tracker.step(Some(60.0)), NoteChange::None);
        assert_eq!(tracker.step(None), NoteChange::None);
        assert_eq!(tracker.step(Some(60.0)), NoteChange::None);
        assert_eq!(tracker.current(), None);
    }

    #[test]
    fn a_note_ends_after_five_silent_readings_and_not_before() {
        let mut tracker = NoteTracker::new();
        feed(&mut tracker, Some(60.0), 3);
        assert_eq!(feed(&mut tracker, None, 4), vec![]);
        // A reading of the voice in between starts the count again.
        tracker.step(Some(60.0));
        assert_eq!(feed(&mut tracker, None, 4), vec![]);
        assert_eq!(tracker.step(None), NoteChange::Ended(60));
        assert_eq!(tracker.current(), None);
    }

    #[test]
    fn wobbling_around_a_note_does_not_change_it() {
        let mut tracker = NoteTracker::new();
        feed(&mut tracker, Some(60.0), 3);
        // Vibrato reaching 60 cents sharp: nearer to the next note, but not
        // by enough to leave.
        for _ in 0..50 {
            assert_eq!(tracker.step(Some(60.6)), NoteChange::None);
            assert_eq!(tracker.step(Some(59.6)), NoteChange::None);
        }
        assert_eq!(tracker.current(), Some(60));
    }

    #[test]
    fn a_held_new_pitch_changes_the_note_after_twelve_readings() {
        let mut tracker = NoteTracker::new();
        feed(&mut tracker, Some(60.0), 3);
        assert_eq!(feed(&mut tracker, Some(62.0), 11), vec![]);
        assert_eq!(
            tracker.step(Some(62.0)),
            NoteChange::Changed { from: 60, to: 62 }
        );
    }

    #[test]
    fn passing_through_a_note_on_the_way_elsewhere_does_not_sound_it() {
        let mut tracker = NoteTracker::new();
        feed(&mut tracker, Some(60.0), 3);
        // A slide from 60 to 64 that spends only a few readings near each
        // note in between.
        let mut changes = Vec::new();
        for pitch in [61.0, 62.0, 63.0] {
            changes.extend(feed(&mut tracker, Some(pitch), 4));
        }
        changes.extend(feed(&mut tracker, Some(64.0), 12));
        assert_eq!(changes, vec![NoteChange::Changed { from: 60, to: 64 }]);
    }

    #[test]
    fn pitches_outside_the_midi_range_are_held_at_its_ends() {
        let mut tracker = NoteTracker::new();
        assert_eq!(
            feed(&mut tracker, Some(140.0), 2),
            vec![NoteChange::Started(127)]
        );
        let mut tracker = NoteTracker::new();
        assert_eq!(
            feed(&mut tracker, Some(-3.0), 2),
            vec![NoteChange::Started(0)]
        );
    }
}
