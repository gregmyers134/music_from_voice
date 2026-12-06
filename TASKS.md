# Tasks

The working state of the project. `CLAUDE.md` says how work is done; this file
says where things stand. Read the latest handoff note first.

Task format: `- [ ] **Title** - context, mode (Hands-on / Checkpoint / Autonomous), link to the pull request`.
Finished tasks move to "Done" as `- [x] ~~Title~~ (date)`.

## Phase tracker

| # | Phase | Status | Artifact |
| --- | --- | --- | --- |
| 0 | Working agreement and scaffolding | Approved (merged 2026-12-04) | `CLAUDE.md`, `TASKS.md`, `docs/adr/` |
| 1 | Requirements | Approved (merged 2026-12-05) | `docs/requirements.md` |
| 2 | Spec | Approved (merged 2026-12-05, [pull request 3](https://github.com/gregmyers134/music_from_voice/pull/3)) | `docs/spec.md` |
| 3 | Architecture | Approved (merged 2026-12-05, [pull request 6](https://github.com/gregmyers134/music_from_voice/pull/6)) | `docs/architecture.md`, `docs/adr/` |
| 4 | Walking skeleton | Approved (merged 2026-12-05, [pull request 7](https://github.com/gregmyers134/music_from_voice/pull/7)) | `crates/`, `.github/workflows/ci.yml` |
| 5 | Milestones | In review | "Milestones" in this file |

Status values: Not started, In progress, In review, Approved.

## Active

- [ ] **Milestones** - the spec's build order and the architecture turned into six milestones of small tasks, in "Milestones" below. Checkpoint, chosen by the owner on 2026-12-06. Branch `claude/milestones`; [pull request 8](https://github.com/gregmyers134/music_from_voice/pull/8), open and waiting for the owner's review. The session watches it and does not merge it. No task in the plan starts until the owner has approved it.

## Waiting On

Things that need the owner.

- [ ] **Finish the Mac checklist for the walking skeleton** - the first run was done on 2026-12-05 and its figures are in `docs/manual-checks.md`. Still unreported: steps 3 and 6 to 12 (silence, a scale, range, how the delay feels, other buffer sizes, unplugging a device, ten minutes without dropouts, the microphone-permission notice), and the exact Mac model. These inform the milestones; none holds up the next phase.
- [ ] **Record test audio for the corpus** - include a low, quiet hum held for five seconds, like the one that flickered between F2 and F#2 on the first Mac run. Agreed 2026-12-05 (spec section 9, Q6). What to record is in section 7 of `docs/measurements.md`; about 15 minutes. The spec now depends on these for `PIT-3`, `TRG-6` and `TRG-7`. To be published in this repository.
- [ ] **Is there a Windows machine to test on?** - asked 2026-12-06. The application is built and tested on Windows by CI but has never been run there (task T1.18). If there is none, say so, and the plan will say plainly that Windows is unverified.
- [ ] **Add "require status checks" to the `main` protection rule** - proposed 2026-12-05, now that CI exists. In GitHub: Settings, Branches, edit the rule for `main`, tick "Require status checks to pass before merging", and add `checks`, `build and test (macos-latest)` and `build and test (windows-latest)`. Reason: without it a pull request can be merged while its tests are failing. CI's first full run passed on 2026-12-05 (pull request 7), so GitHub now offers the three checks by name.

## Milestones

The plan for building the product, from the spec's build order (section 10,
approved by the owner) and the architecture. `CLAUDE.md` says how each task is
done; this says what the tasks are and in what order.

How to read it:

- **A milestone** is one step of the spec's build order. Each ends with
  something you can use, and with a checklist the owner runs on the Mac.
  "Build step 3" in `docs/architecture.md` is Milestone 3 here.
- **A task** (`T1.5` is task 5 of Milestone 1) is one branch and one pull
  request, with its tests. Its autonomy mode is proposed when it starts.
  Unless a task says otherwise the proposal will be Checkpoint.
- **Order.** Tasks are listed in the order suggested, and no task needs
  anything that a later task builds. A task that is waiting for the owner is
  skipped until it can start; the others do not wait for it.
- **Every numbered criterion in the spec (120 of them) is named below**, under
  the task that builds it or under "already in place". A criterion built in
  parts is named under each part.
- **Later milestones are cut more coarsely on purpose.** What Milestone 1
  teaches will change the details of Milestone 4. Each milestone therefore
  starts by re-cutting its own tasks, in a small pull request, before any of
  them is built.

Rules that hold for every task, checked in every review:

- **Six criteria are never "done once":** `ORG-1` (nothing taken from another
  product), `PRIV-2` (audio and projects stay on the machine), `PLAT-2`
  (works offline), `LIC-1` and `LIC-2` (licences), and `TEST-1` (the engine
  runs on files).
- **Every screen built after T1.9 follows the design chosen there:** dark,
  original, and usable at 1280 by 720 (`UI-1`, `UI-7`, `UI-6`).
- **From Milestone 3 on, a task that adds a setting also saves it in the
  project**, with a test that saves, reloads and compares (`PRJ-2`).
- **No note is ever left sounding** (`PIT-7`): each task that adds a way for a
  note to start or stop adds its case to the rule test.
- **Every milestone's checklist re-reads the dropout counter and the load
  meter**, so a feature that costs too much is seen when it lands.

Where this departs from the spec's build order, and why:

- **Two instruments arrive early.** The spec puts "remaining sounds" in step
  5. But changing a recorded track's instrument (`REC-3`, step 3) needs a
  second instrument, and split mode (`CHD-6`, step 4) needs a bass and an
  instrument that plays several notes. So a bass is built in Milestone 3 and
  a pad in Milestone 4.
- **The limiter (`SND-6`) is built in Milestone 3**, when several tracks are
  first mixed, not in step 5.
- **`PERF-1` and `PERF-2` are judged in Milestone 3**, because they are
  defined on a session with four looping tracks. Their meters already exist.
- **Saving starts small in Milestone 1**: remembering calibration (`SET-6`)
  needs a settings file two milestones before projects exist.

| # | You can then | Tasks | Status |
| --- | --- | --- | --- |
| 1 | Sing and hear an instrument follow you, in key | T1.1 to T1.19 | Not started |
| 2 | Beatbox and hear drums | T2.1 to T2.12 | Not started |
| 3 | Layer parts, save, and export a WAV | T3.1 to T3.12 | Not started |
| 4 | Sing chords, split bass and chords, bend notes | T4.1 to T4.8 | Not started |
| 5 | Shape the sound with your voice; more sounds | T5.1 to T5.11 | Not started |
| 6 | Connect to other music software; MP3 and MIDI files; auto key | T6.1 to T6.6 | Not started |

### Milestone 1: sing and hear an instrument follow you, in key

**Already in place from the walking skeleton**, with tests: the engine
follows one pitch from E2 to C6 (`PIT-1`), within 10 cents on generated tones
(`PIT-2`), and every note that starts is ended (`PIT-7`, for what exists so
far). Two provisional figures are reported on every run: a note ends 18 ms
after the voice stops (`PIT-6`, limit 60), and starts 10.6 ms after the voice
at 150 Hz and above and 28.0 ms below (`LAT-2`, limits 25 and 40). The window
lists every device (`SET-1`) and has a sensitivity slider that acts at once
(`SET-5`). The dropout counter and load meter that `PERF-1` and `PERF-2` read
exist. Licences are checked on every pull request (`LIC-1`, `LIC-2`).

**Main risk:** real singing is harder than clean tones. The measurements saw
many extra notes on real voices, and the first run on the Mac saw a low hum
flicker between two notes. T1.3 to T1.6 are where that is faced.

**Needs from the owner:** the singing recordings (T1.5, T1.6), a choice of
look and name (T1.9), and a few minutes on the Mac for T1.11, T1.16 and T1.19.

- [ ] **T1.1 A table of every criterion and how it is checked** - `docs/criteria.md` lists all 120 criteria, each with the automated test or the written manual check that covers it, and whether it is met yet. It starts with what the skeleton covers and every later task keeps it current. This is what `TEST-3` asks for, and it is how "done" is judged for the whole product.
- [ ] **T1.2 The test corpus: layout, licences, generated signals, and scoring for notes** - a `corpus/` folder where every file has its expected result and its licence (`TEST-2`). The harness can score notes by the spec's rules (section 6, "Scoring") and CI reports the figures. Includes deciding which of the openly licensed recordings from the measurements are republished here (all three sets are CC BY 4.0), and the exact list of files the owner is to record.
- [ ] **T1.3 Key and scale** - choose a root and a scale, including Custom, and every note starts on a note of the scale, with the tie rule as written (`KEY-1`, `KEY-2`, `KEY-3`). Rule tests over every root and scale. Plain controls in the window until the Play tab exists.
- [ ] **T1.4 Stickiness** - a control from 0% to 100%. Raising it never adds note changes on any input (`STK-1`, a rule test); it holds a note that wobbles 70 cents either way (`STK-2`); at 0% a clean step is followed within the limit in `LAT-2` (`STK-3`).
- [ ] **T1.5 The owner's singing in the corpus, and a target for `PIT-3`** - the recordings from `docs/measurements.md`, section 7, parts 1 to 3, labelled twice independently. The agreement between the two labellings sets the target the spec left open (`PIT-3`). With key and stickiness now built, the figures are scored with the settings the spec names, and octave errors are measured on deliberate singing (`PIT-4`). Waiting on the recordings.
- [ ] **T1.6 Find out why a low, quiet note flickers between two notes** - seen on the Mac on 2026-12-05 (a hum at 90 Hz between F2 and F#2). From a recording run through the harness, with key and stickiness set, tell whether it still happens and which it is: the pitch crossing the boundary, or the note ending and restarting on the other side. A fix starts with a test built from that recording. Waiting on the recording.
- [ ] **T1.7 Velocity and octave shift** - louder singing gives a higher velocity (`PIT-5`); octave buttons from -3 to +3 apply from the next note and never strand the current one (`PIT-8`).
- [ ] **T1.8 The first instrument** - the plain tone becomes one playable, generated instrument (a lead, the first of `SND-1`), behind an interface the other instruments will share. No clicks. Starts the record of where every sound comes from (`SND-7`).
- [ ] **T1.9 The look, the layout and the name** - a proposal as pictures: a dark theme (`UI-1`), an original design (`UI-7`, `ORG-1`), the four tabs and the bar laid out to fit 1280 by 720 (`UI-6`, and the layout of `UI-2` and `UI-3`), and candidate names (`ORG-3`). The owner chooses. Suggested mode: Hands-on, because this is taste and the choice is the owner's.
- [ ] **T1.10 The Play tab and the pitch wheel** - built to the chosen design: a circular wheel with a continuous pointer, the nearest note lit and the scale marked (`UI-4`), with key, scale, sensitivity, stickiness and octave beside it (the Play part of `UI-2`, without the chord toggle, which comes with chords in T4.7).
- [ ] **T1.11 How far the wheel trails the sound** - a timing log in `devices`, and a written check the owner runs: 30 frames a second or more, and no more than 50 ms behind the sound (`UI-5`).
- [ ] **T1.12 Calibration: the measuring** - the engine measures the room for up to 5 seconds and sets a threshold above it, then sets sensitivity from the singer's voice (the measuring in `SET-3`). After it, 60 seconds of room noise produce no notes (the notes half of `SET-4`): on generated noise at first, and on the owner's room recording once T1.5 has brought it in.
- [ ] **T1.13 The calibration wizard, remembered** - the wizard's screens, run on first launch and again on request, finished in under 30 seconds (`SET-3`, `SET-8`). Calibration is remembered for each microphone between launches (`SET-6`). This creates the `storage` crate, holding application settings only.
- [ ] **T1.14 Choosing devices properly** - choose which channel of the microphone is heard; offer the buffer sizes the chosen device supports, not a fixed list (`SET-2`); a device that is unplugged is handled as `SET-7` says, with no note left sounding, checked by the owner.
- [ ] **T1.15 A microphone and an output that keep different time** - today devices at different sample rates are refused, and devices whose clocks drift lose or repeat a little audio. Convert and stretch the input instead, so that any pair chosen under `SET-1` works.
- [ ] **T1.16 Measure the round trip** - a loopback tool: a test sound goes out, comes back in, and the gap is read from the recording (`LAT-3`, the pitched-note limits). The owner runs it on the Mac. Replaces the estimate in `docs/manual-checks.md`.
- [ ] **T1.17 Prove there is no network** - the build fails if any networking library enters the dependency tree, and a test confirms the application opens no connection (`PRIV-1`).
- [ ] **T1.18 Run it on a real Windows machine** - CI builds and tests on Windows, but nobody has run it there (`PLAT-1`). Run the checklist and read the latency, which the architecture expects to be worse than on the Mac. Waiting on the owner: is there a Windows machine to use?
- [ ] **T1.19 Milestone 1 on the Mac** - the checklist in `docs/manual-checks.md` extended for everything above, run by the owner, with how it feels to play (`TEST-4`). Figures written down. Ends the milestone.

### Milestone 2: beatbox and hear drums

**Main risk:** this is the largest measured risk in the product. A simple
method told beatbox sounds apart 65% to 84% of the time, against a target of
90% (`TRG-6`). The trigger round trip is also tight: about 14 ms on the Mac
outside the engine, plus 10 ms inside it, against a limit of 25 ms (`LAT-3`).
T2.2 to T2.6 come first for that reason, before the remaining sounds and
screens.

**Needs from the owner:** the beatbox recordings (T2.1), and a decision at
T2.6 if the target is not reached.

- [ ] **T2.1 The owner's beatboxing in the corpus, and scoring for triggers** - the recordings from `docs/measurements.md`, section 7, part 4, with labels (`TEST-2`). The harness scores takes as correct, missed or wrong by the spec's rules. Waiting on the recordings.
- [ ] **T2.2 Hearing a hit** - a hit detector, ported from the measured baseline. Two hits 85 ms apart are both heard (`TRG-7`); the delay to the first drum event is reported (`LAT-1`).
- [ ] **T2.3 Training, and telling the sounds apart** - 8 slots (`TRG-1`), each trained from 3 to 12 takes, retrained or cleared (`TRG-2`), with the same takes always giving the same behaviour (`TRG-9`). Training is slow work, so this also builds the worker thread the architecture describes (section 4.3), and the queue by which the audio thread hands it memory to free. The first classifier is the measured baseline; its accuracy is reported (`TRG-6`).
- [ ] **T2.4 Two drum kits to hear** - 808-style and electronic, 8 sounds each, generated (two of the three in `SND-2`; `SND-7`).
- [ ] **T2.5 Sound at once, name it a moment later** - a drum starts on the first guess and may be corrected once, with no click, within the limits in `LAT-4`; one event per hit, with its final slot (`TRG-10`).
- [ ] **T2.6 Reach the accuracy target, or report the gap** - a fixed amount of work on better methods, measured on the owner's recordings. Ends with the target met, or with the figure reached and the options for the owner (`TRG-6`). Suggested mode: Hands-on for the plan, because how long to spend is the owner's call.
- [ ] **T2.7 The acoustic kit** - the third kit (`SND-2`). Acoustic drums are hard to generate convincingly, so this may use openly licensed samples, each with its licence recorded (`SND-7`).
- [ ] **T2.8 What each slot plays** - each slot maps to a drum and a MIDI note number, or to MIDI only (`TRG-3`), with its own threshold (`TRG-4`) and velocity sensitivity (`TRG-5`).
- [ ] **T2.9 One kind of listening at a time** - with a drum kit the engine listens for hits and starts no notes; with a melodic instrument the reverse (`TRG-8`).
- [ ] **T2.10 The Triggers tab** - training and drum mapping (the Triggers part of `UI-2`).
- [ ] **T2.11 Calibration covers triggers** - after calibration, 60 seconds of room noise fire no triggers (the triggers half of `SET-4`).
- [ ] **T2.12 Milestone 2 on the Mac** - the owner's checklist, and the round trip for a trigger's first sound measured with the loopback tool (`LAT-3`, the trigger limit).

### Milestone 3: layer parts, save, and export a WAV

**Main risk:** the shape of a saved project is hard to change once projects
exist. T3.1 settles it on paper first.

- [ ] **T3.1 Decide how a project is held, changed and saved** - a decision record for what the architecture left open (sections 4.3 and 4.4): what a track stores (notes and drum hits, and later chords and the continuous streams for bend, modulation and the vocoder), that a project keeps the trained takes themselves, how the interface and the audio thread share the project, how large the "must arrive" queues are and what happens when one fills, and the file format with its version number. Suggested mode: Hands-on, because a data model is hard to undo.
- [ ] **T3.2 Time and transport** - events carry musical time, not samples. Play, stop, tempo from 40 to 240, a metronome with its own volume, a count-in, and loops of 1 to 16 bars in 4/4 (the transport in `REC-1`).
- [ ] **T3.3 A second instrument: a bass** - generated (`SND-1`, `SND-7`). It is needed here so that moving a recorded part to another instrument can be built and tested.
- [ ] **T3.4 Tracks: record and play back** - 4 to 8 tracks, each with a name, an instrument and a record-arm switch (`REC-2`). A track plays back what was heard, on whatever instrument it is given (`REC-3`), overdubs while the others play (`REC-4`), and places events within 5 ms of where they were performed (`REC-7`). A drum hit is recorded once, at the start of its sound, with its final slot (`TRG-10`). No note is left sounding when the loop wraps round (`PIT-7`).
- [ ] **T3.5 Undo and clear** - undo the last pass; clear a track (`REC-5`).
- [ ] **T3.6 Quantize** - per track, from 0% to 100% on a grid of 1/4, 1/8 or 1/16, changeable afterwards without losing the original timing (`REC-6`).
- [ ] **T3.7 The mix, and never clipping** - volume, mute and solo for each track (`REC-2`), and a limiter that keeps the output at or below -0.1 dBFS whatever is played (`SND-6`).
- [ ] **T3.8 Save and load** - one file holds the whole session as built so far, trained takes included (`PRJ-1`, `PRJ-2`). A newer or damaged file is refused with a clear message and the open session is unharmed (`PRJ-4`, `PRJ-5`). Closing with unsaved changes asks first (`PRJ-6`).
- [ ] **T3.9 Export the mix as a WAV** - the engine run faster than real time, with no sound card (`EXP-6`): the full mix (`EXP-1`), at 44.1 or 48 kHz and 16 or 24 bit (`EXP-2`), one pass of the loop plus its tail (`EXP-5`), without the metronome (`REC-9`), read back by an independent reader (the WAV part of `EXP-8`).
- [ ] **T3.10 Stems, and the same bytes every time** - one file per track (`EXP-1`), which add up to the mix (`EXP-9`). The same project gives identical files twice (`EXP-7`), and again after saving and reloading (`PRJ-3`).
- [ ] **T3.11 The transport, track and export bar** - visible on every tab (`UI-3`).
- [ ] **T3.12 Milestone 3 on the Mac** - the owner's checklist, including the ten-minute session with four looping tracks: no dropouts (`PERF-1`) and no more than 30% of one core (`PERF-2`).

### Milestone 4: sing chords, split bass and chords, bend notes

- [ ] **T4.1 The chord tables** - appendix A as data: three presets for major and minor keys, pentatonics borrowing from their parent scale (`CHD-2`), single notes in Chromatic and Custom until a chord is assigned (`CHD-3`). The notes produced are checked for every key, degree and preset (`CHD-7`).
- [ ] **T4.2 Chord mode, on an instrument that plays several notes** - a pad that plays at least 8 notes at once (`SND-3`, `SND-1`). With chord mode on, a sung note plays its chord (`CHD-1`), all notes starting within 3 ms and stopping together (`CHD-5`), and a recorded chord plays back as it was heard.
- [ ] **T4.3 Editing chords** - root, quality, inversion and octave for any degree, saved as a named preset (`CHD-4`).
- [ ] **T4.4 Split bass and chords** - the sung note to the bass, with its own octave setting, and the rest to another instrument, at once (`CHD-6`), recorded onto two tracks (`REC-8`).
- [ ] **T4.5 Bend: the settings** - Off, Anchored and Continuous, under those names (`BND-1`, `ORG-2`); a range from 1 to 12 semitones (`BND-2`); Off sounds every note exactly in tune (`BND-3`).
- [ ] **T4.6 Bend: following the voice** - Anchored stays in tune near a note and follows slides and vibrato (`BND-4`); Continuous follows within 10 cents (`BND-5`); a slide past the range starts a new note cleanly (`BND-6`); an unbroken slide is a bend, not a new note (`BND-7`), which takes over from stickiness while bend is on (`STK-4`). A recorded track keeps the bend (`REC-3`).
- [ ] **T4.7 The Chords tab, and the controls on the other tabs** - chord mapping and voicing (the Chords part of `UI-2`), the chord toggle on the Play tab, and the bend mode on the Assign tab.
- [ ] **T4.8 Milestone 4 on the Mac** - the owner's checklist.

### Milestone 5: shape the sound with your voice; more sounds

**Main risk:** vowels differ a lot between voices, and above 500 Hz they were
told apart only about half the time. `MOD-6` is the answer the spec gives.

**Needs from the owner:** the vowel recordings (T5.1).

- [ ] **T5.1 The owner's vowels in the corpus, and scoring for vowels** - the recordings from `docs/measurements.md`, section 7, part 5 (`TEST-2`). Waiting on the recordings.
- [ ] **T5.2 Four sources from the voice** - loudness, "ah", "ee" and "oo", each from 0 to 1 (`MOD-1`), updated at least 50 times a second and smoothed so nothing clicks (`MOD-4`). On the corpus's vowels below 500 Hz the right one leads at least 85% of the time (`MOD-5`).
- [ ] **T5.3 What an instrument lets you change** - filter cutoff, resonance, reverb amount and volume on melodic instruments; reverb and volume on drum kits (`SND-5`).
- [ ] **T5.4 Assignments** - up to 8, each linking a source to one of those parameters (`MOD-2`), with input and output ranges mapped exactly as written (`MOD-3`). A recorded track keeps the movement (`REC-3`).
- [ ] **T5.5 Vowel calibration** - the user records their own three vowels to improve the result for their voice (`MOD-6`).
- [ ] **T5.6 Keys and Pluck** - the two categories not yet built (`SND-1`), generated or openly licensed and recorded as such (`SND-7`).
- [ ] **T5.7 A second preset for Bass, Lead, Pad, Keys and Pluck** - so that each has at least two (`SND-1`, `SND-7`).
- [ ] **T5.8 The vocoder-style instrument** - two presets (`SND-1`), shaped by the live voice while it plays the detected notes (`SND-4`), with its mix as a parameter that an assignment can drive (`SND-5`, `MOD-2`), and recorded so that a track reproduces the shaping (the vocoder part of `REC-3`).
- [ ] **T5.9 The arpeggiator** - per instrument: pattern, rate and octaves (`ARP-1`), locked to the tempo (`ARP-2`), with a random pattern that exports the same way every time (`ARP-3`).
- [ ] **T5.10 The Assign tab** - modulation assignments beside the bend control (the Assign part of `UI-2`).
- [ ] **T5.11 Milestone 5 on the Mac** - the owner's checklist, mostly about how it sounds.

### Milestone 6: connect to other music software; MP3 and MIDI files; auto key

- [ ] **T6.1 Events as MIDI messages** - notes, velocity, bend and controllers, on channels the user sets for melody, bass, chords and triggers (`MID-2`), with the same bend range as the instruments (`BND-2`), and a modulation assignment that can aim at a MIDI controller (the MIDI target in `MOD-2`).
- [ ] **T6.2 A MIDI output other software can use** - a port the application creates (`MID-1`), or on Windows an existing port the user selects, with the setup explained (`MID-5`). Usable with the built-in sounds muted (`MID-3`). A thread of its own sends the messages within 2 ms (`MID-4`); a drum is sent once, when its slot is final (`TRG-10`); a device that disappears leaves no note sounding (`SET-7`).
- [ ] **T6.3 Export a MIDI file** - the tempo and one track per recorder track, with quantize as heard (`EXP-4`) and each drum hit once with its final slot (`TRG-10`), read back by an independent reader (the MIDI part of `EXP-8`).
- [ ] **T6.4 Export an MP3** - at 192 or 320 kbps (`EXP-3`), through the LAME encoder shipped as a separate library file with its licence, as the exception in `LIC-1` requires; checked with an independent decoder (the MP3 part of `EXP-8`).
- [ ] **T6.5 Auto key detection** - the user starts it and sings; the application proposes a key and changes nothing until accepted (`KEY-4`), right at least 80% of the time on corpus melodies (`KEY-5`).
- [ ] **T6.6 The whole product on the Mac** - the owner's full checklist with other music software connected, with the round trip, the dropouts and the load measured again on the finished product (`LAT-3`, `PERF-1`, `PERF-2`). `docs/criteria.md` shows every criterion met or says plainly which are not (`TEST-3`, `TEST-4`).

## Someday

Ideas, refactors and follow-ups noticed along the way. Nothing here is done
until it is moved to "Active" as a task of its own. Four items that were here
are now tasks in the milestones: T1.6, T1.14, T1.15 and T1.16.

- [ ] **Restart a stalled stream by itself** - the window says when a stream has stopped being called and asks the user to press Stop and Start. Seen on a virtual sound card after a dropout; not known to happen on macOS. Noticed 2026-12-05.
- [ ] **Audio thread priority on Windows** - `cpal`'s `realtime` feature raises it, and brings a library whose licence needs checking first (`docs/dependencies.md`). Decide when Windows latency is measured. Noticed 2026-12-05.
- [ ] **Gather third-party licence notices into the application** - needed before any build is given to someone else (`docs/dependencies.md`). Belongs with packaging. Noticed 2026-12-05.
- [ ] **Package as a macOS application** - a proper application bundle asks for microphone access under its own name. Today the request is made in the name of the program it was started from, such as Terminal. Noticed 2026-12-05.
- [ ] **Faster pitch following, only if the load meter asks for it** - the engine uses about 1.6% of one core on the cloud machine, nearly all of it in one loop (`squared_difference` in `crates/engine/src/pitch.rs`). A method based on the Fourier transform would be several times faster. Not needed now. Noticed 2026-12-05.
- [ ] **A tuning-reference setting** - singers in the measurement data sat a median of 20 cents from standard tuning (`docs/measurements.md`, 4.1). Noticed 2026-12-05.

## Done

- [x] ~~Walking skeleton~~ (2026-12-05) - sing a note, see it and hear a plain tone follow it; the engine tested from files; CI on macOS, Windows and Linux. Two code reviews, 73 tests. Seen working on the owner's Mac. Checkpoint. [Pull request 7](https://github.com/gregmyers134/music_from_voice/pull/7), merged by the session at the owner's request.
- [x] ~~Architecture: stack proposal, module outline, decision records~~ (2026-12-05) - Rust with `cpal`, `midir` and `egui`; an engine that touches no devices. Checkpoint. [Pull request 6](https://github.com/gregmyers134/music_from_voice/pull/6), merged by the session at the owner's request. The owner also confirmed macOS 15 on the reference Mac and allowed LAME for MP3 export (`LIC-1`).
- [x] ~~Apply the measured changes to the spec~~ (2026-12-05) - spec section 9, M1 to M7, and assumption A21. Checkpoint. [Pull request 5](https://github.com/gregmyers134/music_from_voice/pull/5), merged by the session at the owner's request.
- [x] ~~Measure the provisional numbers~~ (2026-12-05) - report in `docs/measurements.md`, [pull request 4](https://github.com/gregmyers134/music_from_voice/pull/4), merged by the session at the owner's request. Checkpoint. All seven proposals accepted by the owner.
- [x] ~~Write the spec~~ (2026-12-05) - 118 criteria, 20 assumptions, 7 review questions answered. Checkpoint. Merged by the owner in [pull request 3](https://github.com/gregmyers134/music_from_voice/pull/3).
- [x] ~~Pin actions to a commit SHA, read-only workflow token, approval for outside contributors' workflows~~ (2026-12-05) - applied by the owner, confirmed from a screenshot of the settings page.
- [x] ~~Protect `main`, squash merge only, auto-delete head branches, secret scanning with push protection~~ (2026-12-04) - applied by the owner, confirmed by reading the settings back through the API.
- [x] ~~Set up the working agreement~~ (2026-12-04) - `CLAUDE.md`, `TASKS.md`, ADR template. Checkpoint. Merged by the owner in [pull request 1](https://github.com/gregmyers134/music_from_voice/pull/1).

## Handoff log

Newest first. One note per working session: what was done, what is next, what
is waiting on the owner.

### 2026-12-06, milestones

- **Done:** The owner chose Checkpoint for phase 5. The plan is in "Milestones" above: six milestones that follow the spec's build order, 68 tasks, each one pull request. A script confirmed that all 120 of the spec's numbered criteria are named in it. Four "Someday" items became tasks. Later milestones are cut coarsely on purpose and are re-cut when each starts.
- **Verified:** the count of criteria, by script against `docs/spec.md`. An independent reader checked the first draft against the spec and the architecture and found twelve problems of order and coverage: for example, modulation assignments came before the instrument parameters they act on, and changing a track's instrument was planned two milestones before a second instrument existed. All twelve are fixed in the plan as it stands; the pull request lists them.
- **Not done:** no task in the plan has been started, and none may start before the owner approves the plan.
- **For a later session:** [pull request 8](https://github.com/gregmyers134/music_from_voice/pull/8) is open. Watch it (`CLAUDE.md`, "Watching pull requests"); do not merge it unless the owner asks.
- **Next:** after approval, Milestone 1 begins with T1.1 (the table of criteria) and T1.2 (the test corpus), then T1.3 (key and scale), none of which waits on the owner. Propose a mode for each when it starts.
- **Waiting on the owner:** review of [pull request 8](https://github.com/gregmyers134/music_from_voice/pull/8); the test recordings, which now block T1.5, T1.6, T2.1 and T5.1; whether a Windows machine exists (T1.18); the rest under "Waiting On".

### 2026-12-05, walking skeleton

- **Done:** The owner chose Checkpoint. Built the Rust workspace on `claude/walking-skeleton`: `engine` (pitch follower and note decisions ported from the measured baselines, a plain tone), `harness` (the engine on WAV files), `devices` (the hand-over between microphone and loudspeaker, dropout counter, load meter, and the glue to `cpal`), `app` (the window), `test_support` (generated signals and the audio-thread guard), CI on macOS, Windows and Linux, and `cargo deny` for licences. The README was rewritten, which also removed its typo.
- **Verified here:** all tests, the linter and the licence check pass on Linux, and the code type-checks for macOS and Windows. The harness was run on a real singing recording. The window was opened on a virtual screen. The whole application was run against a virtual sound card with a test melody fed to its microphone: it showed the four notes and played tones measured at 440.0, 523.3, 329.6 and 110.1 Hz.
- **Not verified:** anything on a real Mac or Windows machine: real microphone, CoreAudio, the latency it gives, how it feels. That is the owner's check (`docs/manual-checks.md`).
- **Found while running it:** a stream can stall without an error, so the window now says so; redrawing as fast as possible starved the audio on a machine with software graphics, so the window redraws about 60 times a second.
- **Reviewed:** an independent code review of the branch found nine things, none in the engine's listening. All were dealt with on the branch before the owner's review. The two that mattered most were in the hand-over between the two streams: one oversized block from the system added delay for the rest of the session, and a very large block could leave the engine hearing nothing; each now has a test that failed first. Also fixed: the default buffer of 128 frames would have been refused on Windows (now a Mac-only default); macOS answers a missing microphone permission with silence, which the window now recognises; the round-trip estimate in `docs/manual-checks.md` counted the block sizes twice; a CI step could pass with nothing to report. One nit was left as it is on purpose: when the engine's event store is nearly full it may keep a note's end and drop the next note's start. Both are counted, and the rule is settled with the recorder (`docs/architecture.md`, 7.1).
- **Reviewed again:** because the hand-over fix was new audio-thread code, a second independent review read it. It confirmed the fix and its tests and found two faults in the new trim, both reproduced by running: with different block sizes on the two streams a surplus could sit just under the trim's threshold for ever, and a trim that fell due while the microphone was late took the safety margin as well. Both are fixed, each with a test that failed first.
- **CI:** all three jobs passed on every commit of the pull request.
- **Run on the Mac:** the owner built and ran it on the reference Mac (a MacBook Air with Apple silicon, EarPods for microphone and output). It followed the voice. First figures: 1.6% processor load, no dropouts, 6.0 ms and 5.0 ms of hardware delay, 2.9 ms added by the hand-over; about 14 ms outside the engine, the low end of the architecture's estimate. A low, quiet hum between two notes flickered between them, which is recorded under "Someday" with what is needed to find the cause.
- **Merged:** the owner asked the session to merge pull request 7. Phase 4 is approved.
- **Cloud environment:** the session saved a setup script on the cloud environment "music_from_voice" (the owner approved it) that installs the Linux packages for building, for seeing the window and for the virtual sound card. It has not yet been seen to work: it only runs when a new session starts. If a new session finds `libasound2-dev` missing, the script failed and the packages in `CLAUDE.md`, "Environment facts", need installing by hand.
- **Next:** phase 5, milestones: the spec's build order (section 10) and the architecture's build steps turned into small tasks in this file. Proposed mode: Checkpoint, the recorded default for phase documents. The owner has not yet confirmed it; ask before starting.
- **Waiting on the owner:** the items under "Waiting On".
- **For a later session:** no pull request is open. Cloud setup for building and for seeing the window is in `CLAUDE.md`, "Environment facts".

### 2026-12-05

- **Done:** The owner sent the requirements; the spec was written, reviewed and approved (pull request 3). The owner confirmed the three Actions settings and chose Checkpoint for measuring the spec's provisional numbers. Ran throwaway experiments on openly licensed recordings and wrote `docs/measurements.md`: pitch targets look reachable on clean tones, three criteria need rewording, and trigger accuracy and singing-plus-beatboxing together are at real risk. An independent review found the first draft scored too generously; the scoring was corrected and everything re-run before the pull request. Two standing rules from the owner were recorded in `CLAUDE.md`: watch every pull request a session opens, and use the most efficient model that does the job.
- **Then:** The owner accepted all seven proposals, with option (c) for the third. They were written into the spec (section 9, M1 to M7) on `claude/spec-measured-changes`, which is stacked on the measurement branch because pull request 4 was still open at the time.
- **Then:** The owner chose Checkpoint for the architecture phase. `docs/architecture.md` and decision records 0001 to 0003 propose Rust with `cpal`, `midir` and `egui`, and an engine that never touches devices or files. Library and licence facts were checked on the day. Branch `claude/architecture`, stacked on the spec-change branch.
- **Then:** The owner asked the session to merge pull requests 4, 5 and 6, confirmed the reference Mac runs macOS 15, and allowed the LAME encoder for MP3 export as a stated exception to `LIC-1`. Phases 0 to 3 are approved and on `main`.
- **Next:** The walking skeleton (phase 4). Its autonomy mode has been proposed (Checkpoint) and is waiting for the owner's choice. It scaffolds the Rust workspace, sets up CI on macOS and Windows, and gives the first real measurement of round-trip latency on the reference Mac.
- **Waiting on the owner:** the mode for the walking skeleton, and the test recordings.
- **Keep:** the branch `claude/measure-provisional-code` holds the experiment code and raw results. Do not merge it and do not delete it.

### 2026-12-04

- **Done:** Checked the environment. Wrote the working agreement into `CLAUDE.md`, added this file and the ADR template; the owner merged it as pull request 1, which approves phase 0. The owner made the repository public, approved seven repository settings and applied them; four were confirmed by reading them back. The owner gave standing permission for task-named branches. Opened [pull request 2](https://github.com/gregmyers134/music_from_voice/pull/2) to bring `CLAUDE.md` and this file up to date with all of that.
- **Next:** When requirements arrive, propose an autonomy mode for the spec, then write `docs/spec.md` with acceptance criteria and out-of-scope items. No code before the spec is approved.
- **Waiting on the owner:** the items under "Waiting On".
