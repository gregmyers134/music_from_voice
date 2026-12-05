# Architecture

- **Status:** Approved by the owner on 2026-12-05, who asked for its pull
  request (6) to be merged. The walking skeleton has been built to it;
  section 7.1 says what exists.
- **Date:** 2026-12-05
- **Phase:** 3 (architecture)
- **Reads from:** `docs/spec.md` (what to build), `docs/measurements.md` (what
  the signal processing needs)
- **Decision records:** `docs/adr/0001` to `0003`

This document sets out the stack and the shape of the code. It answers the
last line of the requirements: propose the stack, outline the modules, and ask
for confirmation before scaffolding.

## 1. The proposal in one page

**Stack.** Write the whole application in **Rust**. Use the `cpal` library to
reach the microphone and loudspeaker, `midir` for MIDI ports, and `egui` for
the interface. All three are permissively licensed, as `LIC-1` needs.

**Shape.** Split the code into five parts with one hard rule between them:

1. **`engine`** does all the listening, deciding and sound-making. It never
   touches a device, a file, a clock or the screen. It is handed blocks of
   microphone samples and hands back blocks of output samples and a list of
   events. Because of that, the same engine code runs live, in tests on
   recorded files, and in export.
2. **`devices`** connects the engine to the real microphone, loudspeaker and
   MIDI ports.
3. **`storage`** reads and writes project files and application settings, and
   exports WAV, MP3 and MIDI files.
4. **`app`** is the window the user sees.
5. **`harness`** is a small command-line program that runs the engine over
   audio files and prints what it detected. Tests and measurements use it.

**Why this shape.** Three things in the spec are hard, and each is answered by
keeping the engine pure:

| The spec asks for | How the shape answers it |
| --- | --- |
| It must feel like an instrument (`LAT-1` to `LAT-4`) | The engine runs on the sound card's own thread and is written so that it never waits for anything. |
| Everything must be testable without a microphone (`TEST-1`) | The engine only ever sees samples, so a file is as good as a microphone. |
| Export and reload must give identical results (`EXP-7`, `PRJ-3`) | The engine has no clock and no randomness of its own, so the same input and settings always give the same output. |

## 2. What the design has to satisfy

These are the requirements that shape the architecture. Everything else in the
spec fits inside whatever these allow.

- **Real time.** A sound must start within 10 ms of a beatbox hit (`LAT-1`)
  and a note within 25 ms (`LAT-2`). The audio work for a block of 128 samples
  must always finish in under 2.7 ms, every time, for ten minutes without one
  miss (`PERF-1`).
- **Testable on files.** Cloud sessions and CI have no microphone or
  loudspeaker. The engine, recorder and export must run from files (`TEST-1`).
- **Repeatable.** The same project exports the same bytes (`EXP-7`), survives
  save and reload exactly (`PRJ-3`), and training always gives the same result
  (`TRG-9`).
- **Two platforms.** macOS and Windows (`PLAT-1`), with the owner's Mac as the
  reference.
- **Offline and private.** No network at all (`PRIV-1`).
- **Licence.** The repository is Apache 2.0, and every dependency must allow
  that (`LIC-1`).
- **What the measurements showed** (`docs/measurements.md`, section 6): pitch
  detection wants several window lengths at once and decisions every 3 ms; a
  note should not start on the first reading; triggers need a classifier that
  learns from a few takes on the user's machine; and what the engine listens
  for switches with the instrument (`TRG-8`).

## 3. The stack

| Part | Choice | Reason | Decision record |
| --- | --- | --- | --- |
| Language | Rust (stable) | Fast enough for real-time audio, with no pauses for memory clean-up. The compiler rejects the memory and threading mistakes that crash software written in C++. One build tool, one test tool and one lock file for every platform. | 0001 |
| Audio in and out | `cpal` | The established Rust library for sound cards on macOS and Windows. | 0001 |
| MIDI ports | `midir` | The established Rust library for MIDI ports. | 0001 |
| Interface | `egui` (through `eframe`) | The interface is written in the same language as the engine, drawn by the graphics card, and custom drawing such as the pitch wheel is direct. | 0002 |
| Project files | `serde` with a versioned format | The standard Rust way to read and write data. | Format decided, with its own record, when the recorder is built (build step 3) |
| Tests | `cargo test`, plus the `harness` over the test corpus | Built into the language's tools. | 0003 |
| Checks | `cargo fmt`, `cargo clippy`, `cargo deny` | Formatting, common mistakes, and a licence and security check of every dependency (`LIC-1`, `LIC-2`). All three run in CI on every pull request. | - |
| CI | GitHub Actions on macOS and Windows | The two supported platforms, free for public repositories. | Set up in the walking skeleton |

