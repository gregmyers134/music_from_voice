# Decision records

A decision record (ADR) captures one choice that would be costly to reverse:
what was decided, why, and what else was considered. It exists so that a later
reader, with no memory of the discussion, can tell whether the reasons still
hold.

## When to write one

Write one when undoing the choice later would cost real work: the stack, the
data model, an external service, a file format, an authentication scheme. Do
not write one for choices that are cheap to change.

## How

1. Copy `0000-template.md` to `NNNN-short-title.md`, using the next free number.
2. Fill it in. Keep it to about one page.
3. Add it to the index below, in the same pull request as the change it explains.

A record is not edited after it is accepted, apart from its status. To change a
decision, write a new record and mark the old one "Superseded by NNNN".

## Index

| # | Title | Status | Date |
| --- | --- | --- | --- |
| [0001](0001-rust-with-cpal-and-midir.md) | Rust, with cpal for audio and midir for MIDI | Proposed | 2026-12-05 |
| [0002](0002-egui-for-the-interface.md) | egui for the interface | Proposed | 2026-12-05 |
| [0003](0003-engine-is-a-pure-library.md) | The engine is a pure library with a strict audio-thread rule | Proposed | 2026-12-05 |
