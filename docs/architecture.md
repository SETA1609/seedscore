# Architecture

_Last updated: 2026-12-29T05:55:18Z_

seedscore is a Rust library crate with these modules:

| Module | Responsibility |
| --- | --- |
| `loader` | Decode song files and validate them before evaluation. |
| `packs` | Resolve versioned references in caller-supplied documents before song validation. |
| `model` | The input data: `Note`, `Pattern`, `Track`, tick constants and validation. |
| `engine` | The pure `evaluate` function that turns a `Track` into `TimedEvent`s, plus JSON export. |
| `song` | `Song`, `Cue`, `SongTrack`, `TrackMix` and `MixBus`: several tracks with their mix settings. |
| `mix` | `Song::validate` and `effective_mix`, which combines a track's mix with the mix bus. |
| `audibility` | Which tracks sound, given every mute and solo setting. |
| `timeline` | The pure `evaluate_song` function that turns a `Song` into one ordered `Timeline`. |
| `midi` | Encode a validated song as a type 1 Standard MIDI File. |
| `exports` | Format a mixed timeline as versioned JSON or a text score. |
| `game` | Export a validated song with ordered cues and optional millisecond timing. |

## Data flow

```
Track (JSON or Rust) --validate()--> Track --evaluate()--> Vec<TimedEvent> --export--> JSON
Song  (JSON, YAML or Rust) --validate()--> Song  --evaluate_song()--> Timeline --> JSON or text score
Song --export_midi()--> Standard MIDI File bytes
Song + optional tempo --game_timeline_to_json_string()--> Game JSON
```

## Determinism contract

- Time is counted in integer ticks (`TICKS_PER_QUARTER_NOTE = 960`).
- `evaluate` performs no I/O, reads no clock and uses no randomness.
- JSON field order follows the struct definitions, so exported JSON is
  stable byte for byte.
- `tests/golden/` holds expected output. The golden test compares bytes, so
  any change in ordering, timing, pitch, duration or velocity fails it.

## Project layers

The [roadmap](roadmap.md) tracks progress on each layer.
The loader accepts the song documents described in [song files](song-files.md).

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
