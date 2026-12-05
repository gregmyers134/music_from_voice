//! Helpers shared by the engine's tests.
#![allow(dead_code)]

use engine::{Engine, Event};

/// Runs audio through an engine in blocks of `block` samples and returns
/// every event and all the output.
pub fn run(engine: &mut Engine, input: &[f32], block: usize) -> (Vec<Event>, Vec<f32>) {
    let mut events = Vec::new();
    let mut output = vec![0.0; input.len()];
    for (heard, played) in input.chunks(block).zip(output.chunks_mut(block)) {
        engine.process(heard, played);
        engine.take_events(|event| {
            events.push(event);
            true
        });
    }
    (events, output)
}

pub fn milliseconds(samples: u64, sample_rate: u32) -> f64 {
    1000.0 * samples as f64 / f64::from(sample_rate)
}

pub fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}
