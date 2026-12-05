//! The audio-thread rule (ADR 0003): while it is processing, the engine must
//! never ask the system for memory or give any back. The guard that counts
//! the requests is in the `test_support` crate.

use engine::{Command, Engine, Event};
use test_support::{count_memory_requests, silence, tone};

#[test]
fn processing_never_asks_for_memory() {
    let sample_rate = 48_000;
    // Everything is prepared before the watch starts, as it would be before
    // the sound card starts calling.
    let mut audio = silence(sample_rate, 0.2);
    for hz in [98.0, 440.0, 1_000.0, 262.0] {
        audio.extend(tone(hz, sample_rate, 0.3));
        audio.extend(silence(sample_rate, 0.1));
    }
    let mut output = vec![0.0f32; audio.len()];
    let mut engine = Engine::new(sample_rate).unwrap();
    let mut events = [None::<Event>; 64];

    let (seen, requests) = count_memory_requests(|| {
        let mut seen = 0;
        for (index, block) in [1usize, 64, 128, 333, 1_024]
            .into_iter()
            .cycle()
            .enumerate()
        {
            let done = engine.clock() as usize;
            if done == audio.len() {
                break;
            }
            let end = (done + block).min(audio.len());
            engine.apply(Command::SetToneLevel(0.1 + (index % 5) as f32 * 0.1));
            engine.apply(Command::SetGate(0.004));
            engine.process(&audio[done..end], &mut output[done..end]);
            engine.take_events(|event| {
                events[seen] = Some(event);
                seen += 1;
                true
            });
            std::hint::black_box(engine.reading());
        }
        seen
    });

    assert_eq!(seen, 8, "the test did not exercise notes: {events:?}");
    assert_eq!(requests, 0, "the engine asked for memory while processing");
}
