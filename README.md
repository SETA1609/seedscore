# seedscore

_Last updated: 2026-12-29T05:53:25Z_

seedscore is a deterministic music engine for humans and agents alike: you describe a track as plain data (notes with MIDI pitch, velocity and a duration in integer ticks at 960 ticks per quarter note, with rests as notes without a pitch), and the pure `evaluate` function turns it into a list of timed events that is identical on every run, with no I/O, floating-point time or randomness involved. Tracks and events serialize to JSON with serde, and a checked-in golden file guards the output byte-for-byte. Run `python3 tools/check.py` to run every check, see `docs/` for design notes, `docs/roadmap.md`, `stories/` and `issues/` for planned work and `AGENTS.md` for contribution rules; see `docs/vision.md`, `docs/mission.md` and `docs/roadmap.md` for where the project is going: seeded generation, a REPL and MCP tools, a stable library API and, later, WAV/MP3 rendering.

## Song files

Pass the text of [the JSON example](examples/song.json) to
`seedscore::load_song_from_json`. The loader checks the song before
returning it. See [song files](docs/song-files.md) for the format.

Use `seedscore::load_song_from_yaml` with [the YAML twin](examples/song.yaml)
for the same song in block syntax.

Validate a standalone JSON song with
`python3 tools/validate_song.py examples/song.json`. Editors can use
[the song schema](schemas/song.schema.json).

[Versioned data packs](docs/data-packs.md) let song files reuse named
scales, instruments, drum kits, presets and song templates.

## Exports

Pass a loaded song to `seedscore::export_midi(&song)?` to get Standard MIDI
File bytes. The caller chooses where to save them.
See [export formats](docs/exporters.md) for examples and limits.

For a mixed timeline, call `let timeline = seedscore::evaluate_song(&song);`.
Use `seedscore::timeline_to_json_string(&timeline)` for a versioned event
stream or `seedscore::timeline_to_text_score(&timeline)` for a line per note.
