# Architecture

_Last updated: 2026-12-17T13:23:23Z_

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
