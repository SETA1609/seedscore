# DE_S04_I01 – JSON song loading

_Last updated: 2026-12-24T02:44:16Z_

## Problem and goal

DE_S04_I01 needs a way to load a complete song without writing Rust.
Preserve the documented Song shape and reproduce the mixed timeline
fixture byte for byte.

## Design

Expose load_song_from_json(&str) -> Result<Song, LoadError> in a loader
module. Decode a single document, retain the field path and source
position for parse failures and check Song::validate before returning.
Exercise the existing multi-track example, failure paths and deterministic
round trips. Keep file access with the caller.

## Out of scope

YAML, schema publication, named packs and changes to evaluation.
