# Export formats

_Last updated: 2026-12-29T05:53:25Z_

The exporters return data in memory. Callers handle file and device I/O.

## Standard MIDI File

```rust
use seedscore::{export_midi, load_song_from_json};

let song = load_song_from_json(include_str!("../examples/song.json"))?;
let bytes = export_midi(&song)?;
assert_eq!(bytes, include_bytes!("../tests/golden/song.mid").as_slice());
Ok::<(), Box<dyn std::error::Error>>(())
```

`export_midi` validates the whole song first. It writes format 1 at 960
ticks per quarter note. Each input track keeps its slot. A silenced track
contains just an end marker at tick zero. An empty song gets one such
chunk. The file carries no tempo map or program changes.

Audible tracks take consecutive MIDI channels starting at zero. Each
sends the effective volume (controller 7) and pan plus 64 (controller 10)
at tick zero. Receivers using General MIDI may play channel 10 (index 9)
as percussion. Notes keep their pitch and velocity, including velocity
zero, which MIDI receivers interpret as note-off. Each explicit note-off
precedes the next note-on, even when both occur at the same tick.
Trailing rests delay the end marker.

`MidiExportError` reports invalid songs and file limits. There are 16
independent channels, at most 65,535 track chunks, at most 2³² − 1 bytes
per chunk body and at most 268,435,455 ticks between messages.
See [MIDI basics](theory/midi-basics.md) for the byte layout.

## Mixed timeline JSON

`timeline_to_json_string(&timeline)` returns [version 1](../tests/golden/timeline_v1.json).
It adds the integer fields `version` and `ticks_per_quarter_note` before
the two arrays in [the mixed timeline](data-model.md). Consumers can check
the version before interpreting events and use the tick resolution without
a separate configuration file. Match each event to its effective mix by
`track_index`. Muted tracks can leave gaps in the indices.

Both timeline exporters preserve the given order. Use `evaluate_song` on
a validated song for chronological output. The JSON uses two spaces per
indent level and ends at the closing brace. Serializing `Timeline` directly
still gives the original two arrays without a format version.

## Text score

`timeline_to_text_score(&timeline)` writes one row per event. From left
to right the decimal fields are start tick (20 columns), track index (20),
duration in ticks (10), MIDI pitch (3) and velocity (3). Fields are
right-aligned with one separating space. Each row ends with LF. There
is no header, so an empty score is an empty string. Compare the
[example score](../tests/golden/score.txt) with the JSON stream above.
