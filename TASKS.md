# Tasks

The working state of the project. `CLAUDE.md` says how work is done; this file
says where things stand. Read the latest handoff note first.

Task format: `- [ ] **Title** - context, mode (Hands-on / Checkpoint / Autonomous), link to the pull request`.
Finished tasks move to "Done" as `- [x] ~~Title~~ (date)`.

## Phase tracker

| # | Phase | Status | Artifact |
| --- | --- | --- | --- |
| 0 | Working agreement and scaffolding | Approved (merged 2026-12-04) | `CLAUDE.md`, `TASKS.md`, `docs/adr/` |
| 1 | Requirements | Received 2026-12-05; in review with the spec | `docs/requirements.md` ([pull request 3](https://github.com/gregmyers134/music_from_voice/pull/3)) |
| 2 | Spec | In review | `docs/spec.md` ([pull request 3](https://github.com/gregmyers134/music_from_voice/pull/3)) |
| 3 | Architecture | Not started | - |
| 4 | Walking skeleton | Not started | - |
| 5 | Milestones | Not started | - |

Status values: Not started, In progress, In review, Approved.

## Active

- [ ] **Write the spec** - acceptance criteria, assumptions, out-of-scope items and questions, from the owner's requirements. Checkpoint (the recorded default for docs work). [Pull request 3](https://github.com/gregmyers134/music_from_voice/pull/3) open on branch `claude/spec`.

## Waiting On

Things that need the owner.

- [ ] **Approve the spec by merging pull request 3** - since 2026-12-05. Its seven review questions were answered on 2026-12-05 (all recommendations accepted; the owner uses macOS) and are recorded in section 9 of `docs/spec.md`.
- [ ] **Record test audio for the corpus** - agreed 2026-12-05 (spec section 9, Q6): singing, humming, beatboxing, vowels and room noise, to be published in this repository. A recording list will come with the measurement experiments.
- [ ] **Add "require status checks" to the `main` protection rule** - once CI exists (walking skeleton).

## Someday

Ideas, refactors and follow-ups noticed along the way. Nothing here is done
until it is moved to "Active" as a task of its own.

- [ ] **Fix the typo in the README** - "instrutents" should be "instruments". Noticed 2026-12-04.

## Done

- [x] ~~Pin actions to a commit SHA, read-only workflow token, approval for outside contributors' workflows~~ (2026-12-05) - applied by the owner, confirmed from a screenshot of the settings page.
- [x] ~~Protect `main`, squash merge only, auto-delete head branches, secret scanning with push protection~~ (2026-12-04) - applied by the owner, confirmed by reading the settings back through the API.
- [x] ~~Set up the working agreement~~ (2026-12-04) - `CLAUDE.md`, `TASKS.md`, ADR template. Checkpoint. Merged by the owner in [pull request 1](https://github.com/gregmyers134/music_from_voice/pull/1).

## Handoff log

Newest first. One note per working session: what was done, what is next, what
is waiting on the owner.

### 2026-12-05

- **Done:** The owner confirmed the three Actions settings and sent the product requirements. Recorded the requirements and wrote the spec (118 criteria, 21 of them provisional, 20 assumptions, 7 questions). An independent review found 15 defects, all fixed. Opened pull request 3 from `claude/spec`; pushing a second branch from a session works.
- **Next:** After the spec is approved: run the short throwaway experiments the owner agreed to (spec section 9, Q3) to measure the provisional numbers, proposing an autonomy mode first; then the architecture phase (stack proposal, module outline, decision records), which recommends Hands-on because the stack is costly to reverse.
- **Waiting on the owner:** review and merge of pull requests 2 and 3. The spec's seven questions are answered.
### 2026-12-04

- **Done:** Checked the environment. Wrote the working agreement into `CLAUDE.md`, added this file and the ADR template; the owner merged it as pull request 1, which approves phase 0. The owner made the repository public, approved seven repository settings and applied them; four were confirmed by reading them back. The owner gave standing permission for task-named branches. Opened [pull request 2](https://github.com/gregmyers134/music_from_voice/pull/2) to bring `CLAUDE.md` and this file up to date with all of that.
- **Next:** When requirements arrive, propose an autonomy mode for the spec, then write `docs/spec.md` with acceptance criteria and out-of-scope items. No code before the spec is approved.
- **Waiting on the owner:** the items under "Waiting On".
