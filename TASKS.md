# Tasks

The working state of the project. `CLAUDE.md` says how work is done; this file
says where things stand. Read the latest handoff note first.

Task format: `- [ ] **Title** - context, mode (Hands-on / Checkpoint / Autonomous), link to the pull request`.
Finished tasks move to "Done" as `- [x] ~~Title~~ (date)`.

## Phase tracker

| # | Phase | Status | Artifact |
| --- | --- | --- | --- |
| 0 | Working agreement and scaffolding | Approved (merged 2026-12-04) | `CLAUDE.md`, `TASKS.md`, `docs/adr/` |
| 1 | Requirements | Not started: waiting on the owner | - |
| 2 | Spec | Not started | - |
| 3 | Architecture | Not started | - |
| 4 | Walking skeleton | Not started | - |
| 5 | Milestones | Not started | - |

Status values: Not started, In progress, In review, Approved.

## Active

## Waiting On

Things that need the owner.

- [ ] **Send the product requirements** - since 2026-12-04. The spec is written from these.
- [ ] **Confirm the three Actions settings** - since 2026-12-04. Approved: actions pinned to a full commit SHA, default workflow token read-only, approval required for workflows from all outside contributors. A session cannot read these; a screenshot of Settings → Actions → General confirms them.
- [ ] **Add "require status checks" to the `main` protection rule** - once CI exists (walking skeleton).

## Someday

Ideas, refactors and follow-ups noticed along the way. Nothing here is done
until it is moved to "Active" as a task of its own.

- [ ] **Fix the typo in the README** - "instrutents" should be "instruments". Noticed 2026-12-04.

## Done

- [x] ~~Protect `main`, squash merge only, auto-delete head branches, secret scanning with push protection~~ (2026-12-04) - applied by the owner, confirmed by reading the settings back through the API.
- [x] ~~Set up the working agreement~~ (2026-12-04) - `CLAUDE.md`, `TASKS.md`, ADR template. Checkpoint. Merged by the owner in [pull request 1](https://github.com/gregmyers134/music_from_voice/pull/1).

## Handoff log

Newest first. One note per working session: what was done, what is next, what
is waiting on the owner.

### 2026-12-04

- **Done:** Checked the environment. Wrote the working agreement into `CLAUDE.md`, added this file and the ADR template; the owner merged it as pull request 1, which approves phase 0. The owner made the repository public, approved seven repository settings and applied them; four were confirmed by reading them back. The owner gave standing permission for task-named branches. Opened [pull request 2](https://github.com/gregmyers134/music_from_voice/pull/2) to bring `CLAUDE.md` and this file up to date with all of that.
- **Next:** When requirements arrive, propose an autonomy mode for the spec, then write `docs/spec.md` with acceptance criteria and out-of-scope items. No code before the spec is approved.
- **Waiting on the owner:** the items under "Waiting On".
