# Plan: TrackMix with volume and pan

_Last updated: 2026-12-22T12:32:47Z_

Issue: AE_S03_I02

## Problem

Tracks cannot be balanced against each other or placed in the stereo field.

## Goal

Songs reject out-of-range mix values, and every timeline event carries the
volume and pan that result from its track mix and the mix bus.

## Interface (`src/mix.rs`)

Declared with the red tests; bodies are unimplemented until the
implementation commit.

- `InvalidMixValue` (`Volume(u8)`, `Pan(i8)`)
- `SongValidationError` (`InvalidNote`, `InvalidTrackMix`, `InvalidMixBus`),
  with `Display` and `Error`
- `Song::validate(&self) -> Result<(), SongValidationError>`
- `EffectiveMix { volume, pan }`
- `effective_mix(track_mix: &TrackMix, mix_bus: &MixBus) -> EffectiveMix`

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
