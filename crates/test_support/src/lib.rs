//! Shared by the tests of the other crates: signals made by formula, and the
//! guard for the audio-thread rule. Never part of the application.
//!
//! # The audio-thread rule guard
//!
//! Code that runs on the sound card's thread must never ask the system for
//! memory or give any back, because either can take an unpredictable time and
//! make the sound stutter (ADR 0003). Any test program that uses this crate
//! runs with a memory allocator that counts every request made inside
//! [`count_memory_requests`]. A test runs the audio-thread code inside it and
//! requires the count to be zero.
//!
//! The guard only sees the paths a test exercises, and it does not see locks
//! or other slow calls, so the rule is also checked in code review.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct CountingAllocator;

thread_local! {
    /// Up while this thread is doing what the audio thread would do. Tests
    /// run side by side on several threads; each watches only itself.
    static WATCHING: Cell<bool> = const { Cell::new(false) };
    static SEEN: Cell<usize> = const { Cell::new(0) };
}

fn count() {
    // `try_with` because a thread that is shutting down may free memory
    // after its flag is gone. That is not the audio path.
    if WATCHING.try_with(Cell::get).unwrap_or(false) {
        let _ = SEEN.try_with(|seen| seen.set(seen.get() + 1));
    }
}

// Safety: every call is passed straight to the system allocator, which
// upholds the contract. This only counts on the way through.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        count();
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count();
        unsafe { System.realloc(pointer, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// Runs `work` and returns its result with the number of times it asked the
/// system for memory or gave some back.
pub fn count_memory_requests<T>(work: impl FnOnce() -> T) -> (T, usize) {
    SEEN.set(0);
    WATCHING.set(true);
    let result = work();
    WATCHING.set(false);
    (result, SEEN.get())
}

/// A steady tone with two overtones, more like a voice than a pure sine, at
/// a level a microphone would comfortably deliver.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guard_notices_memory_being_asked_for_and_given_back() {
        let (_, requests) = count_memory_requests(|| drop(std::hint::black_box(vec![1u8; 64])));
        assert!(requests >= 2, "an allocation and a free went unnoticed");
    }

    #[test]
    fn the_guard_counts_nothing_when_nothing_is_asked_for() {
        let mut total = 0u64;
        let (_, requests) = count_memory_requests(|| {
            for n in 0..1_000u64 {
                total += std::hint::black_box(n);
            }
        });
        assert_eq!(requests, 0);
        assert_eq!(total, 499_500);
    }

    #[test]
    fn a_tone_has_the_length_and_level_asked_for() {
        let audio = tone(440.0, 48_000, 0.5);
        assert_eq!(audio.len(), 24_000);
        let peak = audio.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
        assert!((0.2..0.35).contains(&peak), "peak {peak}");
        assert_eq!(silence(44_100, 0.1), vec![0.0; 4_410]);
    }
}
