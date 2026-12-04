# Tasks

The working state of the project. `CLAUDE.md` says how work is done; this file
says where things stand. Read the latest handoff note first.

Task format: `- [ ] **Title** - context, mode (Hands-on / Checkpoint / Autonomous), link to the pull request`.
Finished tasks move to "Done" as `- [x] ~~Title~~ (date)`.

## Phase tracker

| # | Phase | Status | Artifact |
| --- | --- | --- | --- |
| 0 | Working agreement and scaffolding | In review | `CLAUDE.md`, `TASKS.md`, `docs/adr/` |
| 1 | Requirements | Not started: waiting on the owner | - |
| 2 | Spec | Not started | - |
| 3 | Architecture | Not started | - |
| 4 | Walking skeleton | Not started | - |
| 5 | Milestones | Not started | - |

Status values: Not started, In progress, In review, Approved.

## Active

- [ ] **Set up the working agreement** - `CLAUDE.md`, `TASKS.md` skeleton, ADR template. Checkpoint. [Pull request 1](https://github.com/gregmyers134/music_from_voice/pull/1) open, waiting for review.

## Waiting On

Things that need the owner.

- [ ] **Review and merge the working-agreement pull request** - since 2026-12-04
- [ ] **Send the product requirements** - since 2026-12-04. The spec is written from these.
- [ ] **Turn on branch protection for `main`** - since 2026-12-04. The repository is now public, so protection is available, but none is configured. Suggested: require a pull request before merging now; require CI to pass once CI exists.
- [ ] **Decide the GitHub Actions hardening settings before CI lands** - since 2026-12-04. The repository is public, so anyone can open a pull request from a fork. Suggested, under Settings → Actions → General: require actions to be pinned to a full commit SHA, set the default workflow token to read-only, and require approval before workflows run on pull requests from outside contributors.
- [ ] **Decide how per-task branches work in cloud sessions** - since 2026-12-04. Each session is given one branch and needs permission to push to any other. Options: one task per session, or standing permission to create task-named branches.

## Someday

Ideas, refactors and follow-ups noticed along the way. Nothing here is done
until it is moved to "Active" as a task of its own.

- [ ] **Fix the typo in the README** - "instrutents" should be "instruments". Noticed 2026-12-04.
- [ ] **Turn on "automatically delete head branches"** - a repository setting; keeps merged task branches from piling up.

## Done

## Handoff log

Newest first. One note per working session: what was done, what is next, what
is waiting on the owner.

### 2026-12-04

- **Done:** Checked the environment. Wrote the working agreement into `CLAUDE.md`. Added this file and the ADR template in `docs/adr/`. Opened a pull request for all three.
- **Next:** Once the pull request is merged and requirements arrive, propose an autonomy mode for the spec, then write `docs/spec.md` with acceptance criteria and out-of-scope items. No code before the spec is approved.
- **Waiting on the owner:** the four items under "Waiting On".
