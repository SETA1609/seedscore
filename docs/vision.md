# Vision

_Last updated: 2026-12-17T13:41:34Z_

**Music as reproducible data.** Anyone, a person at a keyboard or an AI
agent, can describe a song, mix it and get exactly the same result every
time, on every machine.

## Where we are going

- A **headless-first engine in Rust** for sequencing, mixing and
  generating music. No GUI is needed to create a finished song.
- **Three equal ways in:** a REPL for people, plain JSON/YAML data files,
  and MCP tools for AI agents. All three drive the same core.
- **Determinism as a promise:** the same script, data file or MCP request,
  with the same seed, data packs and mix settings, gives bit-for-bit
  identical output, protected by golden-vector tests.
- **Many outputs:** MIDI, JSON event streams, text scores and game
  timelines with cues first; offline WAV and MP3 rendering later.
- **A library others build on:** a stable API that a future visual DAW,
  games and tools can use. The DAW itself is a separate project.

## What success looks like

A human or an AI creates tracks, mixes them into a song and receives a
reproducible symbolic result (MIDI, JSON, internal timeline) that matches
its golden vectors.

See also [mission](mission.md) and [roadmap](roadmap.md).
