//! The window.
//!
//! It holds no musical logic (`docs/architecture.md`, section 4.1). It asks
//! `devices` to start and stop the audio, sends the engine commands, and
//! draws what the engine reports. It never reaches into the engine: the two
//! run on different threads and talk only through queues and meters.
//!
//! This is the walking skeleton's window: the least that lets a person sing
//! and see and hear the result, and read the figures the owner measures on
//! the reference machine. The designed interface (`UI`) comes later.

// On Windows, do not open a console window beside the application.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod text;
mod watch;

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use devices::audio;
use devices::{AudioError, DeviceInfo, Request, Session, Snapshot};
use eframe::egui;
use engine::{Command, DEFAULT_GATE, DEFAULT_TONE_LEVEL, Event};
use watch::{SilenceWatch, StallWatch};

/// The block sizes offered (`SET-2`). `None` lets the system choose.
const BUFFER_CHOICES: [Option<u32>; 6] =
    [None, Some(64), Some(128), Some(256), Some(512), Some(1024)];

/// The block size chosen until the user picks another. On macOS any device
/// accepts a small block and 128 frames keeps the delay short (`LAT-1`).
/// Elsewhere the system decides: Windows' usual shared mode offers exactly
/// one size, its own, and refuses a request for any other.
fn usual_buffer() -> Option<u32> {
    cfg!(target_os = "macos").then_some(128)
}

/// How long to wait before drawing the next frame while audio runs.
const REDRAW_EVERY: Duration = Duration::from_millis(16);

/// How many of the latest notes the window lists.
const NOTES_SHOWN: usize = 12;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("music_from_voice")
            .with_inner_size([760.0, 800.0])
            .with_min_inner_size([560.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "music_from_voice",
        options,
        Box::new(|_| Ok(Box::new(Window::new()))),
    )
}

struct Window {
    inputs: Vec<DeviceInfo>,
    outputs: Vec<DeviceInfo>,
    /// The devices and block size chosen for the next start.
    request: Request,
    /// The audio, while it is running.
    session: Option<Session>,
    /// Watch each stream for stalling, while audio is running.
    input_watch: StallWatch,
    output_watch: StallWatch,
    /// Watch for a microphone that delivers nothing at all.
    silence_watch: SilenceWatch,
    /// What to tell the user about a stream that has stalled or a
    /// microphone that hears nothing, if either has happened.
    stall_notice: Option<&'static str>,
    /// The last thing that went wrong, shown until the next start.
    problem: Option<String>,

    /// The settings as the sliders show them...
    tone_level: f32,
    gate_db: f32,
    /// ...and as the engine was last told. When they differ, a command is
    /// owed. Keeping both means a command that finds its queue full is simply
    /// sent again on the next frame.
    sent_tone_level: Option<f32>,
    sent_gate_db: Option<f32>,

    /// The latest notes the engine reported, newest last.
    recent_notes: VecDeque<u8>,
    notes_heard: u64,
}

impl Window {
    fn new() -> Self {
        let mut window = Self {
            inputs: Vec::new(),
            outputs: Vec::new(),
            request: Request {
                buffer_frames: usual_buffer(),
                ..Request::default()
            },
            session: None,
            input_watch: StallWatch::new(Instant::now()),
            output_watch: StallWatch::new(Instant::now()),
            silence_watch: SilenceWatch::new(Instant::now()),
            stall_notice: None,
            problem: None,
            tone_level: DEFAULT_TONE_LEVEL,
            gate_db: text::decibels(DEFAULT_GATE),
            sent_tone_level: None,
            sent_gate_db: None,
            recent_notes: VecDeque::with_capacity(NOTES_SHOWN),
            notes_heard: 0,
        };
        window.refresh_devices();
        window
    }

    fn refresh_devices(&mut self) {
        match (audio::input_devices(), audio::output_devices()) {
            (Ok(inputs), Ok(outputs)) => {
                self.inputs = inputs;
                self.outputs = outputs;
            }
            (Err(error), _) | (_, Err(error)) => self.problem = Some(error.to_string()),
        }
        // A chosen device that has gone falls back to the system's usual one.
        let still_there = |chosen: &Option<String>, devices: &[DeviceInfo]| {
            chosen
                .as_ref()
                .is_none_or(|id| devices.iter().any(|device| &device.id == id))
        };
        if !still_there(&self.request.input, &self.inputs) {
            self.request.input = None;
        }
        if !still_there(&self.request.output, &self.outputs) {
            self.request.output = None;
        }
    }

