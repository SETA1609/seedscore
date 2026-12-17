# AE_S03_I01: Multiple tracks with volume and pan mixing

_Last updated: 2026-12-17T13:23:23Z_

Status: open
Opened: 2026-12-17

## Problem

A song has more than one part, but a `Track` is evaluated alone and has no
level or stereo position.

## Proposal

- A `Song` (or `Arrangement`) holding several tracks.
- Per-track volume and pan as integers (no floats), validated ranges.
- `evaluate` returns events tagged with their track, merged in a stable
  order (start tick, then track index, then pitch).
- New golden file for a multi-track song.

## Notes

This is the agreed next step after the foundation.
