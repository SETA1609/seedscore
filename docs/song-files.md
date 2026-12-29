# Song files

_Last updated: 2026-12-29T05:55:18Z_

The caller reads one document and passes its text to
`load_song_from_json`. On success, pass the returned `Song` to
`evaluate_song`. The [example](../examples/song.json) is the existing
mixed timeline fixture, including muted and soloed tracks and a rest.

A song has a string `name`, ordered `tracks` and a `mix_bus`.
Each entry pairs a `track` (string `name`, `pattern` containing an
ordered `notes` array) with a `mix`. Each note has an integer
`duration_ticks` from 0 through 4294967295, a `velocity` from 0 through
127 and a MIDI `pitch` from 0 through 127 or null for a rest.
The bus and each mix have integer `volume` (0 through 127) and `pan`
(−64 through 63). Each track mix also requires boolean `mute` and `solo`.

## Reading errors

`LoadError` gives a message and a path such as
`tracks[0].track.pattern.notes[2].velocity`. Indices start at zero.
Syntax and type errors carry source coordinates when available.
After decoding, `Song::validate` checks even silent tracks. These errors
identify the field by path because the decoded song has no source spans.

## YAML

Pass one document to `load_song_from_yaml`. The [YAML example](../examples/song.yaml)
uses block lists. Flow mappings such as `{volume: 100, pan: -50}` work
too. Use unquoted integers and booleans for mix settings and explicit
`null` for a rest. Both formats produce the same validated Rust value.
The loader rejects a second document in the same string.

## Validation

The [JSON Schema](../schemas/song.schema.json) describes a complete song.
Only the top-level `cues` array is optional. Write a rest with an explicit null pitch.
Unknown fields are errors, even in nested objects. Use integer literals
for tick counts and MIDI values. A sequence cannot replace a named object.

For example, the [invalid bus](../tests/invalid/unknown.json) reports
`mix_bus.gain` as an unknown field. The other invalid fixtures cover
a missing pan and a volume above 127. Both loaders report these paths.

## Named cues

A [song with cues](../examples/cues.json) adds an array at the top level.
Each entry requires a string `name` and an integer `tick` from zero through
18446744073709551615. The tick counts from the beginning of the song.
The same structure works in YAML.

```yaml
cues:
  - name: Gate opens
    tick: 1440
```

Omitting the array gives an empty list. Serialization omits empty lists
of cues. The [game timeline](exporters.md#game-timeline) sorts markers
for playback and leaves the input order intact.
