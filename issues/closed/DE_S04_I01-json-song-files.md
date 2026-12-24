# DE_S04_I01: Load songs from JSON files

_Last updated: 2026-12-24T02:49:24Z_

Opened: 2026-12-17
Closed: 2026-12-24
Reason: done - the JSON example matches the mixed timeline

## Problem

The pure-data path needs a song fully described in a file, without Rust code.

## Proposal

- A documented JSON format for songs, tracks, patterns and mix settings.
- `load_song_from_json(&str) -> Result<Song, LoadError>` with clear errors
  (file position and field).
- Example files under `examples/`.

## Done when

An example JSON song loads and evaluates to a checked-in golden timeline.
