//! Signals made by formula, shared by the engine's tests.
#![allow(dead_code)]

use engine::{Engine, Event};

/// A steady tone with two overtones, more like a voice than a pure sine,
/// at a level a microphone would comfortably deliver.
pub fn tone(hz: f64, sample_rate: u32, seconds: f64) -> Vec<f32> {
    let samples = (seconds * f64::from(sample_rate)).round() as usize;
    (0..samples)
        .map(|n| {
            let t = n as f64 / f64::from(sample_rate);
            let wave: f64 = [(1.0, 1.0), (2.0, 0.5), (3.0, 0.25)]
                .iter()
                .map(|(k, level)| level * (std::f64::consts::TAU * hz * k * t).sin())
                .sum();
            (0.2 * wave) as f32
        })
        .collect()
}

pub fn silence(sample_rate: u32, seconds: f64) -> Vec<f32> {
    vec![0.0; (seconds * f64::from(sample_rate)).round() as usize]
}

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
