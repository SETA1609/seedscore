# Plan 0001: Contributor rules and naming refactor

_Last updated: 2026-12-17_

## Problem

The foundation commit works, but the repository has no written rules for
contributors or AI agents. Some names are terse (`cursor`, `out`, `back`,
`f`, `PPQ`), one literal string is repeated (`"TimedEvent always serializes"`),
validation errors are a per-field enum with duplicated message text, and
there is no place for design documentation.

## Goal

1. Add `AGENTS.md` with the rules: verbose descriptive names; repeated
   literals become a `const` or `enum`; long `if` chains become a state
   machine; determinism; required checks; a four-commit workflow for
   AI-assisted work; `Supported-by:` instead of `Co-Authored-By:` trailers.
2. Add a `docs/` folder: architecture, data model, roadmap, plans.
3. Bring the existing code in line with the rules.

## Design

- Rename `PPQ` to `TICKS_PER_QUARTER_NOTE` and `MIDI_MAX` to
  `MIDI_MAX_VALUE`; add `REST_VELOCITY`.
- Replace the two-variant `ValidationError` enum with a struct
  `{ note_index, field: MidiField, invalid_value }` and a `MidiField` enum,
  so the message format lives in one place.
- Engine: descriptive local names and a single const for the
  serialization invariant message.
- Tests: named constants for durations, pitches and the out-of-range value;
  split validation tests per field and assert the error contents.
- Evaluation output is unchanged, so the golden file stays as is.

## Out of scope

Multi-track, mixing, seeds, MIDI/audio export, REPL/MCP, GUI.
