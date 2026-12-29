# Roadmap

_Last updated: 2026-12-29T06:08:05Z_

## Project goal

Build a **deterministic, headless-first music sequencing, mixing and
generation engine in Rust**. Humans and AI agents create tracks, mix them
into songs and render the results through a REPL, an optional Ratatui terminal UI,
pure data files or an MCP agent. A future visual DAW is a separate project that uses this engine
as a library. Why and how: [vision](vision.md), [mission](mission.md).

## Hard criterion

The engine produces **bit-for-bit identical output** against golden
vectors whenever the same script, data file or MCP request is evaluated
with the same seed, data packs and mix settings. Verified outputs are
symbolic: internal sequence state, mixed timeline, MIDI event lists and
JSON timelines. Mixing (levels, panning, simple automation) is part of the
deterministic core.

## Constraints

- The guideline test machine has **no sound hardware**: tests use symbolic
  outputs only. WAV/MP3 rendering is developed and tested elsewhere.
- It has **no internet**: all crates are vendored (DO_S02_I08).

## Stories

Each story lists its issues; each issue is a file in `issues/open/` or
`issues/closed/`.

| Order | Story | Status | Outcome |
| --- | --- | --- | --- |
| 1 | [S01 Engine foundation](../stories/S01-engine-foundation.md) | done | Core types and a deterministic single-track evaluator |
| 2 | [S02 Contributor workflow](../stories/S02-contributor-workflow.md) | in progress | Rules, docs, Python tooling, CI, vendored crates |
| 3 | [S03 Multi-track and mixing](../stories/S03-multi-track-and-mixing.md) | done | Songs with volume, pan, mute and solo |
| 4 | [S04 Data loader](../stories/S04-data-loader.md) | done | Songs from JSON/YAML with schemas and data packs |
| 5 | [S05 Exporters](../stories/S05-exporters.md) | done | MIDI, JSON timeline, text score, game timeline |
| 6 | [S06 Seeds and generation](../stories/S06-seeds-and-generation.md) | next | Seeded RNG and generative helpers |
| 7 | [S07 Interfaces](../stories/S07-interfaces.md) | planned | Scripting, REPL, optional Ratatui TUI and MCP tools |
| 8 | [S08 Stable library API](../stories/S08-stable-library-api.md) | planned | A versioned API for external consumers |
| 9 | [S10 Instruments and sound design](../stories/S10-instruments-and-sound-design.md) | planned | Assign sounds to tracks, select MIDI instruments and describe synths, samples and envelopes |
| 10 | [S09 Audio rendering](../stories/S09-audio-rendering.md) | planned | Offline WAV and MP3, outside guideline tests |

## Out of scope

A visual DAW with real-time playback, a visual mixer and plugin hosting:
that is a separate consumer project.
