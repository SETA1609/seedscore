# DE_S04_I02 – YAML song loading

_Last updated: 2026-12-24T02:49:40Z_

## Problem and goal

DE_S04_I02 needs a hand-editable twin of the JSON example with
identical evaluation and validation.

## Design

Decode a single YAML document with serde_yaml_ng and the same path
tracking adapter. Return Result<Song, LoadError> from
load_song_from_yaml(&str). Reuse the JSON loader's validation step.
Check block and flow syntax, invalid values and extra documents.

## Out of scope

File I/O, overlays and changes to the Song model.
