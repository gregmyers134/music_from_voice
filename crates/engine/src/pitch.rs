//! Pitch following: how high is the voice right now?
//!
//! This is a port of the baseline measured in `docs/measurements.md`
//! (sections 3 and 6): the YIN method, run over three window lengths at once.
//! A short window answers quickly but can only see high notes; a long window
//! sees low notes but answers later. Each window "vouches" only for pitches it
//! can see two full cycles of, and the longest window that is confident wins.
//!
//! Everything here looks only at audio that has already arrived.

/// Something that can read a pitch from the most recent audio.
///
/// Listening methods sit behind small interfaces like this one so that a
/// better method can replace the baseline without disturbing the rest of the
/// engine (`docs/architecture.md`, section 4.2).
pub trait PitchFollower {
    /// How many of the most recent samples [`read`](Self::read) wants to see.
    fn window(&self) -> usize;

    /// The pitch of the audio in `recent`, in hertz, or `None` when there is
    /// no clear pitch. `recent` holds exactly [`window`](Self::window)
    /// samples, oldest first.
    ///
    /// This runs on the audio thread: it must not ask for memory, take a
    /// lock, or do anything else that could take an unpredictable time.
    fn read(&mut self, recent: &[f32]) -> Option<f32>;
}

/// The lowest pitch each window is responsible for, shortest window first.
const WINDOW_FLOORS_HZ: [f32; 3] = [300.0, 150.0, 75.0];

/// Above this the follower does not look. C6, the top of the range in
/// `PIT-1`, is 1047 Hz.
const CEILING_HZ: f64 = 1100.0;

/// How periodic the audio must be before a reading is trusted. Lower is
/// stricter. 0.15 is the value the measurements used.
const THRESHOLD: f32 = 0.15;

/// A window vouches only for pitches a little above its floor, where it sees
/// two full cycles with room to spare.
const FLOOR_MARGIN: f32 = 1.05;

/// The measured baseline: YIN over three window lengths.
pub struct MultiWindowYin {
    sample_rate: f32,
    /// The longest period, in samples, each window can see. Shortest first.
    periods: [usize; 3],
    /// The shortest period worth considering, from [`CEILING_HZ`].
    shortest_period: usize,
    /// Working space for one window's result, set aside once so that reading
    /// a pitch never asks for memory.
    work: Box<[f32]>,
}

impl MultiWindowYin {
    pub fn new(sample_rate: u32) -> Self {
        let rate = f64::from(sample_rate);
        let periods = WINDOW_FLOORS_HZ.map(|floor| (rate / f64::from(floor)).ceil() as usize);
        let longest = periods[periods.len() - 1];
        Self {
            sample_rate: sample_rate as f32,
            periods,
            shortest_period: ((rate / CEILING_HZ) as usize).max(2),
            work: vec![0.0; longest + 1].into_boxed_slice(),
        }
    }

    /// One window's opinion: the pitch and how unsure it is (0 is certain).
    fn read_window(&mut self, frame: &[f32], period: usize) -> Option<(f32, f32)> {
        debug_assert_eq!(frame.len(), 2 * period);
        let curve = &mut self.work[..=period];
        if !normalised_difference(frame, period, curve) {
            return None;
        }

        // The first lag that is periodic enough, followed down to the bottom
        // of its dip. If none is, fall back to the deepest dip anywhere; the
        // caller will see from the depth that it is not to be trusted.
        let search = self.shortest_period..period;
        let mut lag = match search.clone().find(|&t| curve[t] < THRESHOLD) {
            Some(mut t) => {
                while t + 1 < period && curve[t + 1] < curve[t] {
                    t += 1;
                }
                t
            }
            None => search.min_by(|&a, &b| curve[a].total_cmp(&curve[b]))?,
        };
        if lag == 0 {
            lag = 1;
        }

        // The true period usually falls between two whole samples. Fit a
        // parabola through the dip and its neighbours to find where.
        let (before, at, after) = (curve[lag - 1], curve[lag], curve[lag + 1]);
        let bend = before - 2.0 * at + after;
        let offset = if bend.abs() > 1e-12 {
            (0.5 * (before - after) / bend).clamp(-1.0, 1.0)
        } else {
            0.0
        };
        Some((self.sample_rate / (lag as f32 + offset), at))
    }
}

impl PitchFollower for MultiWindowYin {
    fn window(&self) -> usize {
        2 * self.periods[self.periods.len() - 1]
    }

    fn read(&mut self, recent: &[f32]) -> Option<f32> {
        debug_assert_eq!(recent.len(), self.window());
        let mut best = None;
        for (index, floor) in WINDOW_FLOORS_HZ.into_iter().enumerate() {
            let period = self.periods[index];
            let frame = &recent[recent.len() - 2 * period..];
            if let Some((hz, unsureness)) = self.read_window(frame, period)
                && unsureness < THRESHOLD
                && hz > floor * FLOOR_MARGIN
            {
                // Windows run shortest first, so a longer confident window
                // replaces a shorter one.
                best = Some(hz);
            }
        }
        best
    }
}

