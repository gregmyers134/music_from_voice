//! Finding the sound cards and running the streams.
//!
//! This is the only code in the project that touches the audio library,
//! `cpal`, so replacing or working around the library stays inside this file
//! (ADR 0001).
//!
//! # Limits of the walking skeleton
//!
//! - The microphone and the loudspeaker must run at the same sample rate.
//!   The loudspeaker's usual rate is used, and the microphone is asked to
//!   match it. Converting between rates comes with the proper handling of
//!   two devices that keep different time (`TASKS.md`).
//! - Only the first channel of the microphone is heard.
//! - None of this can be run in a cloud session or in CI, which have no
//!   sound cards. It is checked by the owner on a real machine.

use std::fmt;
use std::sync::Arc;
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, ErrorKind, FromSample, Sample, SampleFormat, SizedSample, StreamConfig,
    SupportedBufferSize,
};
use engine::EngineError;

use crate::bridge::{self, Controls, Driver, MicrophoneFeed};
use crate::meters::Meters;

/// A microphone or loudspeaker the system offers (`SET-1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    /// Identifies the device to [`start`]. Not meant to be shown.
    pub id: String,
    /// The name to show.
    pub name: String,
    /// Whether this is the one the system uses unless told otherwise.
    pub is_default: bool,
}

/// What to open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    /// The [`DeviceInfo::id`] of the microphone, or `None` for the system's
    /// usual one.
    pub input: Option<String>,
    /// Likewise for the loudspeaker.
    pub output: Option<String>,
    /// The block size to ask both devices for, in frames (`SET-2`), or
    /// `None` to let the system choose.
    pub buffer_frames: Option<u32>,
}

/// What was opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionInfo {
    pub input_name: String,
    pub output_name: String,
    pub sample_rate: u32,
    pub input_channels: u16,
    pub output_channels: u16,
    /// The block size that was asked for, if one was.
    pub buffer_frames: Option<u32>,
}

/// Running audio: the microphone is being heard and the engine is playing.
/// Dropping it stops both streams.
pub struct Session {
    pub controls: Controls,
    pub info: SessionInfo,
    // Held only to keep the streams running.
    _input: cpal::Stream,
    _output: cpal::Stream,
}

#[derive(Debug)]
pub enum AudioError {
    NoInputDevice,
    NoOutputDevice,
    /// A device that was asked for by id is not there any more.
    DeviceGone(String),
    /// The microphone cannot run at the loudspeaker's sample rate.
    RatesDiffer {
        output_rate: u32,
        input_name: String,
    },
    /// A device delivers samples in a form this version does not read.
    UnsupportedSampleFormat(String),
    /// A device does not offer the block size that was asked for.
    UnsupportedBufferSize {
        device: String,
        asked: u32,
        min: u32,
        max: u32,
    },
    Engine(EngineError),
    /// Anything else the system reported, with what was being attempted.
    System {
        doing: &'static str,
        error: cpal::Error,
    },
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoInputDevice => write!(f, "No microphone was found."),
            Self::NoOutputDevice => write!(f, "No loudspeaker or headphones were found."),
            Self::DeviceGone(id) => write!(f, "The device \"{id}\" is no longer there."),
            Self::RatesDiffer {
                output_rate,
                input_name,
            } => write!(
                f,
                "The microphone \"{input_name}\" cannot run at {output_rate} Hz, the rate the \
                 output uses. This version needs both at the same rate. On a Mac, set them to \
                 the same rate in Audio MIDI Setup."
            ),
            Self::UnsupportedSampleFormat(format) => write!(
                f,
                "A device delivers audio as \"{format}\", which this version cannot read."
            ),
            Self::UnsupportedBufferSize {
                device,
                asked,
                min,
                max,
            } => write!(
                f,
                "\"{device}\" does not offer a buffer of {asked} frames (it offers {}).",
                if min == max {
                    format!("only {min}")
                } else {
                    format!("{min} to {max}")
                }
            ),
            Self::Engine(error) => write!(f, "{error}"),
            Self::System { doing, error } => {
                if error.kind() == ErrorKind::PermissionDenied {
                    write!(
                        f,
                        "The system refused access while {doing}. Allow microphone access for \
                         this application in the system's privacy settings and try again."
                    )
                } else {
                    write!(f, "The system reported a problem while {doing}: {error}")
                }
            }
        }
    }
}

