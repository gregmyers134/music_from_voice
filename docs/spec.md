# Spec: voice-controlled music studio

- **Status:** Approved by the owner on 2026-12-05 (merge of pull request 3).
  Amended the same day after the measurements and the architecture review;
  the changes are listed in section 9.
- **Date:** 2026-12-05
- **Source:** `docs/requirements.md`
- **Phase:** 2 (spec). No stack, design or code is decided here.

## 1. What is being built

A standalone desktop application that lets one person make a complete
instrumental track with only their voice and a microphone:

1. They sing or hum, and a built-in instrument plays the notes as they sing.
2. They beatbox, and their own trained sounds play drum samples.
3. They sing one note and get a full chord in the chosen key, optionally with
   the root on a bass sound and the chord on a pad.
4. They layer these parts over a metronome and loop, save the project, and
   export audio (WAV, MP3) and MIDI files.

## 2. How to read this spec

- Every requirement has an ID such as `PIT-3`. Tasks, tests and pull requests
  refer to these IDs, so it is always possible to see which requirement a piece
  of work serves and which test proves it.
- Each requirement is written so that it can be checked: by an automated test
  where possible, otherwise by a named manual check.
- **[provisional]** marks a number that is a reasoned target but has not been
  shown to be achievable. Section 9, Q3, says how they are measured. The
  first measurements are in `docs/measurements.md`.
- **[A*n*]** points to an assumption in section 8. An assumption is a default
  chosen where the requirements were silent. Each can be overturned in review.

## 3. Reading of "exact functional replica"

The requirements ask for an exact functional replica of Vochlea Dubler 2. This
spec reads that as: **an original application offering the same kinds of
capability.** Three reasons.

1. **It cannot be tested as written.** "Same as another product" is only
   checkable with that product and a reference set of its behaviour in hand.
   This spec was written from the requirements text, not from the product.
   Every criterion below therefore stands on its own.
2. **Copying a product's identity carries legal risk that copying its ideas
   does not.** Many products turn voice into notes; the idea is open to anyone.
   The risk lies in reusing another company's name, feature names, interface
   look, sounds, presets or text. This repository is public, which makes that
   exposure real. (This is a caution, not legal advice. Whether any patent
   covers this area has not been checked.)
3. **The requirements already go beyond the reference product** by adding
   multi-track recording and audio export, so "exact" could not hold anyway.

What follows from this reading:

- `ORG-1` The application has its own name, visual design, wording, sounds and
  presets. Nothing is taken from the reference product.
- `ORG-2` The two bend modes named in the requirements are called **Anchored
  bend** and **Continuous bend** here.
- `ORG-3` The product name is not yet chosen (section 9, Q2). Until it is,
  documents say "the application".

## 4. Terms

| Term | Meaning |
| --- | --- |
| Note event | A note starting or stopping, with pitch and velocity (loudness, 1 to 127). |
| Cent | One hundredth of a semitone. Used for pitch accuracy. |
| Trigger | A percussive vocal sound the user has trained, which fires a drum sound. |
| Take | One recorded example of a sound, used for training. |
| Deliberate singing | One clear note at a time, sung on "na" or "da" or hummed, in a stated key. What a person does when playing this application, as opposed to performing a song with words. |
| Track | One layer in the recorder, with one instrument. |
| Stem | The audio of one track on its own. |
| Engine latency | Time from something happening in the microphone signal to the matching note or drum event, measured by feeding recorded audio through the engine. Excludes the sound card. |
| Round-trip latency | Time from microphone to loudspeaker on real hardware. Includes the sound card. |
| Test corpus | The set of audio files, with expected results, that automated tests run against. |

## 5. Functional requirements

### 5.1 Microphone setup and calibration (SET)

- `SET-1` The user can choose the input device from every audio input the
  operating system offers, and the output device likewise. [A1]
- `SET-2` The user can choose the audio buffer size from the sizes the device
  supports. [A1]
- `SET-3` A calibration wizard measures the room's background noise for no more
  than 5 seconds and sets a threshold above it. It then asks the user to sing
  and sets input sensitivity. The whole wizard can be finished in under 30
  seconds.
- `SET-4` After calibration, 60 seconds of the test corpus's "room noise"
  recordings produce zero notes and zero triggers.
- `SET-5` A sensitivity slider is available outside the wizard and takes effect
  immediately.
- `SET-6` Calibration is remembered per input device between launches.
- `SET-7` If the selected device disappears, the application stays running,
  says what happened, and lets the user pick another device.
- `SET-8` The wizard runs on first launch and can be re-run at any time.

### 5.2 Pitch to notes (PIT)

- `PIT-1` The engine follows one sung or hummed pitch at a time and emits note
  events. It works across at least E2 to C6 (about 82 Hz to 1047 Hz). [A2]
- `PIT-2` On the corpus's generated tones, the detected pitch is within ±10
  cents of the true pitch.
