//! The hand-over between the microphone and the loudspeaker.
//!
//! The audio library gives the microphone and the loudspeaker a stream each,
//! on separate threads (ADR 0001). The engine runs where the loudspeaker
//! asks for sound, so microphone audio has to cross from one thread to the
//! other:
//!
//! ```text
//! microphone thread                 loudspeaker thread
//! MicrophoneFeed --[ queue ]-->  Driver --> engine --> loudspeaker
//! ```
//!
//! Nothing in this file touches a device, so all of it is tested without
//! one. Everything here runs on an audio thread and follows the audio-thread
//! rule (`docs/architecture.md`, section 4.3): no asking for memory, no
//! locks, no files. The queues are fixed in size and never block.
//!
//! # How much audio is kept waiting
//!
//! The two threads are called at slightly uneven moments, so the driver
//! keeps a safety margin of microphone audio waiting in the queue: one block,
//! where a block is the largest either stream has used in the last second or
//! two. That margin is delay the player hears, which is why it is no larger,
//! and why a single odd, oversized block is forgotten rather than widening
//! the margin for good. Four things can happen and each is counted in the
//! [`Meters`]:
//!
//! - **A gap**: the loudspeaker needs audio the microphone has not delivered.
//!   The engine hears silence for the missing part, and the margin is built
//!   up again before more is taken.
//! - **A trim**, counted as a skip: for a whole second there has never been
//!   less left waiting than a block of each stream together (which, when
//!   the two use the same block size, is twice the margin). The surplus is
//!   delay with no purpose, so the oldest audio is thrown away to bring the
//!   least left waiting back to one margin. This happens after a gap that
//!   was refilled too generously, and whenever the microphone's clock runs
//!   a little faster than the loudspeaker's. A trim never takes the margin
//!   itself, even if the microphone is late at that moment.
//! - **A skip**: audio has suddenly piled up to four times the margin, as
//!   after the loudspeaker thread was held up. The oldest is thrown away at
//!   once rather than a second later.
//! - **An overflow**: the queue itself is full. The newest audio is dropped.
//!
//! Gaps, trims and skips are a crude answer to two devices that keep slightly
//! different time. The proper answer, stretching the input by a tiny amount,
//! is listed in `TASKS.md`.

use std::sync::Arc;

use engine::{Command, Engine, EngineError, Event};
use rtrb::{Consumer, Producer, RingBuffer};

use crate::meters::Meters;
use crate::recent::Recent;

/// The microphone queue holds this much audio. Far more than is ever kept
/// waiting; the room is there so that a stall on the loudspeaker side does
/// not immediately lose input.
const MICROPHONE_QUEUE_SECONDS: f64 = 0.5;

/// Room for commands from the interface that have not been carried out yet.
const COMMAND_CAPACITY: usize = 64;

/// Room for events the interface has not collected yet. If this fills, the
/// engine keeps the events and offers them again (`engine::Engine::take_events`).
const EVENT_CAPACITY: usize = 1024;

/// The driver works through a request in pieces of at most this many frames.
const PIECE: usize = 1024;

/// Audio piling up beyond this many times the safety margin is skipped.
const SKIP_AT: usize = 4;

/// The microphone thread's end: puts what it hears into the queue.
pub struct MicrophoneFeed {
    queue: Producer<f32>,
    meters: Arc<Meters>,
    /// The sizes of the blocks the microphone has delivered lately.
    blocks: Recent,
}

/// The loudspeaker thread's end: runs the engine.
pub struct Driver {
    engine: Engine,
    microphone: Consumer<f32>,
    commands: Consumer<Command>,
    events: Producer<Event>,
    meters: Arc<Meters>,
    heard: Box<[f32]>,
    played: Box<[f32]>,
    /// True while the safety margin is being built up, at the start and
    /// after a gap. The engine hears silence meanwhile.
    filling: bool,
    /// How many frames the microphone queue holds.
    queue_frames: usize,
    /// The sizes of the blocks the loudspeaker has asked for lately.
    blocks: Recent,
    /// How much audio has been left waiting after each block lately.
    left_waiting: Recent,
}

/// The interface's end.
pub struct Controls {
    /// Send a command to the engine. `push` fails if the queue is full; the
    /// interface can simply try again on its next frame.
    pub commands: Producer<Command>,
    /// The events the engine has reported, oldest first.
    pub events: Consumer<Event>,
    pub meters: Arc<Meters>,
}

