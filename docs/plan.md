# Plan: TrackMix with volume and pan

_Last updated: 2026-12-22T09:45:53Z_

Issue: AE_S03_I02

## Problem

Tracks cannot be balanced against each other or placed in the stereo field.

## Goal

Songs reject out-of-range mix values, and every timeline event carries the
volume and pan that result from its track mix and the mix bus.

## Design

- `effective_mix`: volume is `track * bus / 127` rounded down, computed in a
  wider integer; pan is `track + bus` limited to `-64..=63`. No floats. A
  bus at its defaults leaves the track mix unchanged.
- `Song::validate` checks tracks by index (notes, then volume, then pan) and
  the bus last, and returns the first problem.
- `Display` for `SongValidationError` names the place, the value and the
  valid range.
- `evaluate_song` writes the effective values into each event.

## Tests

`tests/track_mix.rs`. `timeline_events_carry_the_effective_mix` needs
AE_S03_I01 merged first; the others depend only on this issue.

## Out of scope

Mute and solo (AE_S03_I03), automation.