- `PIT-3` On the corpus's recordings of deliberate singing, with the key and
  scale set to each recording's stated key, the share of correct notes,
  scored as in section 6 ("Scoring"), meets a target. The target is not set
  yet: it is written into this criterion once those recordings exist and two
  independent labellings of them have been scored against each other, because
  the detector cannot be asked to agree with the labels more often than two
  careful people do. Until then the figure is reported, not judged. The same
  figure on expressive singing with words, scored with a chromatic scale, is
  reported too, and never judged. **[provisional]**
- `PIT-4` Notes with the right note name but the wrong octave are no more than
  1% of notes on the corpus. **[provisional]**
- `PIT-5` Velocity follows loudness: the same tone at three rising levels gives
  three strictly rising velocities, all between 1 and 127.
- `PIT-6` A note ends within 60 ms of the voice stopping. **[provisional]**
- `PIT-7` Every note that starts is ended. No input, setting change, device
  change or loop boundary can leave a note sounding forever.
- `PIT-8` Octave shift buttons move emitted notes by whole octaves, from −3 to
  +3. A change applies from the next note and does not cut or strand the
  current one. [A3]

### 5.3 Key and scale (KEY)

- `KEY-1` The user picks a root (12 choices) and a scale: Major, Minor
  (natural), Major pentatonic, Minor pentatonic, Chromatic, or Custom. [A4]
- `KEY-2` In Custom, the user switches each of the 12 pitch classes on or off.
  At least one must be on.
- `KEY-3` Every note starts on a note of the active scale. A sung pitch between
  scale notes goes to the nearest one. On an exact tie, the current note is
  kept if it is one of the two; otherwise the lower one is chosen. (Bend, when
  switched on, then moves the pitch as section 5.4 describes.)
- `KEY-4` Auto key detection: the user starts it and sings; the application
  proposes a key and scale. It changes nothing until the user accepts. [A5]
- `KEY-5` On corpus melodies of 16 notes or more in a major or minor key, the
  proposal is the correct key or its relative major/minor at least 80% of the
  time. **[provisional]**

### 5.4 Stickiness and bend (STK, BND)

- `STK-1` A stickiness control runs from 0% to 100%. On any fixed input,
  raising it never increases the number of note changes.
- `STK-2` The control has a real effect: on a note that wobbles ±70 cents
  around its centre, 0% produces note changes and 100% holds one note.
  **[provisional]**
- `STK-3` With stickiness at 0%, a clean step to an adjacent scale note is
  followed within the latency limit in `LAT-2`.
- `STK-4` Stickiness governs note changes when bend is Off. With bend on,
  `BND-7` decides when a new note starts.
- `BND-1` Bend has three settings: Off, Anchored, Continuous.
- `BND-2` Bend range is adjustable from ±1 to ±12 semitones, default ±2. The
  built-in instruments and the MIDI output use the same range. [A6]
- `BND-3` Off: every note sounds at its exact scale pitch.
- `BND-4` Anchored: while the voice stays within ±30 cents of a scale note,
  the instrument sounds exactly in tune. When the voice slides two semitones
  over half a second, or sings vibrato of ±60 cents, the instrument's pitch
  follows smoothly, within ±15 cents of the voice (allowing for delay as in
  section 6, "Scoring") and without audible steps.
  A slide that comes to rest within ±30 cents of a scale note ends exactly in
  tune on that note. **[provisional]**
- `BND-5` Continuous: the instrument's pitch matches the voice within ±10 cents
  on generated glides and vibrato, the same accuracy as `PIT-2`, allowing for
  delay as in section 6 ("Scoring"). **[provisional]**
- `BND-6` When a slide goes past the bend range, a new note starts and the bend
  returns to centre without a gap or a stuck note.
- `BND-7` With bend on (Anchored or Continuous), an unbroken movement of the
  voice inside the bend range is played as a bend of the sounding note, not as
  a new note. A new note starts only after a break in the voice, or under
  `BND-6`. [A20]

### 5.5 Trainable triggers (TRG)

- `TRG-1` There are 8 trigger slots. [A7]
- `TRG-2` The user trains a slot by recording takes of their own sound. Three
  takes are the minimum; more can be added, up to 12. A slot can be retrained
  or cleared.
- `TRG-3` Each slot is mapped to a slot in the selected drum kit and has a MIDI
  note number (0 to 127), used for the MIDI output and MIDI export. Defaults
  follow the General MIDI drum map (kick 36, snare 38, clap 39, closed hi-hat
  42). A slot can also be set to send its MIDI note only, with no built-in
  sound. All triggers share one MIDI channel (`MID-2`), default 10.
- `TRG-4` Each slot has its own threshold control. Raising it never increases
  the number of times that slot fires on a fixed input, and it has a real
  effect: a quiet corpus take fires the slot at the lowest threshold and does
  not at the highest.
- `TRG-5` Each slot has a velocity-sensitivity control. With it on, a louder
  hit gives a higher velocity; with it off, velocity is fixed.
- `TRG-6` Accuracy: on each of the corpus's trigger sets (three or four
  clearly different sounds from one person, recorded for this purpose), with
  one slot per sound trained on 12 takes, tested on at least 40 further takes
  per sound from the same person, microphone and session, at least 90% are
  correct and no more than 5% are missed, scored as in section 6 ("Scoring").
  The same figures with 5 training takes are reported, not judged.
  **[provisional]**
