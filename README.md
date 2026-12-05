# music_from_voice

A desktop application for making an instrumental track with only your voice
and a microphone: sing a note and an instrument plays it, beatbox and drums
play, and the layers are recorded and exported. For macOS and Windows.

**Status: walking skeleton.** The application so far does one thing end to
end: you sing or hum, it works out the note, shows it, and plays a plain tone
at that note. Everything else in [the spec](docs/spec.md) is still to come.
The point of this stage is that every part of the design exists, is tested,
and runs, before features are added to it.

## Running it

You need Rust, installed with [rustup](https://rustup.rs). The file
`rust-toolchain.toml` names the exact compiler version, and rustup fetches it
by itself the first time you build.

```bash
cargo run --release -p app
```

The first build takes a few minutes. Then:

1. **Put on headphones.** With loudspeakers the microphone hears the tone,
   and the note never ends.
2. Press **Start**. The first time, macOS asks whether the program you
   started it from (Terminal, for example) may use the microphone. Allow it.
3. Sing or hum a steady note. The note's name appears and you hear the tone.

If nothing is heard, the window says what it knows. "The microphone is
delivering complete silence" usually means macOS has not allowed microphone
access: it reports no error, it just hands over silence. Allow it in System
Settings, Privacy & Security, Microphone, then press Stop and Start.

On Windows, leave Buffer at "Let the system choose": the usual Windows audio
mode offers one size only. The application has not yet been run on a real
Windows machine, only built and tested there by CI.

The "Audio health" panel shows the figures that can only be measured on a
real machine. [docs/manual-checks.md](docs/manual-checks.md) says what to
try and what to write down.

## Running the engine on a file

The engine can be run with no microphone, sound card or window. This is how
it is tested, and it works on any WAV file:

```bash
cargo run --release -p harness -- path/to/recording.wav
```

It prints each note with the time it started and ended, then how much
processor time the engine needed.

## Working on it

| To | Run |
| --- | --- |
| Build everything | `cargo build --workspace` |
| Run all the tests | `cargo test --workspace` |
| See the measured figures | `cargo test -p engine -- --nocapture` |
| Check for common mistakes | `cargo clippy --workspace --all-targets -- -D warnings` |
| Format the code | `cargo fmt --all` |
| Check dependency licences | `cargo deny check` (install once with `cargo install cargo-deny --locked`) |

CI runs these on every pull request: the lint and all the tests on macOS and
Windows, and the formatting check, the licence check and the engine's tests
on Linux.

On Linux, which is used for development but not supported for users, building
the application needs the ALSA headers (`libasound2-dev` on Debian and
Ubuntu). The engine and harness need nothing.

## How the code is laid out

The reasons are in [docs/architecture.md](docs/architecture.md) and the
decision records in [docs/adr/](docs/adr/).

| Folder | What it is |
| --- | --- |
| `crates/engine` | All the listening, deciding and sound-making. It touches no device, file, clock, thread or screen, so the same code runs live and in tests. |
| `crates/devices` | Connects the engine to the microphone and loudspeaker, and keeps the dropout counter and load meter. |
| `crates/app` | The window. No musical logic. |
| `crates/harness` | Runs the engine over audio files. |
| `crates/test_support` | Shared by the tests: generated signals, and the guard that fails a test if audio code asks for memory. |
| `docs/` | Requirements, spec, measurements, architecture, decision records. |

`CLAUDE.md` describes how work is done in this repository, and `TASKS.md`
where it stands.

## Licence

Apache 2.0; see [LICENSE](LICENSE). The dependencies and their licences are
listed in [docs/dependencies.md](docs/dependencies.md).
