# DE_S05_I03 — game timeline export

_Last updated: 2026-12-29T05:53:42Z_

## Problem and goal

Games need named markers synchronized with evaluated notes. Include ticks for all consumers and optional millisecond coordinates for a fixed tempo.

## Design and verification

Add Cue with a name and a u64 tick to the song model and schema.
Default missing cues to an empty list and omit empty lists on write.
Preserve existing file and evaluation goldens. Update Rust fixtures for
the new field. Validate songs before export and reuse the mixed timeline.

Sort markers stably by tick. Accept an optional nonzero integer tempo,
compute absolute times in u128 and subtract rounded endpoints for durations.
Check a golden game document, schema errors, duplicate markers, missing
tempo, boundary rounding and large ticks.

## Out of scope

Tempo maps, playback, game-specific callbacks and new dependencies.
