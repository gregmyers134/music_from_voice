//! The audio-thread rule (ADR 0003): while it is processing, the engine must
//! never ask the system for memory or give any back, because either can take
//! an unpredictable time and make the sound stutter.
//!
//! This test swaps in a memory allocator that counts every request made on
//! this thread while a flag is up, then runs the engine through everything
//! it does on the audio thread and requires the count to be zero.
//!
//! It only sees the paths this test exercises, and it does not see locks or
//! other slow calls, so the rule is also checked in code review.

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

use engine::{Command, Engine, Event};

struct CountingAllocator;

static REQUESTS: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// Up while this thread is doing what the audio thread would do.
    static WATCHING: Cell<bool> = const { Cell::new(false) };
}

fn count() {
    // `try_with` because a thread that is shutting down may free memory
    // after its flag is gone; that is not the audio path.
    if WATCHING.try_with(Cell::get).unwrap_or(false) {
        REQUESTS.fetch_add(1, Ordering::Relaxed);
    }
}

// Safety: every call is passed straight to the system allocator, which
// upholds the contract; this only counts on the way through.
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

fn watch<T>(work: impl FnOnce() -> T) -> (T, usize) {
    let before = REQUESTS.load(Ordering::Relaxed);
    WATCHING.set(true);
    let result = work();
    WATCHING.set(false);
    (result, REQUESTS.load(Ordering::Relaxed) - before)
}

#[test]
fn the_guard_itself_notices_an_allocation() {
    let (_, requests) = watch(|| drop(std::hint::black_box(vec![1u8; 64])));
    assert!(requests >= 2, "an allocation and a free went unnoticed");
}

#[test]
fn processing_never_asks_for_memory() {
    let sample_rate = 48_000;
    // Everything is prepared before the watch starts, as it would be before
    // the sound card starts calling.
    let mut audio = common::silence(sample_rate, 0.2);
    for hz in [98.0, 440.0, 1_000.0, 262.0] {
        audio.extend(common::tone(hz, sample_rate, 0.3));
        audio.extend(common::silence(sample_rate, 0.1));
    }
    let mut output = vec![0.0f32; audio.len()];
    let mut engine = Engine::new(sample_rate).unwrap();
    let mut events = [None::<Event>; 64];

    let (seen, requests) = watch(|| {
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