impl std::error::Error for AudioError {}

impl From<EngineError> for AudioError {
    fn from(error: EngineError) -> Self {
        Self::Engine(error)
    }
}

/// Attaches what was being attempted to a system error.
fn while_doing(doing: &'static str) -> impl Fn(cpal::Error) -> AudioError {
    move |error| AudioError::System { doing, error }
}

/// Every microphone the system offers (`SET-1`).
pub fn input_devices() -> Result<Vec<DeviceInfo>, AudioError> {
    let host = cpal::default_host();
    let default = host.default_input_device().and_then(|d| d.id().ok());
    let devices = host
        .input_devices()
        .map_err(while_doing("listing microphones"))?;
    Ok(describe(devices, default))
}

/// Every loudspeaker or headphone output the system offers (`SET-1`).
pub fn output_devices() -> Result<Vec<DeviceInfo>, AudioError> {
    let host = cpal::default_host();
    let default = host.default_output_device().and_then(|d| d.id().ok());
    let devices = host
        .output_devices()
        .map_err(while_doing("listing outputs"))?;
    Ok(describe(devices, default))
}

fn describe(
    devices: impl Iterator<Item = cpal::Device>,
    default: Option<cpal::DeviceId>,
) -> Vec<DeviceInfo> {
    devices
        // A device that cannot say what it is has usually just been
        // unplugged; leave it out of the list.
        .filter_map(|device| {
            let id = device.id().ok()?;
            Some(DeviceInfo {
                name: name_of(&device),
                is_default: Some(&id) == default.as_ref(),
                id: id.to_string(),
            })
        })
        .collect()
}

fn name_of(device: &cpal::Device) -> String {
    device
        .description()
        .map(|description| description.name().to_string())
        .unwrap_or_else(|_| "unnamed device".to_string())
}

fn find(
    host: &cpal::Host,
    wanted: Option<&str>,
    default: Option<cpal::Device>,
    none: AudioError,
) -> Result<cpal::Device, AudioError> {
    match wanted {
        None => default.ok_or(none),
        Some(id) => id
            .parse()
            .ok()
            .and_then(|id| host.device_by_id(&id))
            .ok_or_else(|| AudioError::DeviceGone(id.to_string())),
    }
}

fn check_buffer(
    device: &cpal::Device,
    offered: &SupportedBufferSize,
    asked: Option<u32>,
) -> Result<(), AudioError> {
    match (asked, offered) {
        (Some(asked), &SupportedBufferSize::Range { min, max })
            if !(min..=max).contains(&asked) =>
        {
            Err(AudioError::UnsupportedBufferSize {
                device: name_of(device),
                asked,
                min,
                max,
            })
        }
        // Either nothing particular was asked for, or it is in range, or the
        // device does not say what it offers and the only way to find out is
        // to try.
        _ => Ok(()),
    }
}

