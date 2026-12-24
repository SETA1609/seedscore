# Versioned data packs

_Last updated: 2026-12-24T03:04:22Z_

Start with the [JSON pack](../examples/packs/fixture.json) and its
[short song](../examples/packs/song.json). The same pair is available
as [YAML data](../examples/packs/fixture.yaml) and a
[YAML song](../examples/packs/song.yaml).

Call `load_pack_from_json` or `load_pack_from_yaml` for each pack.
Pass the song text and a slice of those packs to
`load_song_from_json_with_packs` or `load_song_from_yaml_with_packs`.
The caller supplies all data. No directories are searched.

## Reference format

A reference replaces a value in the document. For example, the entire
example song is a reference to a template.

```json
{"$pack":"fixture","version":1,"section":"templates","name":"mixed"}
```

The pack header has a nonblank `name` and positive integer `version`.
Each optional section maps names to members. The reference selects one
exact version. Loading two copies of that version is an error.

| Section | Selected value | Extra field on the reference |
| --- | --- | --- |
| `templates` | Complete song | None |
| `instruments` | Track with a name and a pattern | None |
| `presets` | Track mix | None |
| `scales` | MIDI pitch from a list | Zero-based `index` |
| `drum_kits` | MIDI pitch from a named drum | String `key` |

Members can contain further references. For scales and drum kits,
only the selected entry is expanded. The loader checks the selected
values in the context of the expanded [song](song-files.md).
An unavailable member, a missing version or a circular reference fails
loading. Keep the content of published versions fixed so a song continues
to resolve to the same values. The standalone JSON validator expects
the expanded song.

The resolver starts at depth zero and accepts depth through 64,
including both nested values and reference expansions. It visits
at most 100,000 values per load. These limits apply to the pack-aware
entry points. Use the plain loaders for a standalone song.