/// YIN's "cumulative mean normalised difference": for each lag from 0 to
/// `period`, how different the first half of the frame is from the same audio
/// `lag` samples later, scaled so that the values do not depend on loudness.
/// A deep dip at some lag means the audio repeats with that period.
///
/// Returns `false`, leaving `curve` unusable, when the frame is silent.
fn normalised_difference(frame: &[f32], period: usize, curve: &mut [f32]) -> bool {
    let head = &frame[..period];
    curve[0] = 1.0;
    let mut running = 0.0f64;
    for lag in 1..=period {
        let difference = squared_difference(head, &frame[lag..lag + period]);
        running += f64::from(difference);
        curve[lag] = if running > 0.0 {
            (f64::from(difference) * lag as f64 / running) as f32
        } else {
            1.0
        };
    }
    running > 1e-9
}

/// The sum of squared differences between two equally long stretches of audio.
///
/// This is where nearly all of the engine's processor time goes. Adding into
/// eight running totals rather than one lets the compiler process eight
/// samples per instruction, and the fixed order keeps the result identical on
/// every machine.
fn squared_difference(a: &[f32], b: &[f32]) -> f32 {
    const LANES: usize = 8;
    let mut totals = [0.0f32; LANES];
    let mut a_chunks = a.chunks_exact(LANES);
    let mut b_chunks = b.chunks_exact(LANES);
    for (x, y) in (&mut a_chunks).zip(&mut b_chunks) {
        for lane in 0..LANES {
            let d = x[lane] - y[lane];
            totals[lane] += d * d;
        }
    }
    let mut sum: f32 = totals.iter().sum();
    for (x, y) in a_chunks.remainder().iter().zip(b_chunks.remainder()) {
        let d = x - y;
        sum += d * d;
    }
    sum
}

/// A pitch in hertz as a MIDI note number with a fraction: 69.0 is the A
/// above middle C (440 Hz), and each whole number is one semitone.
pub fn hz_to_midi(hz: f32) -> f32 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

/// The frequency of a MIDI note number in hertz.
pub fn midi_to_hz(note: f32) -> f32 {
    440.0 * 2.0f32.powf((note - 69.0) / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone with a few overtones, more like a voice than a pure sine.
    fn tone(hz: f64, sample_rate: u32, samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|n| {
                let t = n as f64 / f64::from(sample_rate);
                let wave: f64 = [(1.0, 1.0), (2.0, 0.5), (3.0, 0.25)]
                    .iter()
                    .map(|(k, level)| level * (std::f64::consts::TAU * hz * k * t).sin())
                    .sum();
                (0.3 * wave) as f32
            })
            .collect()
    }

    fn cents_between(a: f32, b: f32) -> f32 {
        1200.0 * (a / b).log2()
    }

    #[test]
    fn note_numbers_and_frequencies_agree() {
        assert_eq!(hz_to_midi(440.0), 69.0);
        assert!((midi_to_hz(60.0) - 261.6256).abs() < 0.001);
        assert!((hz_to_midi(midi_to_hz(40.0)) - 40.0).abs() < 1e-4);
    }

    /// `PIT-2`: on generated tones the detected pitch is within 10 cents of
    /// the truth, across the range in `PIT-1` (E2 to C6), including pitches
    /// that fall between notes, at both common sample rates.
    #[test]
    fn steady_tones_are_read_within_ten_cents() {
        let mut worst: f32 = 0.0;
        for sample_rate in [44_100, 48_000] {
            let mut yin = MultiWindowYin::new(sample_rate);
            let window = yin.window();
            // E2 is MIDI note 40 and C6 is 84. Step in thirds of a semitone.
            for step in 0..=(84 - 40) * 3 {
                let truth = midi_to_hz(40.0 + step as f32 / 3.0);
                let audio = tone(f64::from(truth), sample_rate, window);
                let heard = yin
                    .read(&audio)
                    .unwrap_or_else(|| panic!("no pitch found for {truth} Hz"));
                let error = cents_between(heard, truth).abs();
                assert!(
                    error <= 10.0,
                    "{truth} Hz at {sample_rate} Hz was read as {heard} Hz, {error} cents out"
                );
                worst = worst.max(error);
            }
        }
        println!("PIT-2: worst error on generated tones {worst:.2} cents (limit 10)");
    }

    #[test]
    fn silence_and_noise_have_no_pitch() {
        let mut yin = MultiWindowYin::new(48_000);
        let window = yin.window();
        assert_eq!(yin.read(&vec![0.0; window]), None);

        // A fixed pseudo-random sequence, so the test is the same every run.
        let mut state = 0x2545_F491u32;
        let noise: Vec<f32> = (0..window)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                (state as f32 / u32::MAX as f32) - 0.5
            })
            .collect();
        assert_eq!(yin.read(&noise), None);
    }
}