Versions are pinned in `Cargo.lock`, which is committed.

**What was not chosen**, in short (the full reasoning is in ADR 0001):

- **C++ with JUCE**, the usual choice for commercial audio software. Its
  licence does not fit an Apache 2.0 repository.
- **C++ with smaller libraries.** Workable, but it gives up the compiler's
  safety checks and needs far more build setup, which is a poor trade for a
  project built mostly by short-lived sessions.
- **A web interface with the browser's audio system** (Electron or similar).
  The browser decides the buffer size and cannot create a MIDI port, so
  `SET-2`, `MID-1` and the latency targets cannot be met.
- **Python**, which the measurement experiments used. It pauses unpredictably
  and is hard to ship as a desktop application.

## 4. How the parts fit together

```mermaid
flowchart LR
    mic([Microphone]) --> devices
    devices -->|samples in| engine
    engine -->|samples out| devices
    devices --> spk([Loudspeaker])
    engine -->|MIDI messages| devices
    devices --> midi([MIDI port])

    app <-->|commands and reports,\nthrough queues| engine
    app --> storage
    storage -->|offline render| engine
    storage --> files[(Project, settings,\nWAV, MP3, MIDI files)]

    harness -->|samples from files| engine
    corpus[(Test corpus)] --> harness
```

### 4.1 The parts

| Part | What it does | What it may depend on | Spec areas |
| --- | --- | --- | --- |
| `engine` | Listening (pitch, triggers, vowels, loudness, and the calibration measurements). Deciding (key, stickiness, bend, chords, arpeggiator, modulation). Sound (instruments, drum kits, vocoder, limiter). The recorder (transport, loop, tracks, quantize, undo). Turning events into MIDI messages, for both the live port and MIDI export. | Maths libraries only. No devices, files, clock, threads or screen. | PIT, KEY, STK, BND, TRG, CHD, MOD, SND, ARP, REC, the measuring in SET-3 to SET-5, MID-2, LAT-1, LAT-2, LAT-4 |
| `devices` | Lists and opens sound cards and MIDI ports, runs the engine on the sound card's thread, sends MIDI, copes with a device disappearing. Because it is the part with a clock, it also keeps the dropout counter, the load meter and the timing log that the owner's measurements read. | `engine`, `cpal`, `midir` | SET-1, SET-2, SET-7, MID-1, MID-3 to MID-5, LAT-3, PERF-1, PERF-2, the timing in UI-5 |
| `storage` | Project save and load. Application settings that are not part of a project: calibration per device (`SET-6`), whether the wizard has run (`SET-8`), saved chord presets (`CHD-4`). WAV, MP3 and MIDI export, which renders by running the engine faster than real time. | `engine`, file-format libraries | PRJ, EXP, SET-6 |
| `app` | The window: four tabs, transport bar, pitch wheel, and the screens of the calibration wizard. Holds no musical logic. | All of the above, `egui` | UI, the wizard's flow in SET-3 and SET-8 |
| `harness` | Command-line runner: audio file in, events and scores out. | `engine`, `storage` | TEST |

In Rust each part is a separate "crate" in one workspace. A crate can only use
what it declares as a dependency, so the rule "the engine never touches a
device" is enforced by the compiler, not by good intentions. It also means a
cloud session can build and test the engine on Linux with nothing installed,
even though the full application is only supported on macOS and Windows.

### 4.2 Inside the engine

Sound flows through the engine in four stages:

1. **Listen.** Measure loudness. Depending on the instrument being played
   (`TRG-8`), either follow the pitch or watch for hits and work out which
   trained sound each one is. Follow the vowel for modulation.
2. **Decide.** Turn what was heard into musical events: snap to the key,
   apply stickiness and bend, expand a note into a chord, run the arpeggiator,
   apply modulation assignments.
