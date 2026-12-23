# Plan: effective_mix must not wrap on unvalidated volumes

_Last updated: 2026-12-23T05:43:27Z_

Issue: AE_S03_I07

## Problem

`effective_mix` casts `track volume * bus volume / 127` to `u8`.
`evaluate_song` does not validate, so volume 255 on the track and on the bus
gives 512, which wraps to 0: a very loud invalid mix becomes silent.

## Goal

`effective_mix`, and with it every `TimelineEvent`, never reports a volume
above `MAX_VOLUME`, whatever the input.

## Design

- Decision: limit the result to `MAX_VOLUME` (127), the way pan is already
  limited, instead of making `evaluate_song` return a `Result`. The
  signature stays the same and the function stays total and pure.
  `Song::validate` remains the way to reject bad input.
- Volumes in `0..=127` give exactly the same results as before, so no
  golden file changes.
- `docs/data-model.md` states the decision and drops the matching row from
  the "where the code differs" table.

## Tests

`tests/effective_mix_limits.rs`: 255 x 255, 200 x 127, 128 x 128 and 0 x 255,
the unchanged rounding for valid input, pan at both extremes, and an
`evaluate_song` event for a song with out-of-range volumes.

## Out of scope

Returning an error from `evaluate_song`; the timeline shape (AE_S03_I06).