- `TRG-7` Two hits 85 ms apart are both detected (sixteenth notes at about 176
  beats per minute), tested on corpus recordings made for this purpose.
  **[provisional]**
- `TRG-8` The engine listens for one thing at a time, decided by the
  instrument the voice is playing. With a drum kit it listens for triggers
  and starts no pitched notes; this includes slots set to send MIDI only
  (`TRG-3`). With a melodic instrument it listens for pitch and fires no
  triggers. So each recorder track holds either drums or pitched notes.
  (Listening for both at once is out of scope; see section 7.)
- `TRG-9` Training is deterministic: the same takes always produce the same
  behaviour on the same audio.
- `TRG-10` A hit is heard at once and identified a moment later. A drum sound
  starts on the engine's first guess at the slot, within the limit in
  `LAT-1`. The guess may be corrected once, within the limit in `LAT-4`;
  after that the slot does not change. A correction changes only which drum
  plays, never whether the hit counts or how loud it is. When a guess is
  corrected, the first sound stops and the right one plays, with no click.
  The recorded part and the MIDI export hold one event per hit, placed at the
  start of the sound (`REC-7`) and carrying the final slot. The MIDI output
  sends one event per hit, when the slot is final. [A21]

### 5.6 Chords (CHD)

- `CHD-1` Chord mode is a toggle. When on, each sung scale note plays the chord
  assigned to that scale degree.
- `CHD-2` Three presets are built in, defined for Major and Minor keys in
  appendix A: Triads, Pop Basic, Pop Advanced. The pentatonic scales use the
  chords of their parent major or minor scale. [A8]
- `CHD-3` In Chromatic and Custom scales, presets do not apply. Each pitch
  class plays a single note until the user assigns a chord to it. [A8]
- `CHD-4` The user can edit the chord for any degree: root (any of the 12
  notes), quality (major, minor, diminished, augmented, sus2, sus4, major 7,
  minor 7, dominant 7, major add9, minor add9), inversion, and octave. Every
  built-in preset can be reproduced in the editor. An edited set can be saved
  as a named preset.
- `CHD-5` All notes of a chord start together (within 3 ms of each other) and
  stop together with the sung note.
