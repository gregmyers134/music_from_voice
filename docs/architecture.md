# Architecture

- **Status:** Proposed. Waiting for the owner's approval (the merge of its pull
  request). Nothing is scaffolded until then.
- **Date:** 2026-12-05
- **Phase:** 3 (architecture)
- **Reads from:** `docs/spec.md` (what to build), `docs/measurements.md` (what
  the signal processing needs)
- **Decision records:** `docs/adr/0001` to `0003`

This document proposes the stack and the shape of the code. It answers the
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
3. **`storage`** reads and writes project files and exports WAV, MP3 and MIDI
   files.
4. **`app`** is the window the user sees.
5. **`harness`** is a small command-line program that runs the engine over
   audio files and prints what it detected. Tests and measurements use it.

**Why this shape.** Three things in the spec are hard, and each is answered by
keeping the engine pure:

| The spec asks for | How the shape answers it |
| --- | --- |
| It must feel like an instrument (`LAT-1` to `LAT-4`) | The engine runs on the sound card's own thread and is written so that it never waits for anything. |
| Everything must be testable without a microphone (`TEST-1`) | The engine only ever sees samples, so a file is as good as a microphone. |
| Export and reload must give identical results (`EXP-7`, `PRJ-3`) | The engine counts time in samples, not in clock time, so the same input always gives the same output. |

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
| Language | Rust (stable) | Fast enough for real-time audio, with no pauses for memory clean-up. The compiler catches whole classes of mistakes that crash audio software written in C++. One build tool, one test tool and one lock file for every platform. | 0001 |
| Audio in and out | `cpal` | The established Rust library for sound cards on macOS and Windows. | 0001 |
| MIDI ports | `midir` | The established Rust library for MIDI ports. | 0001 |
| Interface | `egui` (through `eframe`) | The interface is written in the same language as the engine, drawn by the graphics card, and custom drawing such as the pitch wheel is direct. | 0002 |
| Project files | `serde` with a versioned format | The standard Rust way to read and write data. | Format decided, with its own record, when the recorder is built (build step 3) |
| Tests | `cargo test`, plus the `harness` over the test corpus | Built into the language's tools. | 0003 |
| Checks | `cargo fmt`, `cargo clippy`, `cargo deny` | Formatting, common mistakes, and a licence and security check of every dependency (`LIC-1`, `LIC-2`). | - |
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
    engine -->|note and drum events| devices
    devices --> midi([MIDI port])

    app <-->|commands and status,\nthrough queues| engine
    app --> storage
    storage -->|offline render| engine
    storage --> files[(Project, WAV,\nMP3, MIDI files)]

    harness -->|samples from files| engine
    corpus[(Test corpus)] --> harness