/// Creates an engine for `sample_rate` and the three ends that connect it to
/// the microphone thread, the loudspeaker thread and the interface. All the
/// memory any of them will use is set aside here.
pub fn link(sample_rate: u32) -> Result<(MicrophoneFeed, Driver, Controls), EngineError> {
    let engine = Engine::new(sample_rate)?;
    let queue_frames = (f64::from(sample_rate) * MICROPHONE_QUEUE_SECONDS) as usize;
    let (microphone_in, microphone_out) = RingBuffer::new(queue_frames);
    let (commands_in, commands_out) = RingBuffer::new(COMMAND_CAPACITY);
    let (events_in, events_out) = RingBuffer::new(EVENT_CAPACITY);
    let meters = Arc::new(Meters::new());
    // "Lately" is the last one to two seconds (`Recent` explains why it is
    // not exact).
    let lately = sample_rate as usize;
    Ok((
        MicrophoneFeed {
            queue: microphone_in,
            meters: Arc::clone(&meters),
            blocks: Recent::new(lately),
        },
        Driver {
            engine,
            microphone: microphone_out,
            commands: commands_out,
            events: events_in,
            meters: Arc::clone(&meters),
            heard: vec![0.0; PIECE].into_boxed_slice(),
            played: vec![0.0; PIECE].into_boxed_slice(),
            filling: true,
            queue_frames,
            blocks: Recent::new(lately),
            left_waiting: Recent::new(lately),
        },
        Controls {
            commands: commands_in,
            events: events_out,
            meters,
        },
    ))
}

impl MicrophoneFeed {
    /// Takes one block from the microphone: one sample for each frame.
    pub fn push(&mut self, frames: impl ExactSizeIterator<Item = f32>) {
        let offered = frames.len();
        self.blocks.note(offered as u32, offered);
        self.meters.note_input_block(offered, self.blocks.largest());
        let room = self.queue.slots().min(offered);
        if room < offered {
            self.meters.count_input_overflow();
        }
        if let Ok(space) = self.queue.write_chunk_uninit(room) {
            space.fill_from_iter(frames);
        }
    }
}

