# Export formats

_Last updated: 2026-12-29T05:51:37Z_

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