3. **Record and play back.** Advance the transport. Write onto the armed
   track, and read what the other tracks hold for this stretch of the loop. A
   track holds note and drum events, and also continuous streams: bend,
   modulation, and for the vocoder-style instrument the shape of the voice
   (`REC-3`). Space for the longest loop (96 seconds) is set aside in
   advance.
4. **Sound.** Play every event, live or recorded, on its instrument. Mix, and
   keep the result below clipping (`SND-6`).

Three choices keep results repeatable:

- **Fixed inner blocks.** Whatever buffer size the sound card uses, the engine
  works through the audio in small blocks of one fixed length. So the result
  does not depend on the buffer size, which differs between machines and, on
  Windows, between one call and the next.
- **Recorded positions are stored in musical time** (fractions of a beat), not
  in samples. A project recorded at 44.1 kHz can then be exported at 48 kHz
  (`EXP-2`), and quantize and tempo work on the same numbers (`REC-6`).
- **Analysis settings are stated in milliseconds** and converted for the
  sample rate in use.

Each listening method sits behind a small interface (a pitch follower, a hit
detector, a hit classifier, a vowel follower). The measurements used simple
baselines for each; trigger accuracy in particular is expected to need better
methods later, and an interface lets one be swapped without disturbing the
rest. The first versions will be ports of the measured baselines, so their
behaviour is already known. So that a better classifier does not break old
projects, a project stores the recorded takes themselves and retrains from
them when it is loaded, which `TRG-9` guarantees gives the same result.

### 4.3 Threads, and the rule for the audio thread

A thread is one line of work the computer runs alongside others.

| Thread | What runs on it | May it wait? |
| --- | --- | --- |
| Audio output | The engine, called by the sound card every few milliseconds | **Never** |
| Audio input | Copies microphone samples into a queue for the engine. Nothing else. | **Never** |
| Interface | `egui`, drawing and reacting to the user | Briefly |
| Worker | Slow jobs: training a trigger, saving, loading, exporting, and freeing memory the engine has finished with | Yes |
| MIDI | Sending messages to the MIDI port. Checks its queue at least every millisecond (`MID-4`). | Yes |

The audio threads have one rule, and most audio glitches come from breaking
it: **they must never do anything that could take an unpredictable time.** In
practice (ADR 0003):

- No asking the system for memory, and no giving it back. Everything is set
  aside before playing starts, and anything finished with is passed to the
  worker thread to free.
- No locks shared with other threads.
- No files, no printing, no network.

The audio thread talks to the others only through fixed-size queues that never
block. Messages are of two kinds:

- **Must arrive:** a note ending, a recorded event, a trigger's final slot, a
  MIDI message. Their queues are sized so that they cannot fill in normal
  use. If one ever is full, the engine keeps the message and sends it on the
  next block. It never waits and never throws one away, because a lost
  note-end is a stuck note (`PIT-7`).
- **May be skipped:** meter readings and the live pitch for the display. If
  the queue is full, the newest reading replaces an old one.

When a device disappears (`SET-7`) the engine stops being called, so `devices`
itself ends every sounding MIDI note and reports the loss to the interface.

The Rust compiler does not enforce the audio-thread rule; it catches memory
and threading mistakes, not slow operations. So a test guard fails the build
if engine code asks for memory during processing. The guard only sees the
paths the tests exercise, so the rule is also a point in every code review.

### 4.4 Who owns the project

Two threads want to change the same thing: the audio thread adds what is
being recorded, and the interface changes settings and edits tracks. The rule
that keeps them from overwriting each other:

- **The engine owns the live project**: the settings in force and the recorded
  tracks. Only the engine changes them.
