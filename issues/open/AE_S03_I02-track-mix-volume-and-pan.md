# AE_S03_I02: TrackMix with volume and pan

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

Tracks cannot be balanced against each other or placed in the stereo field.

## Proposal

- Add `TrackMix { volume, pan }` per track and a `MixBus` on the song.
- Integer ranges, no floats (for example volume 0..=127, pan -64..=63),
  validated like MIDI values.
- Mixed events carry the effective volume and pan.

## Done when

Validation rejects out-of-range values; mixed output includes mix values deterministically.
