# 0002. egui for the interface

- **Status:** Proposed
- **Date:** 2026-12-05
- **Decided by:** the owner, by merging the pull request that adds this record

## Context

The interface is a dark, four-tab window with a transport bar (`UI-1` to
`UI-3`). Its centrepiece is a circular pitch wheel that follows the voice
live: it must redraw at 30 frames per second or more and trail the sound by
no more than 50 ms (`UI-4`, `UI-5`). The look must be original (`UI-7`).

The language is Rust (ADR 0001). The interface holds no musical logic; it
sends commands to the engine and shows what the engine reports (ADR 0003).

Library facts were checked against official pages on 2026-12-05.

## Decision

Build the interface with `egui`, run through its desktop wrapper `eframe`
(both licensed MIT or Apache-2.0).

`egui` is an "immediate-mode" toolkit: many times a second the application
runs a function that describes the whole window from its current data, and
the toolkit draws it with the graphics card. There is no separate copy of the
interface to keep in step with the data.

## Alternatives considered

| Option | For | Against |
| --- | --- | --- |
| `egui` (chosen) | Same language as everything else, so one toolchain and no boundary to cross between interface and application. Redrawing the whole window every frame is exactly what a live pitch display needs. Custom drawing (lines, circles, text, filled shapes) is direct. Dark by default and fully themeable. Screen-reader support is built in on both platforms, though how well it covers custom-drawn parts such as the pitch wheel was not checked. | Plain-looking until themed. Layouts are less flexible than a web page's. Still changing: releases can break existing code, so upgrades must be deliberate. |
| Tauri (a web page inside a native window, with Rust behind it) | The most freedom over appearance, using HTML and CSS. Large pool of interface components and designers' tools. | A second language and toolchain (JavaScript, a package manager, a bundler). The window is drawn by a different browser engine on each platform, so appearance and speed must be checked on both. Live data must be sent across a boundary 30 to 60 times a second. |
| `iced` or `Slint` (other Rust toolkits) | Structured, and closer to how traditional interface toolkits work. | Neither was examined as closely as the two above. `Slint` is, as far as is known, offered under GPLv3 or its own royalty-free agreement, which would need checking against `LIC-1`. Neither has an evident advantage for a display that is redrawn every frame. |
| Native toolkits (one per platform) | Looks exactly like the platform. | Two interfaces to write and keep the same. |

Tauri is the real alternative and would be the better choice if the product's
success depended mainly on visual polish. It lost because this product's
success depends mainly on the engine, and a single language with no boundary
keeps the interface cheap to build and to test.

## Consequences

- One language, one build, one set of tools for the whole application.
- The pitch wheel is ordinary drawing code that reads the engine's latest
  report each frame. A circular arc is drawn as a many-sided line, which the
  toolkit handles.
- The window is asked to redraw continuously while audio is running, so the
  display stays live even when the user is not touching anything.
- The look has to be designed and built as a theme; nothing ready-made will be
  inherited. That work belongs to the interface milestones.
- `egui` versions are pinned, and an upgrade is its own task.
- Because the interface holds no musical logic, most behaviour is tested
  below it, on the engine.

## Cost of reversing

Moderate, and it grows with the number of screens. Since the interface only
sends commands and shows reports, replacing it means rewriting the `app`
part and nothing else. After the walking skeleton that is days of work; after
all four tabs exist it is weeks.

Signs to revisit: the themed interface cannot be made to look right for the
owner; layouts needed by the Chords or Assign tabs fight the toolkit; or an
`egui` release breaks more than an upgrade task can reasonably absorb.