    fn start(&mut self) {
        self.problem = None;
        self.sent_tone_level = None;
        self.sent_gate_db = None;
        self.input_watch = StallWatch::new(Instant::now());
        self.output_watch = StallWatch::new(Instant::now());
        self.silence_watch = SilenceWatch::new(Instant::now());
        self.stall_notice = None;
        match audio::start(&self.request) {
            Ok(session) => self.session = Some(session),
            Err(error @ AudioError::UnsupportedBufferSize { .. }) => {
                self.problem = Some(format!(
                    "{error} Set Buffer to \"{}\" and press Start.",
                    buffer_text(None)
                ));
            }
            Err(error) => self.problem = Some(error.to_string()),
        }
    }

    fn stop(&mut self) {
        self.session = None;
        self.stall_notice = None;
    }

    /// Collects what the engine has reported and sends it what it is owed.
    /// Returns the meters as they stand, while audio is running.
    fn exchange_with_engine(&mut self) -> Option<Snapshot> {
        let session = self.session.as_mut()?;

        while let Ok(event) = session.controls.events.pop() {
            if let Event::NoteOn { note, .. } = event {
                if self.recent_notes.len() == NOTES_SHOWN {
                    self.recent_notes.pop_front();
                }
                self.recent_notes.push_back(note);
                self.notes_heard += 1;
            }
        }

        if self.sent_tone_level != Some(self.tone_level)
            && session
                .controls
                .commands
                .push(Command::SetToneLevel(self.tone_level))
                .is_ok()
        {
            self.sent_tone_level = Some(self.tone_level);
        }
        if self.sent_gate_db != Some(self.gate_db)
            && session
                .controls
                .commands
                .push(Command::SetGate(text::level_from_decibels(self.gate_db)))
                .is_ok()
        {
            self.sent_gate_db = Some(self.gate_db);
        }

        let seen = session.controls.meters.snapshot();
        if seen.device_lost {
            // `SET-7`: stay running, say what happened, let the user choose
            // another device.
            self.session = None;
            self.problem = Some(
                "A device was disconnected or changed, so the audio has stopped. \
                 Choose the devices to use and press Start."
                    .to_string(),
            );
            self.refresh_devices();
            return None;
        }

        let now = Instant::now();
        let input_stalled = self.input_watch.stalled(seen.input_blocks, now);
        let output_stalled = self.output_watch.stalled(seen.blocks, now);
        let silent = self.silence_watch.silent(seen.reading.level, now);
        self.stall_notice = if output_stalled {
            Some("The output has stopped asking for sound. Press Stop, then Start.")
        } else if input_stalled {
            Some("The microphone has stopped delivering sound. Press Stop, then Start.")
        } else if silent {
            Some(
                "The microphone is delivering complete silence. Check that the system allows \
                 this application to use the microphone (on a Mac: System Settings, Privacy & \
                 Security, Microphone), and that the microphone is not muted. Then press Stop \
                 and Start.",
            )
        } else {
            None
        };
        Some(seen)
    }

    fn draw_setup(&mut self, ui: &mut egui::Ui) {
        let running = self.session.is_some();
        ui.add_enabled_ui(!running, |ui| {
            egui::Grid::new("setup").num_columns(2).show(ui, |ui| {
                ui.label("Microphone");
                device_menu(ui, "input", &self.inputs, &mut self.request.input);
                ui.end_row();

                ui.label("Output");
                device_menu(ui, "output", &self.outputs, &mut self.request.output);
                ui.end_row();

                ui.label("Buffer");
                egui::ComboBox::from_id_salt("buffer")
                    .selected_text(buffer_text(self.request.buffer_frames))
                    .show_ui(ui, |ui| {
                        for choice in BUFFER_CHOICES {
                            ui.selectable_value(
                                &mut self.request.buffer_frames,
                                choice,
                                buffer_text(choice),
                            );
                        }
                    });
                ui.end_row();
            });
        });

        ui.horizontal(|ui| {
            if running {
                if ui.button("Stop").clicked() {
                    self.stop();
                }
            } else {
                if ui.button("Start").clicked() {
                    self.start();
                }
                if ui.button("Look for devices again").clicked() {
                    self.refresh_devices();
                }
            }
        });
        ui.label(
            "Use headphones. With loudspeakers the microphone hears the tone and the note never \
             ends.",
        );
        if let Some(problem) = &self.problem {
            ui.colored_label(ui.visuals().error_fg_color, problem);
        }
        if let Some(notice) = self.stall_notice {
            ui.colored_label(ui.visuals().warn_fg_color, notice);
        }
    }

