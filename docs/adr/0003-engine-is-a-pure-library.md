# 0003. The engine is a pure library with a strict audio-thread rule

- **Status:** Proposed
- **Date:** 2026-12-05
- **Decided by:** the owner, by merging the pull request that adds this record

## Context

Three requirements pull on the same piece of code, the part that listens to the
voice and makes sound:

- It must respond within milliseconds and never stutter (`LAT-1` to `LAT-4`,
  `PERF-1`).
- It must be testable with no microphone, loudspeaker or window, because cloud
  sessions and CI have none (`TEST-1`).
- It must give identical results every time for the same input (`EXP-7`,
  `PRJ-3`, `TRG-9`).

The sound card calls the application every few milliseconds and expects a
block of output samples back before the next call. With 128-sample buffers at
48 kHz that is every 2.7 ms. If the reply is late even once, the user hears a
click.

## Decision

All listening, musical logic, sound-making and recording live in one library,
`engine`, which has no access to devices, files, the clock, threads or the
screen. It is driven by one call: here is a block of input samples, fill this
block of output samples, and report the events that happened. The engine has
no clock: time passes only as samples arrive. Whatever block size it is
handed, it works through the audio in inner blocks of one fixed length, so
results do not depend on the sound card's buffer size. Positions of recorded
events are kept in musical time (fractions of a beat), so they do not depend
on the sample rate either.

The engine owns the live project, meaning the settings in force and the
recorded tracks. Other threads change them only by sending commands, and
learn of changes only from the engine's reports.

Code that runs inside that call follows the audio-thread rule: it never asks
the system for memory or gives any back, never takes a lock shared with
another thread, and never reads or writes files or prints. It exchanges
messages with the rest of the application only through fixed-size queues that
cannot block.

## Alternatives considered

| Option | For | Against |
| --- | --- | --- |
| Pure engine library, driven block by block (chosen) | Live playing, file tests and export all run the same code. Results are repeatable. The rule is checkable by tests. | Everything the engine needs must be prepared and handed to it in advance, which takes more design than reaching for a file or a setting when needed. |
| Engine that owns its devices | Less code at the start: the engine opens the microphone itself. | Cannot run in CI or a cloud session. Export would need a second code path, and two paths drift apart. |
| Analysis on a separate thread from sound-making | The audio thread does less work per call. | Adds a hand-over delay to every note and trigger, in a product whose main risk is latency. That the processor has time to spare without it is an assumption until `PERF-2` measures it. |
| Locks between interface and engine, kept "short" | Simplest to write. | A lock held by the interface while the system pauses that thread stalls the audio thread. It works in testing and clicks in front of an audience. |

The second option lost on testability, which the spec makes a requirement.
The third lost because it spends latency to save processor time that nothing
has yet shown to be short. The fourth lost because its failures
are rare, timing-dependent and nearly impossible to reproduce.

## Consequences

- Export is the engine run faster than real time. It plays the recorded
  events through the same sound code as live playing, so there is no second
  implementation to drift away from the first (`EXP-7`).
- Every accuracy and latency criterion can be an automated test on files.
- A cloud session can build and test the engine on Linux with nothing
  installed, although Linux is not a supported platform for users.
- The engine cannot load a sound, grow a list or log a message while playing.
  Sounds are prepared, and space for recordings is set aside, before playing
  starts. Slow work such as training a trigger happens on a worker thread and
  the result is handed over through a queue.
- A test guard fails the build if engine code asks for memory during
  processing. It only sees the paths the tests exercise, and it does not see
  locks or other slow calls, so the rule is also checked in code review.
- Two threads never edit the same project data, so a recording cannot be
  overwritten by a setting changed at the same moment.
- Debugging by printing from inside the engine is not available. Diagnostic
  events go out through the same queue as everything else.

## Cost of reversing

High once features exist, because every feature is written to this rule.
Relaxing the rule in one place is cheap and is exactly how audio glitches get
in, so it should be treated as a bug, not a shortcut.

Signs it should be revisited: the engine's work per block comes close to the
time available on the reference machine (`PERF-2` measures this), which would
argue for moving analysis to its own thread; or a feature turns out to be
impossible to express without access the engine does not have.
