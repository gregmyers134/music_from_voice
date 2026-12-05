# Requirements

Phase 1 artifact. These are the owner's product requirements, recorded as
given on 2026-12-05. They are not edited here. `docs/spec.md` is where they are
interpreted, made testable, and where anything unclear is called out.

Two things to know before reading:

- The first line asks for an "exact functional replica" of a commercial
  product. The spec reads this as "an original application with the same kinds
  of capability" and explains why.
- The last line asks for a stack proposal before code. Under the working
  agreement in `CLAUDE.md` that proposal belongs to the architecture phase,
  which follows approval of the spec.

---

Build an exact functional replica of Vochlea Dubler 2—a standalone voice-controlled music production studio that turns singing, humming ("na-na"ing), and beatboxing into real-time musical instruments, basslines, chords, and drum beats—with built-in multi-track recording and audio file export.

### 1. Core Product Overview & Workflow
The app lets a user plug in any standard microphone, calibrate it in seconds, and create full instrumental tracks using only their voice:
- **Melodies & Basslines:** Sing or hum a line and hear it played in real time by a built-in synth/instrument (with octave shift so singing in a normal range can trigger deep sub/synth bass).
- **Beatboxing to Drums:** Make percussive vocal sounds (kick, snare, hi-hat, clap) to trigger velocity-sensitive drum samples in real time.
- **Chords & Harmonies:** Sing a single note and automatically generate full diatonic chords in the chosen key, with an option to split the sung root note to a bass instrument and the upper chord to a separate pad/lead.
- **Record, Layer & Export:** Layer beatboxed drums, hummed basslines, chords, and melodies over a metronome/looper, then save projects and export the final mix (or individual stems) as WAV/MP3 audio files and MIDI (.mid).

### 2. Core DSP & Audio Features to Implement
1. **Microphone Setup & Calibration**
- Support any system microphone/audio interface with an input-device selector and a quick calibration wizard (noise floor threshold + vocal input gain/sensitivity slider).
2. **Real-Time Pitch-to-Note Engine (Play Tab)**
- Low-latency monophonic pitch detection converting vocal pitch to musical notes and vocal volume/envelope to note velocity.
- **Pitch Wheel Visualizer:** Circular compass UI showing live detected pitch, closest quantized note, and active scale notes.
- **Key & Scale Lock:** Key/scale selector (Major, Minor, Pentatonic, Chromatic, Custom) plus Auto Key Detection so sung notes snap cleanly into key.
- **Pitch Stickiness Slider:** Controls how easily the tracker jumps to a new note vs. holding the current note.
- **Pitch Bend Modes:**
- *IntelliBend:* Anchors pitch cleanly when settled on a note, but bends smoothly when the user intentionally slides/vibratos.
- *TruBend:* Continuous, exact pitch-bend tracking.
- **Octave Shift:** Quick +/- octave buttons (essential for turning normal vocal melodies into basslines).
3. **Trainable Beatbox Triggers (Triggers Tab)**
- Transient + timbral classifier where the user can train custom vocal sounds (e.g., record 3–5 takes of their own "boom" kick, "k" snare, "ts" hi-hat) and map each trigger to a drum kit slot (808, acoustic, electronic) or MIDI note, with velocity sensitivity and per-trigger threshold controls.
4. **Chord & Harmony Generator (Chords Tab)**
- Toggleable Chord Mode that maps each scale degree to a chord (presets like Triads, Pop Basic/Advanced, plus custom chord/voicing editing).
- **Split Bass + Chords:** Route the sung root note to a bass channel/sound and the chord notes to a polyphonic synth/pad channel simultaneously.
5. **Expressive Vowel & Envelope Modulation (Assign Tab)**
- Track vocal vowel formants (e.g., "oo", "ah", "ee") and vocal amplitude (envelope follower) as assignable modulation sources (CC-style) with configurable input/output ranges—mapped to parameters like synth filter cutoff, resonance, reverb, or vocoder mix.
6. **Built-In Sound Engine & MIDI Out**
- Include a built-in low-latency sound engine with curated presets (Bass, Lead, Pad, Keys, Pluck, Vocoder-style synth, and 808/Drum kits) plus an optional Arpeggiator.
- Also expose a virtual MIDI output port so power users can optionally route MIDI to external DAWs.
7. **Multi-Track Recorder & Audio File Export**
- Built-in transport (BPM, metronome, count-in, loop length, quantize strength) with multi-track overdubbing (e.g., Track 1: Beatbox Drums, Track 2: Bassline, Track 3: Chords, Track 4: Lead).
- **Save & Export:** Save/load local project files, and render/export the full track or individual tracks as **WAV** and **MP3** audio files (plus **MIDI** `.mid` export).

### 3. UI & Architecture Instructions
- Design a sleek, dark-mode studio interface with clear tabs: **Play** (Pitch Wheel, Key/Scale, Sensitivity, Stickiness, Octave, Chord toggle), **Triggers** (Beatbox pad trainer & drum kit mapper), **Chords** (Chord mapping & voicings), **Assign** (IntelliBend/TruBend, Vowel & Envelope modulation), and a persistent **Transport & Multi-Track Export Bar** at the top/bottom.
- Before writing code, propose the best cross-platform tech stack for low-latency real-time audio DSP, synthesis, and WAV/MP3 export (e.g., Electron/Tauri + Web Audio API / AudioWorklet / WASM DSP, or Python/JUCE), outline the module structure, and ask me to confirm before scaffolding.