- **The interface never edits them directly.** It sends a command ("set the
  key to D minor", "clear track 2", "undo the last pass") and the engine
  carries it out between blocks.
- **The engine reports every change back**, and the interface keeps a mirror of
  the project built from those reports. The mirror is what is drawn on screen
  and what `storage` saves.

Loading a project is a command that carries the whole prepared project; the
engine swaps it in and passes the old one to the worker thread to be freed.

The details, and the project file format, belong to the recorder work (build
step 3) and get their own decision record there.

## 5. Where the milliseconds go

The spec's round-trip limits on the reference machine, with 128-sample buffers
at 48 kHz, are 25 ms for a trigger's first sound, 45 ms for a note at 150 Hz
and above, and 60 ms for a lower note (`LAT-3`).

| Stage | Time | Set by |
| --- | --- | --- |
| Microphone into the computer, one buffer | 2.7 ms | Buffer size |
| Hand-over from the input stream to the output stream | 2.7 to 5.3 ms | `cpal` gives the two a stream each (ADR 0001). One buffer if they share a clock, up to two as a safety margin if they do not. |
| Sound card's own input and output delay | roughly 5 to 10 ms | Hardware. An estimate, not yet measured. |
| Computer out to the loudspeaker, one buffer | 2.7 ms | Buffer size |
| **Everything except the engine** | **about 13 to 21 ms** | |

| | Engine | Total | Limit | |
| --- | --- | --- | --- | --- |
| Note, 150 Hz and above | 14 ms measured, 25 ms allowed | 27 to 46 ms | 45 ms | Likely met |
| Note, 82 to 150 Hz | 32 ms measured, 40 ms allowed | 45 to 61 ms | 60 ms | Likely met |
| Trigger's first sound | 10 ms allowed | 23 to 31 ms | 25 ms | **At risk** |

The trigger limit is met only if the hardware and hand-over come in at the
low end of these estimates. If measurement on the reference machine shows it
is missed, the options are: 64-sample buffers, which take about 4 ms off;
an external audio interface with a shorter delay of its own; or raising the
limit, since `LAT-3` is provisional. Getting a real figure for the hardware is
the main reason the walking skeleton comes next.

**Different input and output devices.** `SET-1` lets the user pick any input
and any output. Two separate devices each keep their own time and drift apart
slowly, and may run at different sample rates. `devices` must absorb that by
stretching or squeezing the input by a tiny amount, which is why the
hand-over is given up to two buffers. A Mac's built-in microphone and
loudspeaker are separate devices in this sense.

## 6. How it will be tested

- **Unit tests** inside each part, written with the feature.
- **Corpus tests.** The `harness` runs the engine over the test corpus and
  scores the result by the spec's scoring rules. Criteria with a pass mark
  fail the build when missed. Provisional numbers are reported, not judged
  (`TEST-3`); CI publishes them with every run so a change that makes them
  worse is visible.
- **Golden files** for export: the same project must give the same bytes
  (`EXP-7`, `PRJ-3`), and exported files are read back by independent readers
  (`EXP-8`).
- **Rule tests**: properties that must hold for any input, such as "raising
  stickiness never adds note changes" (`STK-1`) and "every note that starts is
  ended" (`PIT-7`), checked on many generated inputs.
- **The audio-thread rule**, checked as in 4.3.
- **By the owner, on the reference machine:** `LAT-3`, `PERF-1`, `PERF-2`,
  `UI-5`, and how it feels and sounds, from a written checklist (`TEST-4`).
  The counters and the timing log these need are built into `devices`.

The interface holds no musical logic, so little of the product's behaviour
depends on tests that click through a window.

## 7. The walking skeleton this leads to

Phase 4 builds the thinnest slice that touches every part. Proposed:

> Sing into the microphone and hear a plain tone follow the pitch, with the
> detected note shown in a window; and a test that feeds a generated tone
> through the same engine from a file and checks the note.

That exercises `engine`, `devices`, `app` and `harness`, the audio-thread
rule, a corpus test and CI on both platforms, with almost no features. It also
settles the three things this document could only estimate: the hand-over
between the input and output streams, the hardware's own delay (`LAT-3`), and
the dropout counter and load meter (`PERF-1`, `PERF-2`).

### 7.1 What the walking skeleton built

Written when the skeleton was built (2026-12-05), so that this document
matches the code. Nothing here changes a decision above.

- **Four of the five parts exist**: `engine`, `devices`, `app` and `harness`,
  under `crates/`. `storage` does not exist yet, because nothing is saved or
  exported yet. Until it does, the `harness` reads WAV files itself.
- **A sixth crate, `test_support`**, is shared by the tests of the others. It
  holds generated signals and the guard for the audio-thread rule (4.3). It
  is never part of the application.
- **Fixed inner blocks** (4.2) are realised by the engine counting samples: it
  takes a reading of the voice every 2.9 ms whatever block it is handed. A
  test requires identical output for blocks of 1 to 4,096 samples.
- **The hand-over** between the microphone's stream and the loudspeaker's
  (section 5) keeps one block waiting as a safety margin, where a block is
  the largest either stream has used in the last second or two, and counts
  gaps, skips and overflows. Two devices that keep different time are
  handled crudely: a surplus that stays for a second is trimmed away, and a
  shortfall is padded with silence. Stretching the input instead is still
  to do, and so is running the two at different sample rates.
- **Events carry a time in samples**, not yet in musical time. Musical time
  arrives with the transport and recorder (build step 3).
- **"Must arrive" messages** (4.3): the engine keeps events the interface has
  not collected and offers them again. If even its own store fills, it
  counts what it drops and the interface shows the count. The final sizes
  and rule are settled with the recorder.
- **MIDI** is not started; `midir` is not yet a dependency.
- **First figures from the reference Mac** (2026-12-05, in
  `docs/manual-checks.md`): the system reports 6.0 ms and 5.0 ms of hardware
  delay and the hand-over adds 2.9 ms, about 14 ms outside the engine, the
  low end of section 5's estimate. The round trip itself is still an
  estimate built from those figures; measuring it needs the loopback tool
  listed in `TASKS.md`.

## 8. Risks and open points

| Risk or open point | What it could mean | Plan |
| --- | --- | --- |
| The trigger round trip | The 25 ms limit in `LAT-3` may be missed even on the reference Mac (section 5). | Measure in the walking skeleton; the options are in section 5. |
| Low latency on Windows | `cpal` only offers Windows' standard shared audio mode, which adds more delay than macOS. The round-trip targets (`LAT-3`) are set only for the reference Mac. | Measure on a Windows machine once the skeleton runs. ADR 0001 gives the options if it is too slow; all of them stay inside `devices`. |
| Two audio streams, not one | The microphone and loudspeaker run as separate streams that must be bridged, and separate devices drift apart (section 5). | Built and measured in the walking skeleton. |
| A MIDI port on Windows | `midir` can create a MIDI port on macOS but not on Windows. | The spec already has a fallback (`MID-5`): on Windows the user selects an existing port. See ADR 0001. |
| MP3 export and licences | Every MP3 encoder found is under the LGPL licence. | Decided (section 9): the owner allowed LAME as a stated exception to `LIC-1`, shipped as a separate library file. Built at step 6. |
| The reference Mac's system version | The current `cpal` needs macOS 14.2 or later. | Settled: the owner's Mac runs macOS 15. |
| `egui` looks plain by default | The interface must look designed (`UI-1`, `UI-7`). | It is fully themeable; the look is designed with the interface work. ADR 0002 says what switching would cost. |
| Trigger accuracy | The largest measured risk in the product. | An architecture cannot fix it, only leave room: the classifier is replaceable (4.2) and `TRG-10` gives it longer to listen. |
| Processor load | Nothing has measured how much work the engine does per block; the experiments ran offline. | The load meter (`PERF-2`) shows it from the walking skeleton on. ADR 0003 says what to do if it is too high. |
| Rust is unfamiliar | The owner is learning; Rust has a steeper start than most languages. | The compiler's strictness is also what keeps short-lived sessions from leaving subtle bugs. Reasons are written down as the code is. |
| Drum and instrument sounds | "Acoustic" drums are hard to generate convincingly, and samples need a licence (`SND-7`). | Start with generated sounds; look for public-domain samples when the kits are built (build step 2). |

## 9. What the owner confirmed

On 2026-12-05 the owner asked for this document's pull request to be merged,
which confirms:

1. Rust, with `cpal`, `midir` and `egui` (ADRs 0001 and 0002).
2. The five-part shape and the audio-thread rule (ADR 0003).
3. The walking skeleton proposed in section 7 as the next phase.

The owner also answered the two open questions:

- **The reference Mac runs macOS 15**, which meets the audio library's
  minimum of 14.2.
- **MP3 export (`EXP-3`) may use the LAME encoder.** Every MP3 encoder found
  is LGPL-licensed, which `LIC-1` did not allow as written. The owner allowed
  one stated exception: LAME is shipped as a separate library file beside the
  application, with its licence text and a pointer to its source, so that it
  can be replaced as the LGPL requires. The application's own code stays
  Apache 2.0. The alternatives were MP3 on Windows only (macOS has no
  built-in MP3 encoder) or replacing MP3 with another format. The spec
  records the exception in `LIC-1`. The work itself belongs to build step 6.
