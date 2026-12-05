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
| 5 | Milestones | Not started | - |

Status values: Not started, In progress, In review, Approved.

## Active

Nothing is active. The next task is phase 5, milestones; its autonomy mode is proposed in the latest handoff note and waits for the owner.

## Waiting On

Things that need the owner.

- [ ] **Finish the Mac checklist for the walking skeleton** - the first run was done on 2026-12-05 and its figures are in `docs/manual-checks.md`. Still unreported: steps 3 and 6 to 12 (silence, a scale, range, how the delay feels, other buffer sizes, unplugging a device, ten minutes without dropouts, the microphone-permission notice), and the exact Mac model. These inform the milestones; none holds up the next phase.
- [ ] **Record test audio for the corpus** - include a low, quiet hum held for five seconds, like the one that flickered between F2 and F#2 on the first Mac run. Agreed 2026-12-05 (spec section 9, Q6). What to record is in section 7 of `docs/measurements.md`; about 15 minutes. The spec now depends on these for `PIT-3`, `TRG-6` and `TRG-7`. To be published in this repository.
- [ ] **Add "require status checks" to the `main` protection rule** - proposed 2026-12-05, now that CI exists. In GitHub: Settings, Branches, edit the rule for `main`, tick "Require status checks to pass before merging", and add `checks`, `build and test (macos-latest)` and `build and test (windows-latest)`. Reason: without it a pull request can be merged while its tests are failing. CI's first full run passed on 2026-12-05 (pull request 7), so GitHub now offers the three checks by name.

## Someday

Ideas, refactors and follow-ups noticed along the way. Nothing here is done
until it is moved to "Active" as a task of its own.

- [ ] **A low, quiet held note flickers between two neighbouring notes** - seen on the owner's Mac on 2026-12-05: one hummed note at about 90 Hz, between F2 and F#2, at -38 dB, was reported as F2 and F#2 in turn. Belongs with the note-making milestone (scale and stickiness, `KEY` and `STK`). First find the cause from a recording run through the harness: either the pitch crosses the boundary, which stickiness and a scale address, or the note ends on a brief loss of pitch and restarts on the other side, which they do not, because a restarted note has no memory of the one before. A fix starts with a test built from that recording.
- [ ] **A loopback tool for the round trip** - `LAT-3` is measured by playing a test sound into the input and recording the output beside it. The skeleton shows the parts of the delay but cannot measure the whole. Noticed 2026-12-05.
- [ ] **Two devices that keep different time** - the hand-over drops or pads audio when the microphone and loudspeaker drift apart, and refuses devices at different sample rates (`crates/devices/src/bridge.rs`, `audio.rs`). The proper answer is to stretch the input slightly. A Mac's built-in microphone and loudspeaker are separate devices, so the owner's figures for "microphone gaps" and "audio skipped" will show how much this matters. Noticed 2026-12-05.
- [ ] **Restart a stalled stream by itself** - the window says when a stream has stopped being called and asks the user to press Stop and Start. Seen on a virtual sound card after a dropout; not known to happen on macOS. Noticed 2026-12-05.
- [ ] **Audio thread priority on Windows** - `cpal`'s `realtime` feature raises it, and brings a library whose licence needs checking first (`docs/dependencies.md`). Decide when Windows latency is measured. Noticed 2026-12-05.
- [ ] **Gather third-party licence notices into the application** - needed before any build is given to someone else (`docs/dependencies.md`). Belongs with packaging. Noticed 2026-12-05.
- [ ] **Package as a macOS application** - a proper application bundle asks for microphone access under its own name. Today the request is made in the name of the program it was started from, such as Terminal. Noticed 2026-12-05.
- [ ] **Choose which microphone channel to hear** - the skeleton hears the first channel only, which is wrong for an audio interface with the microphone in input 2. Belongs with `SET-1`. Noticed 2026-12-05.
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
