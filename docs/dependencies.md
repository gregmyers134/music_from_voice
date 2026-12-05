# Dependencies

Every library the project depends on directly, why it is there, and its
licence (`LIC-2`). A new dependency is added to this table in the same pull
request that adds it to `Cargo.toml`.

Each of these brings libraries of its own. Those are not listed by hand:
`cargo deny check`, which CI runs on every pull request, checks the licence
of every one of them against the list in `deny.toml` and fails if any is not
allowed. `Cargo.lock` pins the exact version of every one.

| Library | Version | Licence | Used by | Why it is needed | What removing it would cost |
| --- | --- | --- | --- | --- | --- |
| `cpal` | 0.18.2 | Apache-2.0 | `devices` | Reaches the microphone and loudspeaker on macOS and Windows. | High. Decided in ADR 0001. All use of it is in one file, `crates/devices/src/audio.rs`. |
| `rtrb` | 0.4.1 | MIT OR Apache-2.0 | `devices` | A fixed-size queue between two threads that never blocks and never asks for memory. Carries microphone audio, commands and events to and from the audio thread (ADR 0003). | Low. Other libraries offer the same, and all use is in `crates/devices/src/bridge.rs`. |
| `eframe` (with `egui`) | 0.38.0 | MIT OR Apache-2.0 | `app` | The window and everything drawn in it. | High. Decided in ADR 0002. |
| `hound` | 3.5.1 | Apache-2.0 | `harness` | Reads WAV files so the engine can be run on recordings. | Low. One function uses it. |

The `engine` has no dependencies at all, on purpose (ADR 0003).

## Choices made when adding them

- **`eframe` draws with `wgpu`,** which uses Metal on macOS and DirectX on
  Windows. The alternative, OpenGL, is deprecated on macOS.
- **`eframe`'s optional extras are off** except screen-reader support, its
  built-in fonts, and X11 (only so the window can be opened on Linux while
  developing).
- **`cpal`'s `realtime` feature is off.** It raises the priority of the audio
  thread on Windows, and brings another library whose licence has not been
  checked yet. macOS gives the audio thread real-time priority without it.
  Whether Windows needs it is listed in `TASKS.md`.

## Licences other than the permissive ones

- **Fonts.** `egui` ships with fonts under the SIL Open Font License 1.1 and
  the Ubuntu Font Licence 1.0. Both allow the font files to be bundled with
  any software. `deny.toml` allows them for that one package only.
- **LAME** (LGPL), for MP3 export, is the one exception the owner has allowed
  to `LIC-1`. It is not used yet.

## Still to do before anything is distributed

The licences above ask that their notices travel with the application. No
build is distributed yet. When packaging is built, it must gather the notices
of every dependency into the application (listed in `TASKS.md`).
