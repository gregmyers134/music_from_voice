//! Connects the engine to the real microphone and loudspeaker.
//!
//! - [`audio`] finds the sound cards and runs the streams. It is the only
//!   code in the project that touches the audio library.
//! - [`bridge`] carries microphone audio across to the thread the engine
//!   runs on. It touches no device, so it is fully tested without one.
//! - [`meters`] holds the dropout counter, the load meter and the other
//!   figures the audio threads keep for the interface to show.
//!
//! MIDI ports (`MID`) join this crate when MIDI is built.

pub mod audio;
pub mod bridge;
pub mod meters;
mod recent;

pub use audio::{AudioError, DeviceInfo, Request, Session, SessionInfo};
pub use bridge::Controls;
pub use meters::{Meters, Snapshot};