    fn draw_voice(&mut self, ui: &mut egui::Ui, seen: Option<&Snapshot>) {
        let reading = seen.map(|seen| seen.reading).unwrap_or_default();
        ui.vertical_centered(|ui| {
            let note = match reading.note {
                Some(note) => text::note_text(note),
                None => "–".to_string(),
            };
            ui.label(egui::RichText::new(note).size(120.0).strong());
            ui.label(if seen.is_some() {
                text::pitch_text(&reading)
            } else {
                "Press Start, then sing or hum a steady note.".to_string()
            });
        });

        ui.add_space(8.0);
        egui::Grid::new("voice").num_columns(2).show(ui, |ui| {
            ui.label("Input level");
            let level = text::decibels(reading.level);
            ui.add(
                egui::ProgressBar::new(text::meter_fraction(reading.level))
                    .desired_width(320.0)
                    .text(if level.is_finite() {
                        format!("{level:.0} dB")
                    } else {
                        "silent".to_string()
                    }),
            );
            ui.end_row();

            ui.label("Sensitivity");
            ui.add(
                egui::Slider::new(&mut self.gate_db, text::QUIETEST_DB..=-20.0)
                    .fixed_decimals(0)
                    .suffix(" dB"),
            )
            .on_hover_text(
                "Sound quieter than this is ignored. Set it just above the level the meter \
                 shows when you are silent.",
            );
            ui.end_row();

            ui.label("Tone loudness");
            ui.add(egui::Slider::new(&mut self.tone_level, 0.0..=1.0).fixed_decimals(2));
            ui.end_row();
        });

        let notes: Vec<String> = self
            .recent_notes
            .iter()
            .map(|&note| text::note_text(note))
            .collect();
        ui.label(format!(
            "Notes heard: {}    Latest: {}",
            self.notes_heard,
            notes.join("  ")
        ));
    }

    fn draw_health(&self, ui: &mut egui::Ui, seen: &Snapshot) {
        let Some(session) = &self.session else {
            return;
        };
        ui.heading("Audio health");
        egui::Grid::new("health")
            .num_columns(2)
            .striped(true)
            .show(ui, |ui| {
                for (label, value) in text::health_lines(seen, &session.info) {
                    ui.label(label);
                    ui.label(value);
                    ui.end_row();
                }
            });
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let seen = self.exchange_with_engine();
        if self.session.is_some() {
            // Keep redrawing while audio runs, so that the note and the
            // meters keep up with the voice (`UI-5` asks for 30 frames a
            // second or more; this gives about 60). Asking for a redraw
            // "as soon as possible" instead would, on a machine whose
            // graphics do not wait for the screen, redraw without pause and
            // take processor time from the audio. With no audio the window
            // only redraws when something happens.
            ui.ctx().request_repaint_after(REDRAW_EVERY);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("music_from_voice");
                ui.label("Walking skeleton: sing a note and hear a plain tone follow it.");
                ui.separator();
                self.draw_setup(ui);
                ui.separator();
                self.draw_voice(ui, seen.as_ref());
                if let Some(seen) = &seen {
                    ui.separator();
                    self.draw_health(ui, seen);
                }
            });
        });
    }
}

fn buffer_text(frames: Option<u32>) -> String {
    match frames {
        Some(frames) => format!("{frames} frames"),
        None => "Let the system choose".to_string(),
    }
}

/// A menu of devices, with the system's usual one as the first choice.
fn device_menu(ui: &mut egui::Ui, id: &str, devices: &[DeviceInfo], chosen: &mut Option<String>) {
    let usual = devices
        .iter()
        .find(|device| device.is_default)
        .map_or("The system's usual device".to_string(), |device| {
            format!("The system's usual device ({})", device.name)
        });
    let selected = match chosen {
        None => usual.clone(),
        Some(id) => devices
            .iter()
            .find(|device| &device.id == id)
            .map_or("A device that is no longer there".to_string(), |device| {
                device.name.clone()
            }),
    };
    egui::ComboBox::from_id_salt(id)
        .width(360.0)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            ui.selectable_value(chosen, None, usual);
            for device in devices {
                ui.selectable_value(chosen, Some(device.id.clone()), &device.name);
            }
        });
    if devices.is_empty() {
        ui.label("none found");
    }
}