```

### 4.1 The parts

| Part | What it does | What it may depend on | Spec areas |
| --- | --- | --- | --- |
| `engine` | Listening (pitch, triggers, vowels, loudness), deciding (key, stickiness, bend, chords, arpeggiator, modulation), sound (instruments, drum kits, vocoder, limiter), and the recorder (transport, loop, tracks, quantize, undo). | Maths libraries only. No devices, files, clock, threads or screen. | PIT, KEY, STK, BND, TRG, CHD, MOD, SND, ARP, REC, LAT-1, LAT-2, LAT-4, PERF |
| `devices` | Lists and opens sound cards and MIDI ports, runs the engine on the sound card's thread, copes with a device disappearing. | `engine`, `cpal`, `midir` | SET-1, SET-2, SET-7, MID, LAT-3 |
| `storage` | Project save and load; WAV, MP3 and MIDI export, which renders by running the engine faster than real time. | `engine`, file-format libraries | PRJ, EXP |
| `app` | The window: four tabs, transport bar, pitch wheel, calibration wizard. Holds no musical logic. | All of the above, `egui` | UI, SET-3 to SET-8 |
| `harness` | Command-line runner: audio file in, events and scores out. | `engine`, `storage` | TEST |

In Rust each part is a separate "crate" in one workspace. A crate can only use
what it declares as a dependency, so the rule "the engine never touches a
device" is enforced by the compiler, not by good intentions. It also means a
cloud session can build and test the engine on Linux with nothing installed,
even though the full application is only supported on macOS and Windows.

### 4.2 Inside the engine

Sound flows through the engine in four stages, once per block of samples:

1. **Listen.** Measure loudness. Depending on the instrument being played
   (`TRG-8`), either follow the pitch or watch for hits and work out which
   trained sound each one is. Follow the vowel for modulation.
2. **Decide.** Turn what was heard into musical events: snap to the key,
   apply stickiness and bend, expand a note into a chord, run the arpeggiator,
   apply modulation assignments.
3. **Record and play back.** Advance the transport. Write new events onto the
   armed track. Read the events already on the other tracks for this stretch
   of the loop.
4. **Sound.** Play every event, live or recorded, on its instrument. Mix, and
   keep the result below clipping (`SND-6`).

Each listening method sits behind a small interface (a pitch follower, a hit
detector, a hit classifier, a vowel follower). The measurements used simple
baselines for each; trigger accuracy in particular is expected to need better
methods later, and an interface lets one be swapped without disturbing the
rest. The first versions will be ports of the measured baselines, so their
behaviour is already known.

### 4.3 Threads, and the rule for the audio thread

A thread is one line of work the computer runs alongside others. The
application has four:

| Thread | What runs on it | May it wait? |
| --- | --- | --- |
| Audio | The engine, called by the sound card every few milliseconds | **Never** |
| Interface | `egui`, drawing and reacting to the user | Briefly |
| Worker | Slow jobs: training a trigger, saving, loading, exporting | Yes |
| MIDI | Sending events to the MIDI port | Yes |

The audio thread has one rule, and most audio bugs come from breaking it: **it
must never do anything that could take an unpredictable time.** In practice
(ADR 0003):

- No asking the system for memory. Everything is set aside before it starts.
- No locks shared with other threads.
- No files, no printing, no network.

The audio thread talks to the others only through fixed-size queues that never
block: commands come in ("the key is now D minor"), and events and meter
readings go out. If a queue is full, the audio thread drops the least
important message and carries on; it never waits.

Tests enforce the rule: they run the engine with a guard that fails the test
if the engine asks for memory while processing.

### 4.4 Who owns the project

The interface side owns the project (settings, trained sounds, recorded
tracks). The engine holds a working copy shaped for fast playback. A change
made in the interface is sent to the engine as a complete replacement value
through a queue; what was recorded on the audio thread flows back the same
way. Neither side ever reaches into the other's memory. This is also what
makes "undo the last recording pass" (`REC-5`) simple: the interface side
still has the earlier value.

The details of this hand-over belong to the recorder work (build step 3) and
will get their own decision record there, together with the project file
format.

## 5. Where the milliseconds go

The spec's round-trip limit for a pitched note at 150 Hz and above is 45 ms on
the reference machine with 128-sample buffers at 48 kHz (`LAT-3`).

| Stage | Time | Set by |
| --- | --- | --- |
| Microphone into the computer, one buffer | 2.7 ms | Buffer size |
| Hand-over from the input stream to the output stream | up to 2.7 ms | `cpal` gives the two a stream each (ADR 0001) |
| Sound card's own input and output delay | roughly 5 to 10 ms | Hardware; an estimate, not yet measured |
| Engine hears enough to name the note | 14 ms median measured, 25 ms allowed | `LAT-2` |
| Computer out to the loudspeaker, one buffer | 2.7 ms | Buffer size |
| **Total** | **about 27 to 43 ms, against 45 ms allowed** | |

The low end uses the measured engine figure and the high end the engine's
full allowance. For a trigger's first sound the limit is 25 ms with 10 ms for
the engine, which leaves 15 ms for everything else: about 8 ms of buffers and
hand-over plus the hardware's own delay. That is tight. The hardware figure
is an estimate until `LAT-3` is measured on the reference machine in the
walking skeleton, which is one reason the skeleton comes next.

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

The interface holds no musical logic, so little of the product's behaviour
depends on tests that click through a window.

## 7. The walking skeleton this leads to

Phase 4 builds the thinnest slice that touches every part. Proposed:

> Sing into the microphone and hear a plain tone follow the pitch, with the
> detected note shown in a window; and a test that feeds a generated tone
> through the same engine from a file and checks the note.

That exercises `engine`, `devices`, `app` and `harness`, the audio-thread
rule, a corpus test and CI on both platforms, with almost no features. It is
also the first chance to measure `LAT-3` on the reference machine.

## 8. Risks and open points

| Risk or open point | What it could mean | Plan |
| --- | --- | --- |
| Low latency on Windows | `cpal` only offers Windows' standard shared audio mode, which adds more delay than macOS. The round-trip targets (`LAT-3`) are set only for the reference Mac. | Measure on a Windows machine once the skeleton runs. ADR 0001 gives the options if it is too slow; all of them stay inside `devices`. |
| Two audio streams, not one | The microphone and loudspeaker run as separate streams that must be bridged, which costs a little latency and needs care if their clocks differ. | Built and measured in the walking skeleton. |
| A MIDI port on Windows | `midir` can create a MIDI port on macOS but not on Windows. | The spec already has a fallback (`MID-5`): on Windows the user selects an existing port. See ADR 0001. |
| MP3 export and licences | Every MP3 encoder found is under the LGPL licence, which `LIC-1` does not allow as written. macOS has no built-in MP3 encoder; Windows has one. | Not needed until build step 6, and cheap to change, so it is an open decision for the owner (section 9), not a decision record. |
| The reference Mac's system version | The current `cpal` needs macOS 14.2 or later. | The owner confirms. |
| `egui` looks plain by default | The interface must look designed (`UI-1`, `UI-7`). | It is fully themeable; the look is designed with the interface work. ADR 0002 says what switching would cost. |
| Trigger accuracy | The largest measured risk in the product. | An architecture cannot fix it, only leave room: the classifier is replaceable (4.2) and `TRG-10` gives it longer to listen. |
| Rust is unfamiliar | The owner is learning; Rust has a steeper start than most languages. | The compiler's strictness is also what keeps short-lived sessions from leaving subtle bugs. Reasons are written down as the code is. |
| Drum and instrument sounds | "Acoustic" drums are hard to generate convincingly, and samples need a licence (`SND-7`). | Start with generated sounds; look for public-domain samples when the kits are built (build step 2). |

## 9. What the owner is asked to confirm

Merging this pull request confirms:

1. Rust, with `cpal`, `midir` and `egui` (ADRs 0001 and 0002).
2. The five-part shape and the audio-thread rule (ADR 0003).
3. The walking skeleton proposed in section 7 as the next phase.

After that, and not before, the walking skeleton scaffolds the workspace.

Two questions do not block the merge but need an answer from the owner:

- **Is the reference Mac on macOS 14.2 or later?**
- **MP3 export (`EXP-3`), needed at build step 6.** Every MP3 encoder found is
  LGPL-licensed. The options:
  1. Allow one stated exception to `LIC-1`: use the LAME encoder as a
     separate library file shipped beside the application. This is the use
     the LGPL was written to permit, and the application's own code stays
     Apache 2.0. Recommended, because MP3 was asked for by name.
  2. Use each system's own encoder. Windows has one; macOS does not, so MP3
     export would be Windows-only.
  3. Replace MP3 with a format that has a permissively licensed encoder,
     such as FLAC or Ogg Vorbis. This changes the requirements.
