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
| 4 | Walking skeleton | In progress | code, CI config |
| 5 | Milestones | Not started | - |

Status values: Not started, In progress, In review, Approved.

## Active

- [ ] **Walking skeleton** - sing and hear a plain tone follow the pitch, with a file-driven test and CI on both platforms (`docs/architecture.md`, section 7). Checkpoint, chosen by the owner on 2026-12-05. In progress on branch `claude/walking-skeleton`; no pull request yet.

## Waiting On

Things that need the owner.

- [ ] **Record test audio for the corpus** - agreed 2026-12-05 (spec section 9, Q6). What to record is in section 7 of `docs/measurements.md`; about 15 minutes. The spec now depends on these for `PIT-3`, `TRG-6` and `TRG-7`. To be published in this repository.
- [ ] **Add "require status checks" to the `main` protection rule** - once CI exists (walking skeleton).

## Someday

Ideas, refactors and follow-ups noticed along the way. Nothing here is done
until it is moved to "Active" as a task of its own.

- [ ] **A tuning-reference setting** - singers in the measurement data sat a median of 20 cents from standard tuning (`docs/measurements.md`, 4.1). Noticed 2026-12-05.
- [ ] **Fix the typo in the README** - "instrutents" should be "instruments". Noticed 2026-12-04.

## Done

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
