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
- [ ] **Apply the seven approved repository settings** - approved by the owner on 2026-12-04; none applied yet. A cloud session cannot write repository settings (the session's proxy refuses), so the owner applies all seven in the GitHub settings pages. Afterwards a session can confirm the first four by reading them back; the three Actions settings need a screenshot.
  - **Protect `main`** (Settings → Branches): require a pull request before merging with 0 required approvals, block force pushes and deletion, apply to administrators too. Add "require status checks" once CI exists. Why: turns "nothing goes directly to main" from a convention into a rule GitHub enforces.
  - **Squash merge only** (Settings → General → Pull Requests): leave squash on, turn merge commits and rebase off. Why: one task is one pull request, so `main` reads as one commit per task; the small commits stay visible in the pull request.
  - **Automatically delete head branches** (same place). Why: merged task branches do not pile up.
  - **Secret scanning with push protection** (Settings → Advanced Security). Why: enforces "no secrets in the repository" at push time; free for public repositories.
  - **Require actions pinned to a full commit SHA** (Settings → Actions → General). Why: a tag can be moved to different code, a SHA cannot.
  - **Default workflow token read-only** (Settings → Actions → General → Workflow permissions). Why: limits what a faulty or compromised workflow can do.
  - **Require approval for workflows on pull requests from all outside contributors** (same page). Why: the repository is public, so anyone can open a pull request that would run in CI.
- [ ] **Decide how per-task branches work in cloud sessions** - since 2026-12-04. Each session is given one branch and needs permission to push to any other. Options: one task per session, or standing permission to create task-named branches.

## Someday

Ideas, refactors and follow-ups noticed along the way. Nothing here is done
until it is moved to "Active" as a task of its own.

- [ ] **Fix the typo in the README** - "instrutents" should be "instruments". Noticed 2026-12-04.

## Done

- [x] ~~Set up the working agreement~~ (2026-12-04) - `CLAUDE.md`, `TASKS.md`, ADR template. Checkpoint. Merged by the owner in [pull request 1](https://github.com/gregmyers134/music_from_voice/pull/1).

## Handoff log

Newest first. One note per working session: what was done, what is next, what
is waiting on the owner.

### 2026-12-04

- **Done:** Checked the environment. Wrote the working agreement into `CLAUDE.md`, added this file and the ADR template. The owner made the repository public and confirmed GitHub Actions is enabled. The owner merged pull request 1, which approves phase 0.
- **Next:** When requirements arrive, propose an autonomy mode for the spec, then write `docs/spec.md` with acceptance criteria and out-of-scope items. No code before the spec is approved.
- **Waiting on the owner:** the items under "Waiting On": the requirements, applying the seven approved repository settings, and the per-task branch question.
- **Note:** this bookkeeping update was made after the merge, so it is on the session branch and not yet on `main`. It goes in with the next pull request.
