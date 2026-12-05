# 0001. Rust, with cpal for audio and midir for MIDI

- **Status:** Proposed
- **Date:** 2026-12-05
- **Decided by:** the owner, by merging the pull request that adds this record

## Context

The application listens to a microphone and must answer with sound within
milliseconds, on macOS and Windows (`LAT-1` to `LAT-4`, `PLAT-1`). It must let
the user pick devices and buffer sizes (`SET-1`, `SET-2`), offer a MIDI port
to other software (`MID-1`), and work offline (`PRIV-1`). The repository is
Apache 2.0 and every dependency must allow that (`LIC-1`).

Two facts about how the project is built also matter. Most of the code is
written by short-lived cloud sessions that cannot hear the result, so
mistakes must be caught by tools, not by ear. And the owner is using the
project to learn good practice, so the tooling should make good practice the
easy path.

The facts below about libraries and licences were checked against their
official pages and source on 2026-12-05.

## Decision

Write the application in Rust (stable toolchain), using `cpal` to reach sound
cards and `midir` for MIDI ports. Keep both behind the application's own
`devices` part so that either can be replaced without touching the engine.

## Alternatives considered

| Option | For | Against |
| --- | --- | --- |
| Rust with `cpal` and `midir` (chosen) | As fast as C++ with no pauses for memory clean-up. The compiler rejects the memory and threading mistakes that cause crashes and corrupted sound in C++ audio code. (It does not catch slow operations on the audio thread; ADR 0003 covers those.) One tool (`cargo`) builds, tests, formats and locks dependencies on every platform. Libraries are permissively licensed (`cpal` Apache-2.0, `midir` MIT). | A steeper start than most languages. Fewer ready-made audio building blocks than C++. `cpal` has two gaps on Windows (below). |
| C++ with JUCE | The industry standard. Solves devices, MIDI, interface and plugin formats in one framework, with low latency on Windows. | Licensed under AGPLv3 or a proprietary agreement with a revenue cap. A public Apache 2.0 repository cannot depend on it without adopting one or the other, which breaks `LIC-1`. |
| C++ with small permissive libraries (miniaudio or RtAudio, RtMidi, Dear ImGui) | Licences fit. miniaudio offers the low-latency Windows modes that `cpal` lacks. | Gives up the compiler's safety checks in exactly the code where mistakes are hardest to find. Needs a separate build system, package manager and test framework, each to choose, configure and keep working on two platforms. |
| Web interface with the browser's audio (Electron, or Tauri with Web Audio) | Fastest way to a good-looking interface. | The browser, not the application, decides the buffer size, so `SET-2` cannot be met and latency is out of our hands. A web page can use MIDI ports but cannot create one, so `MID-1` cannot be met. |
| Python | Already used for the measurement experiments. | Pauses unpredictably, cannot run several threads of its own code at once, and is hard to ship as a desktop application. |
| Swift, or C# | Good native tools on one platform each. | Each is at home on only one of the two platforms. C# also pauses for memory clean-up. |

JUCE lost on licence alone; without `LIC-1` it would be the conventional
answer. C++ with small libraries is the real runner-up. It lost because this
project's main defence against bugs is tooling, and Rust's tooling is
stronger and comes in one piece.

## Consequences

**Easier:**

- Whole classes of bug are compile errors: using memory after freeing it, or
  two threads changing the same data. Forgetting to handle an error is a
  warning, and CI treats warnings as failures.
- One lock file (`Cargo.lock`) pins every dependency. `cargo deny` checks every
  dependency's licence against an allowed list. Run in CI on every pull
  request, it makes `LIC-1` and `LIC-2` automatic.
- The engine builds and tests on Linux with nothing installed, so cloud
  sessions can run the tests even though Linux is not supported for users.

**Harder, or committed to:**

- **Windows latency.** `cpal` uses Windows' standard shared audio mode only. It
  does not offer the exclusive or low-latency modes, so small buffers such as
  128 samples are probably not reachable on Windows through `cpal` alone. The
  spec sets round-trip targets (`LAT-3`) only for the reference Mac, so this
  does not block anything, but Windows may feel slower. If measurement shows
  it does, the Windows side of `devices` can be replaced: by calling Windows'
  low-latency audio interface directly, or by using miniaudio from Rust. The
  other common route, ASIO, is licensed under GPLv3 or a proprietary
  agreement and does not fit `LIC-1`.
- **Input and output are separate streams.** On macOS and Windows `cpal` gives
  the microphone and the loudspeaker a stream each, with no combined mode.
  The `devices` part must bridge them with a small queue, which adds one to
  two buffers of delay, and must absorb the slow drift between two devices
  that each keep their own time. Built and measured in the walking skeleton.
- **A MIDI port on Windows.** `midir` can create a port that other software
  sees on macOS, but not on Windows. Windows 11 now has built-in loopback
  ports that the user creates in its MIDI settings, and older versions need a
  third-party tool. This is the situation `MID-5` and assumption A12 already
  allow for: on Windows the application sends to a port the user selects, and
  the documentation explains the setup.
- **macOS 14.2 or later.** The current `cpal` needs it. The owner should
  confirm the reference Mac meets this.
- Fewer finished audio components exist than in C++, so instruments, effects
  and the vocoder are written here. The spec expects that anyway (`SND-7`).

## Cost of reversing

Very high after the walking skeleton: the language is the one choice that
touches every file. It should be treated as final once code exists.

The two libraries are much cheaper. Each is used only inside `devices`, so
replacing `cpal` or `midir` on one platform or both is a contained piece of
work that the engine and its tests never notice.

Signs to revisit the libraries: measured latency on Windows is too high to
play; the bridge between input and output streams causes audible problems;
or either library stops being maintained.
