# How the song schema works

_Last updated: 2026-12-24T02:57:41Z_

A schema describes acceptable data. In
[the song schema](../../schemas/song.schema.json), `properties` names
the fields of an object, `required` lists those that must appear, and
`additionalProperties: false` catches spelling mistakes. A nullable pitch
still has to be present.

A local `$ref` points to a definition under `$defs`. For example,
the MIDI range applies to both velocity and volume. The Python check in
`tools/validate_song.py` follows these references inside the same file.
No schema download is needed. The Rust loaders and the Python tool
share [invalid examples](../../tests/invalid) so diagnostics can be
checked against the same inputs.