/// Opens the microphone and the loudspeaker and starts the engine between
/// them.
pub fn start(request: &Request) -> Result<Session, AudioError> {
    let host = cpal::default_host();
    let input = find(
        &host,
        request.input.as_deref(),
        host.default_input_device(),
        AudioError::NoInputDevice,
    )?;
    let output = find(
        &host,
        request.output.as_deref(),
        host.default_output_device(),
        AudioError::NoOutputDevice,
    )?;

    // The loudspeaker's usual settings decide the sample rate.
    let output_supported = output
        .default_output_config()
        .map_err(while_doing("asking the output for its settings"))?;
    let sample_rate = output_supported.sample_rate();

    // The microphone must match it: its usual settings if they do, otherwise
    // any it offers at that rate, preferring the fewest channels.
    let input_supported = input
        .default_input_config()
        .ok()
        .filter(|config| config.sample_rate() == sample_rate)
        .or_else(|| {
            input
                .supported_input_configs()
                .ok()?
                .filter_map(|range| range.try_with_sample_rate(sample_rate))
                .min_by_key(|config| config.channels())
        })
        .ok_or_else(|| AudioError::RatesDiffer {
            output_rate: sample_rate,
            input_name: name_of(&input),
        })?;

    check_buffer(&input, input_supported.buffer_size(), request.buffer_frames)?;
    check_buffer(
        &output,
        output_supported.buffer_size(),
        request.buffer_frames,
    )?;
    let buffer_size = request
        .buffer_frames
        .map_or(BufferSize::Default, BufferSize::Fixed);
    let input_config = StreamConfig {
        buffer_size,
        ..input_supported.config()
    };
    let output_config = StreamConfig {
        buffer_size,
        ..output_supported.config()
    };

    let (feed, driver, controls) = bridge::link(sample_rate)?;
    let meters = Arc::clone(&controls.meters);

    let input_stream = match input_supported.sample_format() {
        SampleFormat::F32 => input_stream::<f32>(&input, input_config, feed, &meters),
        SampleFormat::I16 => input_stream::<i16>(&input, input_config, feed, &meters),
        SampleFormat::I32 => input_stream::<i32>(&input, input_config, feed, &meters),
        other => return Err(AudioError::UnsupportedSampleFormat(other.to_string())),
    }
    .map_err(while_doing("opening the microphone"))?;

    let output_stream = match output_supported.sample_format() {
        SampleFormat::F32 => output_stream::<f32>(&output, output_config, driver, &meters),
        SampleFormat::I16 => output_stream::<i16>(&output, output_config, driver, &meters),
        SampleFormat::I32 => output_stream::<i32>(&output, output_config, driver, &meters),
        other => return Err(AudioError::UnsupportedSampleFormat(other.to_string())),
    }
    .map_err(while_doing("opening the output"))?;

    input_stream
        .play()
        .map_err(while_doing("starting the microphone"))?;
    output_stream
        .play()
        .map_err(while_doing("starting the output"))?;

    Ok(Session {
        controls,
        info: SessionInfo {
            input_name: name_of(&input),
            output_name: name_of(&output),
            sample_rate,
            input_channels: input_config.channels,
            output_channels: output_config.channels,
            buffer_frames: request.buffer_frames,
        },
        _input: input_stream,
        _output: output_stream,
    })
}

fn input_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mut feed: MicrophoneFeed,
    meters: &Arc<Meters>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels.max(1));
    let callback_meters = Arc::clone(meters);
    device.build_input_stream(
        config,
        // This closure runs on the microphone's audio thread: the
        // audio-thread rule applies to everything inside it.
        move |data: &[T], info: &cpal::InputCallbackInfo| {
            let time = info.timestamp();
            if let Some(delay) = time.callback.checked_duration_since(time.capture) {
                callback_meters.set_input_delay(delay);
            }
            feed.push(
                data.chunks_exact(channels)
                    .map(|frame| f32::from_sample(frame[0])),
            );
        },
        error_callback(meters),
        None,
    )
}

fn output_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mut driver: Driver,
    meters: &Arc<Meters>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels.max(1));
    let sample_rate = config.sample_rate;
    let callback_meters = Arc::clone(meters);
    device.build_output_stream(
        config,
        // This closure runs on the loudspeaker's audio thread: the
        // audio-thread rule applies to everything inside it.
        move |data: &mut [T], info: &cpal::OutputCallbackInfo| {
            // Reading the clock does not wait for anything, so it is allowed
            // here. It is what the load meter is built from.
            let started = Instant::now();
            let time = info.timestamp();
            if let Some(delay) = time.playback.checked_duration_since(time.callback) {
                callback_meters.set_output_delay(delay);
            }

            let frames = data.len() / channels;
            let mut speaker_frames = data.chunks_exact_mut(channels);
            driver.render(frames, |piece| {
                // The engine makes one channel; every loudspeaker gets it.
                for (&sample, frame) in piece.iter().zip(&mut speaker_frames) {
                    frame.fill(T::from_sample(sample));
                }
            });
            // If the system ever hands over part of a frame at the end, it
            // must not be left holding whatever was there before.
            speaker_frames.into_remainder().fill(T::EQUILIBRIUM);
            callback_meters.record_block(started.elapsed(), frames, sample_rate);
        },
        error_callback(meters),
        None,
    )
}

/// What to do when the system reports a fault on a stream. This can be
/// called from an audio thread, so it only bumps counters; the interface
/// reads them and tells the user.
fn error_callback(meters: &Arc<Meters>) -> impl FnMut(cpal::Error) + Send + 'static {
    let meters = Arc::clone(meters);
    move |error| match error.kind() {
        ErrorKind::Xrun => meters.count_system_dropout(),
        ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated => meters.set_device_lost(),
        _ => meters.count_other_error(),
    }
}