impl Driver {
    /// Produces `frames` frames of sound for the loudspeaker. `write` is
    /// handed the sound, one channel, in one or more pieces in order.
    pub fn render(&mut self, frames: usize, mut write: impl FnMut(&[f32])) {
        while let Ok(command) = self.commands.pop() {
            self.engine.apply(command);
        }

        self.meters.note_output_block(frames);
        self.blocks.note(frames as u32, frames);
        let output_block = self.blocks.largest() as usize;
        let input_block = self.meters.recent_input_block();
        let margin = output_block.max(input_block);
        // With less than a block of each stream left waiting, nothing is
        // surplus: a normal start can leave anything up to that.
        let trim_at = output_block + input_block;
        let mut waiting = self.microphone.slots();

        // The margin is built up once a block and the margin are waiting. A
        // block so large that the queue cannot hold that much starts when
        // the queue is full instead, or it would wait for ever.
        if self.filling && waiting >= (frames + margin).min(self.queue_frames) {
            self.filling = false;
            self.left_waiting.forget();
        }
        let mut from_microphone = 0;
        if !self.filling {
            let surplus = if waiting > frames + SKIP_AT * margin {
                // A sudden pile-up: keep one block and the margin.
                waiting - (frames + margin)
            } else {
                // A standing surplus: bring the least left waiting back to
                // the margin. The least is from earlier blocks, and the
                // microphone may be late just now, so never take more than
                // leaves this block and the margin.
                match self.left_waiting.smallest() {
                    Some(least) if least as usize >= trim_at => {
                        (least as usize - margin).min(waiting.saturating_sub(frames + margin))
                    }
                    _ => 0,
                }
            };
            if surplus > 0
                && let Ok(oldest) = self.microphone.read_chunk(surplus)
            {
                oldest.commit_all();
                waiting -= surplus;
                self.meters.count_input_skip();
                self.left_waiting.forget();
            }
            if waiting < frames {
                self.meters.count_input_gap();
                self.filling = true;
            }
            from_microphone = waiting.min(frames);
        }

        let mut left = frames;
        while left > 0 {
            let piece = left.min(PIECE);
            let real = from_microphone.min(piece);
            let heard = &mut self.heard[..piece];
            if self
                .microphone
                .pop_entire_slice(&mut heard[..real])
                .is_err()
            {
                // Cannot happen: `real` frames were counted as waiting above
                // and only this thread takes any out. If it ever did, the
                // engine must still hear something defined.
                heard[..real].fill(0.0);
            }
            heard[real..].fill(0.0);
            self.engine.process(heard, &mut self.played[..piece]);
            write(&self.played[..piece]);
            from_microphone -= real;
            left -= piece;
        }

        let events = &mut self.events;
        self.engine.take_events(|event| events.push(event).is_ok());
        self.meters.set_reading(self.engine.reading());
        self.meters.set_events_lost(self.engine.events_lost());
        let left_waiting = self.microphone.slots();
        self.meters.set_waiting_frames(left_waiting);
        if !self.filling {
            self.left_waiting.note(left_waiting as u32, frames);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_support::{count_memory_requests, silence, tone};

    const RATE: u32 = 48_000;

    /// Plays the part of the two audio threads, taking turns: the microphone
    /// delivers a block, then the loudspeaker asks for one.
    fn run(
        feed: &mut MicrophoneFeed,
        driver: &mut Driver,
        audio: &[f32],
        input_block: usize,
        output_block: usize,
    ) -> Vec<f32> {
        let mut played = Vec::new();
        let mut blocks = audio.chunks(input_block);
        let mut owed = 0;
        loop {
            // Keep the two sides level: the loudspeaker asks whenever the
            // microphone has delivered enough for another block.
            if owed < output_block {
                match blocks.next() {
                    Some(block) => {
                        feed.push(block.iter().copied());
                        owed += block.len();
                    }
                    None => break,
                }
            } else {
                driver.render(output_block, |piece| played.extend_from_slice(piece));
                owed -= output_block;
            }
        }
        played
    }

    fn events(controls: &mut Controls) -> Vec<Event> {
        std::iter::from_fn(|| controls.events.pop().ok()).collect()
    }

    fn note_then_silence() -> Vec<f32> {
        let mut audio = silence(RATE, 0.2);
        audio.extend(tone(440.0, RATE, 0.5));
        audio.extend(silence(RATE, 0.3));
        audio
    }

    #[test]
    fn a_sung_note_crosses_the_bridge_and_is_reported() {
        let (mut feed, mut driver, mut controls) = link(RATE).unwrap();
        let played = run(&mut feed, &mut driver, &note_then_silence(), 128, 128);

        assert!(matches!(
            events(&mut controls)[..],
            [
                Event::NoteOn { note: 69, .. },
                Event::NoteOff { note: 69, .. }
            ]
        ));
        assert!(played.iter().any(|sample| sample.abs() > 0.1));

        let seen = controls.meters.snapshot();
        assert_eq!(
            (seen.input_gaps, seen.input_skips, seen.input_overflows),
            (0, 0, 0)
        );
        assert_eq!(seen.reading.note, None);
        assert_eq!(seen.events_lost, 0);
    }

    /// The safety margin is one block: after the start, the audio left
    /// waiting settles at exactly that, and no more delay builds up.
    #[test]
    fn one_block_is_kept_waiting_as_a_safety_margin() {
        for block in [64, 128, 256, 512] {
            let (mut feed, mut driver, controls) = link(RATE).unwrap();
            run(
                &mut feed,
                &mut driver,
                &vec![0.0; block * 100],
                block,
                block,
            );
            let seen = controls.meters.snapshot();
            assert_eq!(seen.waiting_frames as usize, block, "block of {block}");
            assert_eq!((seen.input_gaps, seen.input_skips), (0, 0));
        }
    }

    /// The engine hears the microphone delayed by the margin, and otherwise
    /// exactly: what comes out is what the engine alone gives for the same
    /// audio with that much silence in front.
    #[test]
    fn the_engine_hears_exactly_what_the_microphone_delivered() {
        let audio = note_then_silence();
        let (mut feed, mut driver, _controls) = link(RATE).unwrap();
        let played = run(&mut feed, &mut driver, &audio, 128, 128);

        // The first request finds one block waiting, which is not yet a
        // block plus the margin, so the engine hears one block of silence.
        let mut delayed = silence(RATE, 128.0 / f64::from(RATE));
        delayed.extend(&audio);
        let mut expected = vec![0.0; played.len()];
        Engine::new(RATE)
            .unwrap()
            .process(&delayed[..played.len()], &mut expected);
        assert!(played == expected);
    }

    #[test]
    fn streams_with_different_block_sizes_still_work() {
        for (input_block, output_block) in [(480, 128), (128, 480), (441, 512)] {
            let (mut feed, mut driver, mut controls) = link(RATE).unwrap();
            run(
                &mut feed,
                &mut driver,
                &note_then_silence(),
                input_block,
                output_block,
            );
            assert!(
                matches!(
                    events(&mut controls)[..],
                    [
                        Event::NoteOn { note: 69, .. },
                        Event::NoteOff { note: 69, .. }
                    ]
                ),
                "microphone blocks of {input_block}, loudspeaker blocks of {output_block}"
            );
            let seen = controls.meters.snapshot();
            assert_eq!(
                (seen.input_gaps, seen.input_skips, seen.input_overflows),
                (0, 0, 0),
                "microphone blocks of {input_block}, loudspeaker blocks of {output_block}"
            );
        }
    }

    #[test]
    fn a_microphone_that_falls_behind_is_counted_as_a_gap_and_recovered_from() {
        let (mut feed, mut driver, controls) = link(RATE).unwrap();
        run(&mut feed, &mut driver, &[0.0; 128 * 40], 128, 128);
        assert_eq!(controls.meters.snapshot().input_gaps, 0);

        // The loudspeaker asks three times with nothing new delivered. The
        // first request uses up the margin; the second finds nothing.
        let mut played = 0;
        for _ in 0..3 {
            driver.render(128, |piece| played += piece.len());
        }
        assert_eq!(played, 3 * 128, "the loudspeaker must always be filled");
        assert_eq!(controls.meters.snapshot().input_gaps, 1);

        // Once the microphone delivers again, the margin is rebuilt and the
        // flow carries on with no further gaps.
        run(&mut feed, &mut driver, &[0.0; 128 * 40], 128, 128);
        let seen = controls.meters.snapshot();
        assert_eq!(seen.input_gaps, 1);
        assert_eq!(seen.waiting_frames, 128);
    }

    #[test]
    fn audio_that_piles_up_is_skipped_to_keep_the_delay_short() {
        let (mut feed, mut driver, controls) = link(RATE).unwrap();
        run(&mut feed, &mut driver, &[0.0; 128 * 40], 128, 128);

        // The microphone delivers ten blocks with the loudspeaker asking for
        // none, as if its clock ran fast.
        for _ in 0..10 {
            feed.push(std::iter::repeat_n(0.0, 128));
        }
        driver.render(128, |_| {});
        let seen = controls.meters.snapshot();
        assert_eq!(seen.input_skips, 1);
        assert_eq!(seen.waiting_frames, 128, "back to the safety margin");
    }

    /// Some systems now and then ask for one block far larger than the rest.
    /// It causes a gap, and the margin is rebuilt with that large block in
    /// mind, but the extra delay must not stay for good.
    #[test]
    fn one_oversized_request_does_not_add_delay_for_good() {
        let (mut feed, mut driver, controls) = link(RATE).unwrap();
        let second = vec![0.0; RATE as usize];
        run(&mut feed, &mut driver, &second, 480, 480);
        assert_eq!(controls.meters.snapshot().waiting_frames, 480);

        driver.render(1_056, |_| {});
        run(&mut feed, &mut driver, &second[..480 * 20], 480, 480);
        let seen = controls.meters.snapshot();
        assert_eq!(seen.input_gaps, 1);
        assert!(
            seen.waiting_frames > 2 * 480,
            "the margin is rebuilt generously at first"
        );

        // A few seconds later the large block is forgotten and the surplus
        // has been trimmed away, once.
        for _ in 0..4 {
            run(&mut feed, &mut driver, &second, 480, 480);
        }
        let seen = controls.meters.snapshot();
        assert_eq!(seen.waiting_frames, 480, "back to one block");
        assert_eq!((seen.input_gaps, seen.input_skips), (1, 1));
    }

    /// The same with streams whose blocks differ in size, as when the system
    /// chooses them: afterwards no more is left waiting than before.
    #[test]
    fn one_oversized_request_does_not_add_delay_when_block_sizes_differ() {
        for (input_block, output_block) in [(480, 128), (128, 480), (441, 512)] {
            let (mut feed, mut driver, controls) = link(RATE).unwrap();
            let second = vec![0.0; RATE as usize];
            // The least left waiting after any block, over a second.
            let least_over_a_second = |feed: &mut MicrophoneFeed, driver: &mut Driver| {
                let mut least = u32::MAX;
                for block in second.chunks(input_block * output_block) {
                    run(feed, driver, block, input_block, output_block);
                    least = least.min(controls.meters.snapshot().waiting_frames);
                }
                least
            };
            least_over_a_second(&mut feed, &mut driver);
            let before = least_over_a_second(&mut feed, &mut driver);

            driver.render(1_056, |_| {});
            for _ in 0..5 {
                least_over_a_second(&mut feed, &mut driver);
            }
            let after = least_over_a_second(&mut feed, &mut driver);
            let margin = input_block.max(output_block) as u32;
            assert!(
                after <= before.max(margin),
                "microphone blocks of {input_block}, loudspeaker blocks of {output_block}: \
                 {before} frames were left waiting at least before, {after} after"
            );
        }
    }

    /// A trim removes the surplus, never the margin itself: if it falls due
    /// at a moment when the microphone happens to be late, one margin is
    /// still left waiting afterwards.
    #[test]
    fn a_trim_leaves_the_safety_margin_even_when_the_microphone_is_late() {
        // An oversized request, then a steady flow, in which the microphone
        // is late for the block numbered `late_at`. Returns the number of
        // the block at which the surplus was trimmed, and the least left
        // waiting from that block on.
        let trimmed_at = |late_at: Option<usize>| {
            let (mut feed, mut driver, controls) = link(RATE).unwrap();
            run(&mut feed, &mut driver, &vec![0.0; RATE as usize], 480, 480);
            driver.render(1_056, |_| {});
            let mut trimmed = None;
            let mut least = u32::MAX;
            for block in 0..500 {
                let deliver = |feed: &mut MicrophoneFeed| feed.push(std::iter::repeat_n(0.0, 480));
                if late_at != Some(block) {
                    deliver(&mut feed);
                }
                driver.render(480, |_| {});
                let seen = controls.meters.snapshot();
                if seen.input_skips > 0 {
                    trimmed.get_or_insert(block);
                    least = least.min(seen.waiting_frames);
                }
                if late_at == Some(block) {
                    deliver(&mut feed);
                }
            }
            assert_eq!(controls.meters.snapshot().input_gaps, 1);
            (trimmed.expect("the surplus was never trimmed"), least)
        };

        let (block, least) = trimmed_at(None);
        assert_eq!(least, 480);
        let (_, least_when_late) = trimmed_at(Some(block));
        assert_eq!(least_when_late, 480, "the trim took the margin as well");
    }

    /// A microphone whose clock runs a little fast delivers slightly more
    /// than the loudspeaker uses. The surplus is trimmed a block at a time,
    /// so the delay stays near the margin and nothing is ever missing.
    #[test]
    fn a_microphone_that_runs_slightly_fast_is_trimmed_little_by_little() {
        let (mut feed, mut driver, controls) = link(RATE).unwrap();
        let mut most_left_waiting = 0;
        // Twenty seconds, with one block in every hundred delivered twice:
        // a clock 1% fast, far worse than any real device.
        for block in 0..2_000 {
            feed.push(std::iter::repeat_n(0.0, 480));
            if block % 100 == 99 {
                feed.push(std::iter::repeat_n(0.0, 480));
            }
            driver.render(480, |_| {});
            most_left_waiting = most_left_waiting.max(controls.meters.snapshot().waiting_frames);
        }
        let seen = controls.meters.snapshot();
        assert_eq!(seen.input_gaps, 0);
        assert!(seen.input_skips >= 8, "{} trims", seen.input_skips);
        assert!(
            most_left_waiting <= 4 * 480,
            "{most_left_waiting} frames were left waiting at worst"
        );
    }

    /// A steady flow is left alone: nothing is trimmed however long it runs.
    #[test]
    fn a_steady_flow_is_never_trimmed() {
        for (input_block, output_block) in [(128, 128), (480, 128), (128, 480), (441, 512)] {
            let (mut feed, mut driver, controls) = link(RATE).unwrap();
            let audio = vec![0.0; 10 * RATE as usize];
            run(&mut feed, &mut driver, &audio, input_block, output_block);
            let seen = controls.meters.snapshot();
            assert_eq!(
                (seen.input_gaps, seen.input_skips, seen.input_overflows),
                (0, 0, 0),
                "microphone blocks of {input_block}, loudspeaker blocks of {output_block}"
            );
        }
    }

    /// A block so large that the queue cannot hold a block and the margin
    /// together must still get through, not leave the engine deaf.
    #[test]
    fn blocks_too_large_for_the_margin_still_reach_the_engine() {
        let (mut feed, mut driver, mut controls) = link(RATE).unwrap();
        // The queue holds 24,000 frames; a block and the margin would be
        // 24,576.
        let mut audio = tone(440.0, RATE, 2.0);
        audio.extend(silence(RATE, 1.0));
        run(&mut feed, &mut driver, &audio, 12_288, 12_288);
        assert!(
            events(&mut controls)
                .iter()
                .any(|event| matches!(event, Event::NoteOn { note: 69, .. })),
            "the engine never heard the microphone"
        );
    }

    #[test]
    fn a_full_microphone_queue_drops_the_newest_audio_and_counts_it() {
        let (mut feed, _driver, controls) = link(RATE).unwrap();
        // The queue holds half a second; deliver a whole second.
        for _ in 0..100 {
            feed.push(std::iter::repeat_n(0.0, 480));
        }
        assert_eq!(controls.meters.snapshot().input_overflows, 50);
    }

    #[test]
    fn commands_from_the_interface_reach_the_engine() {
        let (mut feed, mut driver, mut controls) = link(RATE).unwrap();
        controls.commands.push(Command::SetToneLevel(0.0)).unwrap();
        let played = run(&mut feed, &mut driver, &note_then_silence(), 128, 128);
        assert!(played.iter().all(|&sample| sample == 0.0));
        // The note is still detected; only the tone is silent.
        assert_eq!(events(&mut controls).len(), 2);
    }

    /// "Must arrive" messages (`docs/architecture.md`, 4.3): if the interface
    /// stops collecting events, they wait in order and nothing is lost.
    #[test]
    fn events_wait_when_the_interface_is_not_collecting() {
        let (mut feed, mut driver, mut controls) = link(RATE).unwrap();
        // 600 short notes make 1200 events: more than the queue to the
        // interface holds (1024), fewer than it and the engine's own store
        // (256) hold together.
        let mut audio = Vec::new();
        for _ in 0..600 {
            audio.extend(tone(440.0, RATE, 0.03));
            audio.extend(silence(RATE, 0.03));
        }
        run(&mut feed, &mut driver, &audio, 128, 128);

        let mut collected = events(&mut controls);
        assert_eq!(collected.len(), EVENT_CAPACITY);
        // With room again, the engine hands over the rest.
        run(&mut feed, &mut driver, &silence(RATE, 0.05), 128, 128);
        collected.extend(events(&mut controls));

        assert_eq!(collected.len(), 1_200);
        assert_eq!(controls.meters.snapshot().events_lost, 0);
        for pair in collected.chunks(2) {
            assert!(matches!(
                pair,
                [Event::NoteOn { .. }, Event::NoteOff { .. }]
            ));
        }
    }

    /// The audio-thread rule: neither end of the bridge asks for memory.
    #[test]
    fn neither_audio_thread_asks_for_memory() {
        let (mut feed, mut driver, mut controls) = link(RATE).unwrap();
        let audio = note_then_silence();
        let mut blocks_written = 0;

        let (_, requests) = count_memory_requests(|| {
            for (index, block) in audio.chunks(128).enumerate() {
                feed.push(block.iter().copied());
                // Different request sizes, a gap and a pile-up among them.
                let frames = [128, 128, 64, 192, 0, 256, 2_048][index % 7];
                let _ = controls.commands.push(Command::SetGate(0.004));
                driver.render(frames, |piece| {
                    blocks_written += usize::from(!piece.is_empty());
                });
            }
        });

        assert!(blocks_written > 100);
        assert!(!events(&mut controls).is_empty(), "no notes were exercised");
        assert_eq!(requests, 0, "an audio thread asked for memory");
    }
}
