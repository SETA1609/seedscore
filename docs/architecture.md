# Architecture

_Last updated: 2026-12-17T13:41:52Z_

seedscore is a Rust library crate with two modules:

| Module | Responsibility |
| --- | --- |
| `model` | The input data: `Note`, `Pattern`, `Track`, tick constants and validation. |
| `engine` | The pure `evaluate` function that turns a `Track` into `TimedEvent`s, plus JSON export. |

## Data flow

```
Track (JSON or Rust) --validate()--> Track --evaluate()--> Vec<TimedEvent> --export--> JSON
```

## Determinism contract

- Time is counted in integer ticks (`TICKS_PER_QUARTER_NOTE = 960`).
- `evaluate` performs no I/O, reads no clock and uses no randomness.
- JSON field order follows the struct definitions, so exported JSON is
  stable byte for byte.
- `tests/golden/` holds expected output. The golden test compares bytes, so
  any change in ordering, timing, pitch, duration or velocity fails it.

## Planned layers

From the project plan; see [roadmap](roadmap.md) for when each arrives.
Only the engine core and JSON export exist today.

| Layer | Responsibility | Story |
| --- | --- | --- |
| Interfaces | REPL, JSON/YAML data files, MCP agent endpoint | S04, S07 |
| Scripting / data layer | Rhai or Lua bindings, or direct data-driven composition | S07 |
| Sequencing and mixing engine | Deterministic evaluation, multi-track timeline, mix bus, seeded RNG | S01, S03, S06 |
| Data packs | Scales, instruments, kits, presets, song templates | S04 |
| Symbolic renderers | MIDI, JSON event stream, text score, game timeline | S05 |
| Audio file renderers | Offline WAV and MP3, outside guideline tests | S09 |
| Public library API | Stable interface for a future DAW, tools and games | S08 |

The sequencing and mixing core stays independent of every front-end.
