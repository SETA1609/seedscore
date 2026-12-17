# seedscore

_Last updated: 2026-12-17T13:31:50Z_

seedscore is a deterministic music engine for humans and agents alike: you describe a track as plain data (notes with MIDI pitch, velocity and a duration in integer ticks at 960 ticks per quarter note, with rests as notes without a pitch), and the pure `evaluate` function turns it into a list of timed events that is identical on every run, with no I/O, floating-point time or randomness involved. Tracks and events serialize to JSON with serde, and a checked-in golden file guards the output byte-for-byte. Run `python3 tools/check.py` to run every check, see `docs/` for design notes, `docs/roadmap.md`, `stories/` and `issues/` for planned work and `AGENTS.md` for contribution rules; multi-track mixing, seeds, MIDI and audio export are planned for later commits.
