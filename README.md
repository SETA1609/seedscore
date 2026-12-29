# seedscore

_Last updated: 2026-12-29T06:08:18Z_

seedscore is a deterministic Rust music engine for humans and agents.
Describe a track with MIDI pitches, velocities, rests and durations in
integer ticks. At 960 ticks per quarter note, `evaluate` produces the
same events on every run. Mix tracks with `evaluate_song` and export
the result without audio hardware.

Run `python3 tools/check.py` for the full suite, including byte-for-byte
comparisons with the golden files. See the [design notes](docs/README.md),
[roadmap](docs/roadmap.md), [stories](stories/README.md), [issues](issues/README.md)
and [contributor rules](AGENTS.md).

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

For games, add [named cues](examples/cues.json) to a song and call
`seedscore::game_timeline_to_json_string(&song, std::num::NonZeroU32::new(120))?`
for ticks and milliseconds at 120 BPM. Use `None` for ticks alone.
Song files can omit cues. Existing Rust `Song` literals need a
`cues: Vec::new()` field if there are no markers.

## Planned instrument support

Today a pack's `instruments` section supplies tracks with patterns.
[S10 Instruments and sound design](stories/S10-instruments-and-sound-design.md)
will let a track select its sound independently of its notes. The
[offline renderer](stories/S09-audio-rendering.md) will use those choices
when producing audio.
