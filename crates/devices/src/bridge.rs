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
//! where a block is the largest either stream has used. That margin is delay
//! the player hears, which is why it is no larger. Three things can go wrong
//! and each is counted in the [`Meters`]:
//!
//! - **A gap**: the loudspeaker needs audio the microphone has not delivered.
//!   The engine hears silence for the missing part, and the margin is built
//!   up again before more is taken.
//! - **A skip**: audio has piled up to four times the margin, which happens
//!   when the microphone's clock runs faster than the loudspeaker's. The
//!   oldest is thrown away, because playing it all would add delay for good.
//! - **An overflow**: the queue itself is full. The newest audio is dropped.
//!
//! Gaps and skips are a crude answer to two devices that keep slightly
//! different time. The proper answer, stretching the input by a tiny amount,
//! is listed in `TASKS.md`.

use std::sync::Arc;

use engine::{Command, Engine, EngineError, Event};
use rtrb::{Consumer, Producer, RingBuffer};

use crate::meters::Meters;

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
    Ok((
        MicrophoneFeed {
            queue: microphone_in,
            meters: Arc::clone(&meters),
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
        self.meters.note_input_block(offered);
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
        let margin = self.meters.largest_block();
        let mut waiting = self.microphone.slots();

        if self.filling && waiting >= frames + margin {
            self.filling = false;
        }
        let mut from_microphone = 0;
        if !self.filling {
            if waiting > frames + SKIP_AT * margin {
                let excess = waiting - (frames + margin);
                if let Ok(oldest) = self.microphone.read_chunk(excess) {
                    oldest.commit_all();
                    waiting -= excess;
                    self.meters.count_input_skip();
                }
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
        self.meters.set_waiting_frames(self.microphone.slots());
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