- `CHD-6` Split mode: the sung note goes to a bass instrument and the other
  chord notes to a separate polyphonic instrument, at the same time. The bass
  has its own octave setting. (In every built-in preset the sung note is the
  chord's lowest note.)
- `CHD-7` For a given key, scale, preset and sung note, the notes produced are
  always exactly those in appendix A: the sung note (after octave shift) is
  the lowest, and the others sit above it at the listed distances. (Checked
  for every key and degree.)

### 5.7 Modulation from the voice (MOD)

- `MOD-1` Four modulation sources exist: loudness (envelope), and three vowel
  sources, "ah", "ee" and "oo". Each produces a value from 0 to 1.
- `MOD-2` The user can create up to 8 assignments. Each links one source to one
  target: a parameter of a built-in instrument (filter cutoff, resonance,
  reverb amount, vocoder mix, volume) or a MIDI controller number and
  channel. [A9]
- `MOD-3` Each assignment has an input range and an output range. Input values
  are clamped to the input range and mapped linearly to the output range. An
  output range written high-to-low inverts the mapping. (Checked exactly.)
- `MOD-4` Sources update at least 50 times per second, and changes are smoothed
  so that parameter movement makes no clicks or stepping sounds.
- `MOD-5` On the corpus's sustained vowels sung below 500 Hz, the matching
  vowel source is the highest of the three for at least 85% of the time.
  Above 500 Hz the figure is reported, not judged, because the voice itself
  carries less of the vowel at high pitch. **[provisional]**
- `MOD-6` A short optional vowel calibration lets the user record their own
  "ah", "ee" and "oo" to improve `MOD-5` for their voice. [A10]

### 5.8 Built-in sounds (SND, ARP)

- `SND-1` Built-in instruments cover six categories: Bass, Lead, Pad, Keys,
  Pluck, and a vocoder-style instrument. There are at least two presets in
  each. [A11]
- `SND-2` There are three drum kits: 808-style, acoustic, and electronic. Each
  has 8 slots, including at least kick, snare, closed hi-hat and clap.
- `SND-3` Polyphonic instruments play at least 8 notes at once.
- `SND-4` The vocoder-style instrument shapes its sound with the live voice
  while playing the detected notes or chord.
- `SND-5` Each instrument exposes the `MOD-2` parameters that apply to it.
  Melodic instruments: filter cutoff, resonance, reverb amount, volume. The
  vocoder-style instrument adds vocoder mix. Drum kits: reverb amount, volume.
- `SND-6` Output never clips: the signal stays at or below −0.1 dBFS, in live
  playing and in export, whatever is played.
- `SND-7` Every sound and sample is either generated by the application or
  carries a licence that allows redistribution in this repository. A licence
  record lists each one.
- `ARP-1` An arpeggiator can be switched on per instrument. Settings: pattern
  (up, down, up-down, random), rate (1/4, 1/8, 1/16, 1/8 triplet), octaves
  (1 to 3).
- `ARP-2` Arpeggiated notes are locked to the transport tempo.
- `ARP-3` The random pattern is repeatable in export: the same project always
  exports the same notes.

### 5.9 MIDI output (MID)

- `MID-1` The application offers a MIDI output that other music software on the
  same machine can select as an input.
- `MID-2` It carries notes, velocity, pitch bend, and the controllers from
  `MOD-2`. Channels are configurable for melody, bass, chords and triggers.
- `MID-3` MIDI output can be used with the built-in sounds muted.
- `MID-4` MIDI events leave within 2 ms of the matching internal event. For a
  trigger that event is its slot becoming final (`TRG-10`), so a drum sent
  over MIDI trails the built-in drum sound by up to the limit in `LAT-4`.
  **[provisional]**
- `MID-5` Where the operating system does not let an application create such a
  port, the application sends to any existing MIDI output the user selects, and
  the documentation explains the setup. [A12]

### 5.10 Transport and recorder (REC)

- `REC-1` Transport controls: play, stop, record; tempo from 40 to 240 beats
  per minute; metronome on/off with its own volume; count-in of 0, 1 or 2
  bars; loop length of 1, 2, 4, 8 or 16 bars. The time signature is 4/4. [A13]
- `REC-2` There are at least 4 tracks and up to 8. Each has a name, an
  instrument, volume, mute, solo and a record-arm switch. [A14]
- `REC-3` A recorded track plays back what was heard when it was performed
  (for a trigger whose first guess was corrected, the corrected drum;
  `TRG-10`).
  After recording, its timing can be re-quantized (`REC-6`), its instrument
  can be changed and the part plays on the new one, and it can be exported as
  MIDI (`EXP-4`). A track on the vocoder-style instrument also reproduces the
  voice's shaping of the sound. [A15]
- `REC-4` Overdubbing: recording on a track while the loop plays adds to what
  is already there, and all other tracks keep playing.
- `REC-5` The last recording pass can be undone. A track can be cleared.
- `REC-6` Quantize strength is set per track from 0% to 100%, with a grid of
  1/4, 1/8 or 1/16. At 0% notes play exactly as performed; at 100% they start
  exactly on the grid; at 50% exactly halfway. It can be changed after
  recording without losing the original timing.
- `REC-7` Recorded events are placed where the user performed them: test audio
  aligned to the metronome is recorded within ±5 ms of the beat.
  **[provisional]**
- `REC-8` Recording in split mode (`CHD-6`) records onto two tracks at once,
  the bass on one and the chords on another. Each is an ordinary track with
  its own stem and its own MIDI track on export.
- `REC-9` The metronome is never included in exports.

### 5.11 Projects (PRJ)

- `PRJ-1` A project saves to a single local file and loads from it.
- `PRJ-2` A project contains everything needed to reproduce the session: all
  settings in sections 5.2 to 5.10, trained triggers, and recorded tracks.
- `PRJ-3` Round trip: exporting WAV, then saving, reloading and exporting
  again, gives two identical files.
- `PRJ-4` The file format carries a version number. A file from a newer version
  is refused with a clear message.
- `PRJ-5` A damaged or malformed file is refused with a clear message. The
  application does not crash and the open session is unharmed.
- `PRJ-6` Closing with unsaved changes asks the user first.

### 5.12 Export (EXP)

- `EXP-1` Audio export offers the full mix, or one file per track (stems).
- `EXP-2` WAV: stereo, 44.1 or 48 kHz, 16 or 24 bit.
- `EXP-3` MP3: stereo, 192 or 320 kbps. [A16]
- `EXP-4` MIDI: a standard MIDI file with the tempo and one track per recorder
  track, carrying notes, velocity, bend and controllers, with quantize applied
  as heard.
- `EXP-5` Export covers one pass of the loop plus the time sounds take to die
  away, up to 10 seconds. [A17]
- `EXP-6` Export does not depend on real-time playback and finishes in less
  time than the audio lasts, for a 4-track, 8-bar project. **[provisional]**
- `EXP-7` Exporting the same project twice gives identical WAV files.
- `EXP-8` Exported WAV and MIDI files are read back by an independent reader in
  the tests and contain what was exported. Exported MP3 decodes with an
  independent decoder to within 50 ms of the WAV's length, and the loudness of
  every one-second stretch is within 1 dB of the WAV's. **[provisional]**
- `EXP-9` When the mix is quiet enough that `SND-6` changes nothing, the stems
  added together equal the full mix, with any difference at least 60 dB below
  the mix.

### 5.13 Interface (UI)

- `UI-1` Dark theme throughout.
- `UI-2` Four tabs: **Play** (pitch wheel, key and scale, sensitivity,
  stickiness, octave, chord toggle), **Triggers** (training and drum mapping),
  **Chords** (chord mapping and voicing), **Assign** (bend mode, modulation
  assignments).
- `UI-3` A transport, track and export bar is visible on every tab.
- `UI-4` The pitch wheel is circular. It shows the live pitch as a continuous
  pointer, highlights the nearest note, and marks the notes of the active
  scale.
- `UI-5` The pitch wheel redraws at 30 frames per second or more and trails the
  sound by no more than 50 ms, measured on the reference machine from the
  application's own timing log. **[provisional]**
- `UI-6` The interface is usable at a window size of 1280 by 720. [A18]
- `UI-7` The visual design is original (`ORG-1`).

## 6. Qualities the whole product must have

### Latency (LAT)

Latency decides whether this feels like an instrument. A detector has to hear
roughly two cycles of a pitch before it can name it, and a low E takes 12 ms
per cycle, so low notes cannot be as fast as high ones.

- `LAT-1` Trigger start: engine latency from the start of the sound to the
  first drum event (`TRG-10`) is 10 ms or less at the median and 15 ms or
  less for 95% of hits. **[provisional]**
- `LAT-2` Pitched note: engine latency from the start of the note is 25 ms or
  less at the median for notes at 150 Hz and above, and 40 ms or less between
  82 Hz and 150 Hz. **[provisional]**
- `LAT-3` Round trip on the reference machine (Q1) at a 128-sample buffer and
  48 kHz: 25 ms or less for a trigger's first sound (`LAT-1`), 45 ms or less
  for pitched notes at 150 Hz and above, 60 ms or less between 82 Hz and
  150 Hz. Measured by
  loopback: a test sound is played into the input and the output is recorded
  beside it, so the gap can be read from the recording. **[provisional]**
- `LAT-4` Trigger identification: engine latency from the start of the sound
  to the slot being final (`TRG-10`) is 50 ms or less at the median and 80 ms
  or less for 95% of hits. **[provisional]** [A21]

### Performance and reliability (PERF)

- `PERF-1` A 10-minute session with 4 looping tracks and live voice has no
  audio dropouts at a 256-sample buffer on the reference machine, according
  to the application's own dropout counter. **[provisional]**
- `PERF-2` In that session the audio work uses no more than 30% of one
  processor core, according to the application's own load meter.
  **[provisional]**

### Privacy (PRIV)

- `PRIV-1` The application makes no network connections. There are no
  accounts, no usage reporting and no update checks.
- `PRIV-2` Microphone audio, trained sounds and projects stay on the user's
  machine.

### Platforms (PLAT)

- `PLAT-1` The application runs on macOS and Windows. [A19]
- `PLAT-2` It works fully offline.

### Testability (TEST)

Development and automated checks run on machines with no microphone and no
loudspeaker. This shapes what can be proven automatically.

- `TEST-1` The whole audio engine (detection, triggers, chords, modulation,
  sounds, recording, export) can be run on recorded audio files with no
  microphone, no sound card and no interface.
- `TEST-2` A test corpus lives in the repository: generated signals, and
  recordings of singing, humming, beatboxing, vowels and room noise, each with
  its expected result and its licence.
- `TEST-3` Every numbered criterion above has either an automated test or a
  written manual check. Provisional numbers are measured, not judged: by an
  automated test that reports the actual figure, except `LAT-3`, `PERF-1`,
  `PERF-2` and `UI-5`, which need real hardware.
- `TEST-4` Those four are measured by the owner on the reference machine, by
  the method each one names. How it feels to play and how it sounds are also
  checked by the owner, against a written checklist.

**Scoring.** How the accuracy figures are counted, so that two people get the
same number from the same files:

- Settings for `PIT-3`: the recording's stated key and scale, stickiness 50%,
  bend Off. For `PIT-4`: chromatic scale, stickiness 50%, bend Off.
- Each labelled corpus note has a **window**. It opens 50 ms before the
  labelled start, because a person placing labels by ear is not exact to the
  millisecond. It closes at the labelled end, or 50 ms before the next
  labelled start if that comes sooner, so that no moment belongs to two
  notes. A note starting exactly when a window closes belongs to the next
  window. Labelled notes that start less than 100 ms after the one before are
  left out of the count. Notes that start outside every window are counted
  and reported as extra notes.
- A corpus note is **correct** when exactly one note starts in its window,
  that note has the labelled pitch, and it starts no later than 100 ms after
  the labelled start. A wrong pitch, a missing note, a late note, or a note
  split in two all count as incorrect.
- A corpus trigger take is **correct** when exactly one hit is detected and
  its final slot (`TRG-10`) is the right one, **missed** when nothing is
  detected, and **wrong** in every other case (the final slot is another
  one, or more than one hit is detected). Missed and wrong takes together
  are the errors, so `TRG-6` allows at most 10% errors, of which at most half
  may be misses. The share of takes whose first guess was corrected is
  reported beside it. Triggers firing when they should not are covered by
  `SET-4`.
- For `BND-4` and `BND-5`, the instrument's pitch at each moment is compared
  with the voice's pitch a fixed time earlier. That time is the same for the
  whole recording: whichever value from 0 to 25 ms gives the smallest error
  on it. (Measured delays were 5 to 20 ms across the pitch range.) A detector
  must hear a stretch of sound before it can name its pitch, so some delay is
  unavoidable; `LAT-2` limits it at the start of a note, and this limits it
  during one.

### Licensing (LIC)

- `LIC-1` The repository is under Apache 2.0. Every dependency and every
  bundled sound must have a licence that allows distributing it that way.
  One exception is allowed: the LAME MP3 encoder, whose licence is the LGPL,
  may be used for `EXP-3`. It is shipped as a separate library file beside
  the application, not built into it, with its licence text and a pointer to
  its source, so that a user can replace it as that licence requires.
- `LIC-2` Each dependency's licence is recorded when the dependency is added.

## 7. Out of scope

Not part of this product version. Each can be raised again later as its own
task.

- Plugin versions for other music software (VST, AU and similar).
- Following more than one sung pitch at once.
- Listening for pitch and triggers at the same moment, so that one voice can
  sing and beatbox on the same track (`TRG-8`). Measured, each kind of
  listening set off the other dozens of times a minute
  (`docs/measurements.md`, 4.2). It can be raised again later as an optional
  feature.
- Making the voice itself sound like an instrument by transforming the audio.
  The application plays instruments from detected notes; it does not reshape
  the voice.
- Recording the raw voice as an audio track (other than what `REC-3` needs).
- Editing recorded notes by hand (a piano-roll editor).
- Importing the user's own samples or instruments.
- MIDI input.
- Time signatures other than 4/4, tempo changes within a project, and songs
  longer than one loop.
- Mixing beyond volume, mute and solo: no panning, no equaliser, and no
  effects added at the mixer. (Each instrument keeps its own built-in
  parameters, such as its reverb amount.)
- Removing loudspeaker sound from the microphone. Headphones are recommended.
- Phones, tablets and the web.
- Linux as a supported platform for users.
- Installers, code signing, automatic updates and store distribution. These are
  deployment work and will be planned separately.
- Accounts, cloud storage, sharing, payments, usage reporting.
- Languages other than English.

## 8. Assumptions

Defaults chosen where the requirements did not say. The owner accepted them
in review on 2026-12-05; any of them can still be reopened as its own task.

| ID | Assumption | Why this default |
| --- | --- | --- |
| A1 | Output device and buffer size are selectable, although only input was asked for. | Latency cannot be controlled without them. |
| A2 | Pitch range is E2 to C6. | Covers a low bass voice up to a high soprano. |
| A3 | Octave shift runs from −3 to +3. | Enough to reach sub-bass from a normal singing range. |
| A4 | "Minor" means natural minor; "Pentatonic" means both major and minor pentatonic. | The most common readings. |
| A5 | Auto key detection proposes and the user accepts. | A key that changes on its own mid-performance would be disorienting. |
| A6 | Default bend range is ±2 semitones. | The usual default in MIDI instruments, so external software agrees without setup. |
| A7 | 8 trigger slots; 3 to 12 takes each. | The requirements name four sounds and "3 to 5 takes"; 8 slots leave room for more, and extra takes are a way to improve accuracy. |
| A8 | Presets are defined for Major and Minor; pentatonics borrow from their parent scale; Chromatic and Custom start with single notes. | "Scale degree to chord" has no standard meaning outside seven-note scales. |
| A9 | Up to 8 modulation assignments. | Plenty for four sources, and a bound keeps the interface simple. |
| A10 | An optional vowel calibration exists. | Vowel sounds differ a lot between voices; a quick calibration is the cheap way to cope. |
| A11 | At least two presets per instrument category. | "Curated presets" gives no number; two each is a small, checkable start. |
| A12 | On an operating system that cannot create a MIDI port for other software, sending to an existing port is acceptable. | Windows has historically needed a separately installed driver for this. To be confirmed in the architecture phase. |
| A13 | 4/4 only, tempo 40 to 240. | Keeps the recorder small; covers most popular music. |
| A14 | 4 to 8 tracks, with volume, mute and solo. | The requirements give four as an example; a mix export needs basic level control. |
| A15 | A recorded part can be re-quantized and moved to another instrument afterwards; the raw voice is not kept as a track of its own. | MIDI export and adjustable quantize were asked for, and both need the part to stay editable. How it is stored is an architecture decision. |
| A16 | MP3 at 192 or 320 kbps, constant bitrate. | Two common quality levels; avoids a long options list. |
| A17 | Export is one pass of the loop plus up to 10 seconds of tail. | There is no song arrangement, so the loop is the piece. |
| A18 | Minimum window size 1280 by 720. | Fits small laptops. |
| A19 | macOS and Windows are the supported platforms. | "Cross-platform" was not defined; these are where desktop music software is used most. |
| A20 | With bend on, an unbroken slide is a bend of the same note, not a new note. | Otherwise a slide would re-strike the instrument at every scale step, which defeats the purpose of bend. |
| A21 | How "sound first, identify a moment later" works (`TRG-10`, `LAT-4`): the slot is final within 50 ms at the median and 80 ms for 95% of hits; a guess is corrected at most once; a correction changes the drum, never the loudness or whether the hit counts; recordings and MIDI export place the hit at the start of the sound with its final slot; the MIDI output sends each hit once, when its slot is final. | The owner chose the principle; these details make it checkable. Listening for 40 ms gave most of the accuracy that listening longer did, and the simple detector needed 5 ms at the median and 33 ms for the slowest 5% to notice a hit (`docs/measurements.md`, 4.2), which gives about 45 ms and 73 ms. A MIDI note already sent cannot be taken back, so a wrong first guess would reach other software as a wrong drum. Added on 2026-12-05 with M3 and accepted by the owner the same day. |

## 9. Decisions made in review

These were open questions in the draft. The owner answered them on 2026-12-05
by accepting every recommendation, and said they use macOS.

| # | Question | Decision |
| --- | --- | --- |
| Q1 | Which platforms, and which machine is the reference? | macOS and Windows (A19 stands). The owner's Mac is the reference machine for `LAT-3`, `PERF-1`, `PERF-2` and `UI-5`. Its model and audio hardware are written down with the first measurements. |
| Q2 | Is the reading in section 3 accepted, and what is the name? | Accepted: an original application with its own names, look and sounds. The name is chosen later, with the interface work. |
| Q3 | May the provisional numbers be measured before the architecture phase? | Yes. A short, fixed-length set of throwaway experiments on recorded audio, reported as measurements, with the code kept out of the product. It covers the engine numbers; the four that need real hardware (`TEST-3`) are measured on the reference machine once the walking skeleton runs. |
| Q4 | Is the build order in section 10 right? | Yes. |
| Q5 | Who does live microphone testing? | The owner, on the reference machine (`TEST-4`). |
| Q6 | Where do the test recordings come from? | The owner records singing, beatboxing and vowels, and agrees to their being published in this public repository. Generated signals, and openly licensed recordings where they exist, fill in around them. |
| Q7 | Is anything in "Out of scope" needed in this version? | No. |

### Changes after the measurements

The experiments agreed in Q3 are reported in `docs/measurements.md`. That
report proposed seven changes. The owner accepted all seven on 2026-12-05,
choosing option (c) for the third.

| # | Criteria | What changed | Why |
| --- | --- | --- | --- |
| M1 | `PIT-3`, scoring | Measured on deliberate singing with the key set, not on any sung recording with a chromatic scale. A note may start up to 50 ms before its label. The 90% target is withdrawn until two labellings of the corpus have been compared. | Two expert labellers agreed with each other on only 52% of notes in expressive singing, so 90% could not be reached. |
| M2 | `BND-4`, `BND-5`, scoring | The instrument is compared with the voice up to 25 ms earlier. | A detector always trails the voice a little. Without the allowance, accurate tracking of vibrato read as an error of up to 38 cents. |
| M3 | `LAT-1`, `LAT-4`, `TRG-10`, `MID-4`, `REC-3`, scoring, A21 | A drum sound starts on a first guess within 10 ms at the median; the choice of drum is final within 50 ms at the median and may be corrected once. Recordings keep the final drum at the time the sound started; the MIDI output waits for the final drum. | Speed and accuracy trade against each other: accuracy rose from 65% to 74% as listening time went from 5 ms to 40 ms. |
| M4 | `TRG-6` | Three or four clearly different sounds, 12 takes each, on recordings made for the purpose. Was four sounds and 5 takes; the figure for 5 takes is still reported. | Dropping the most confusable sound added 4 to 11 points, and more takes added up to 5. |
| M5 | `TRG-7` | Tested on recordings made for the purpose. | Public recordings had almost no hits that close together. |
| M6 | `TRG-8`, section 7 | The engine listens for pitch or for triggers, according to the instrument being played, not both. Both at once moved to out of scope. | Each kind of listening set off the other 15 to 129 times a minute against a target of 2. |
| M7 | `MOD-5` | The 85% target applies below 500 Hz; above that the figure is reported. | Vowels were told apart 90% of the time below 500 Hz and 53% above. |

`PIT-4` was missed on expressive singing (2% to 3% against 1%) and is left
unchanged until it has been measured on deliberate singing.

### Changes after the architecture review

| # | Criteria | What changed | Why |
| --- | --- | --- | --- |
| L1 | `LIC-1` | One exception: the LAME MP3 encoder (LGPL), shipped as a separate library file. Allowed by the owner on 2026-12-05. | Every MP3 encoder found is LGPL, and MP3 export was asked for by name (`docs/architecture.md`, section 9). |

## 10. Proposed build order

A proposal for the milestones phase, not a plan. It puts the riskiest part
first and makes each step something you can use.

| Step | You can then | Requirements |
| --- | --- | --- |
| 1 | Sing and hear an instrument follow you, in key | SET, PIT, KEY-1 to KEY-3, STK, one instrument, LAT, PERF, TEST, UI-1 to UI-7 for the Play tab |
| 2 | Beatbox and hear drums | TRG, drum kits, Triggers tab |
| 3 | Layer parts, save, and export a WAV | REC-1 to REC-7, REC-9, PRJ, EXP-1, EXP-2, EXP-5 to EXP-7, EXP-9, the WAV part of EXP-8, transport bar |
| 4 | Sing chords, split bass and chords, bend notes | CHD, BND, REC-8, Chords tab |
| 5 | Shape the sound with your voice; more sounds | MOD, remaining SND, ARP, Assign tab |
| 6 | Connect to other music software; remaining export formats; auto key | MID, EXP-3, EXP-4, the MP3 and MIDI parts of EXP-8, KEY-4, KEY-5 |

ORG, PRIV, PLAT and LIC apply at every step.

## 11. Risks

| Risk | What it would mean | How the spec handles it |
| --- | --- | --- |
| Real-time pitch detection is not fast or accurate enough | The core experience fails | Step 1 comes first; numbers are provisional; they are measured before designing (section 9, Q3) |
| Triggers cannot be told apart well enough | Beatboxing misfires | The largest measured risk: a simple method reached 65% to 84% against 90%. `TRG-2` allows up to 12 takes; `TRG-10` lets the engine listen longer before it commits; `TRG-6` stays provisional and is measured on the owner's recordings |
| Vowel detection varies too much between voices | Modulation is erratic | `MOD-6` calibration; placed late in the build order |
| No microphone or loudspeaker in automated checks | Real-time behaviour could break unnoticed | `TEST-1` makes the engine runnable on files; `TEST-4` gives the owner a checklist |
| Windows will not allow a MIDI port for other software | `MID-1` cannot be met there as written | `MID-5` fallback |
| A sound, sample or dependency has an unsuitable licence | It must be removed later | `LIC-1`, `SND-7` |
| The product is large | It takes a long time to finish | Build order gives a usable result at each step; out-of-scope list is explicit |
| Similarity to the reference product | Legal exposure for a public repository | Section 3 and `ORG-1` |

## Appendix A: chord presets

Chords are named by scale degree. Upper case is major, lower case is minor,
° is diminished. "/3" means the chord's third is the lowest note.

**Major keys** (example in C major)

| Sung degree | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Triads | I (C) | ii (Dm) | iii (Em) | IV (F) | V (G) | vi (Am) | vii° (B°) |
| Pop Basic | I (C) | ii (Dm) | iii (Em) | IV (F) | V (G) | vi (Am) | V/3 (G/B) |
| Pop Advanced | Imaj7 (Cmaj7) | ii7 (Dm7) | iii7 (Em7) | IVmaj7 (Fmaj7) | V7 (G7) | vi7 (Am7) | V7/3 (G7/B) |

**Minor keys** (example in A minor)

| Sung degree | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Triads | i (Am) | ii° (B°) | III (C) | iv (Dm) | v (Em) | VI (F) | VII (G) |
| Pop Basic | i (Am) | VII/3 (G/B) | III (C) | iv (Dm) | v (Em) | VI (F) | VII (G) |
| Pop Advanced | i7 (Am7) | VII7/3 (G7/B) | IIImaj7 (Cmaj7) | iv7 (Dm7) | v7 (Em7) | VImaj7 (Fmaj7) | VII7 (G7) |

**Voicing.** The sung note is always the lowest note of the chord. The other
notes sit above it at these distances, in semitones:

| Chord as written above | Semitones above the sung note |
| --- | --- |
| Major triad (I, IV, V, III, VI, VII) | 4, 7 |
| Minor triad (ii, iii, vi, i, iv, v) | 3, 7 |
| Diminished triad (vii°, ii°) | 3, 6 |
| Major triad on its third (V/3, VII/3) | 3, 8 |
| Major seventh (Imaj7, IVmaj7, IIImaj7, VImaj7) | 4, 7, 11 |
| Minor seventh (ii7, iii7, vi7, i7, iv7, v7) | 3, 7, 10 |
| Dominant seventh (V7, VII7) | 4, 7, 10 |
| Dominant seventh on its third (V7/3, VII7/3) | 3, 6, 8 |

The two "Pop" presets are this project's own definitions. They replace the
diminished chord, which sounds out of place in most popular music, with a
related chord that keeps the sung note in the bass.

## Appendix B: where each requirement went

| Requirements section | Spec sections |
| --- | --- |
| Opening line ("exact functional replica") | 3 |
| 1. Melodies and basslines | 5.2, 5.8 |
| 1. Beatboxing to drums | 5.5, 5.8 |
| 1. Chords and harmonies | 5.6 |
| 1. Record, layer and export | 5.10, 5.11, 5.12 |
| 2.1 Microphone setup and calibration | 5.1 |
| 2.2 Pitch-to-note engine, velocity | 5.2 |
| 2.2 Pitch wheel | 5.13 (`UI-4`, `UI-5`) |
| 2.2 Key and scale lock, auto key detection | 5.3 |
| 2.2 Stickiness | 5.4 |
| 2.2 Bend modes | 5.4 |
| 2.2 Octave shift | 5.2 (`PIT-8`) |
| 2.3 Trainable triggers | 5.5 |
| 2.4 Chord generator, split bass and chords | 5.6 |
| 2.5 Vowel and envelope modulation | 5.7 |
| 2.6 Sound engine, arpeggiator | 5.8 |
| 2.6 Virtual MIDI output | 5.9 |
| 2.7 Transport and multi-track recorder | 5.10 |
| 2.7 Save, load and export | 5.11, 5.12 |
| 3. Interface | 5.13 |
| 3. Stack proposal and module outline before code | Not in this spec. It is the architecture phase, which starts after this spec is approved and ends with the owner's confirmation before any scaffolding. |
