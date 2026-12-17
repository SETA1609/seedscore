# AE_S03_I01: Song and timeline types

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

A song has several parts, but the engine only evaluates one `Track` at a time.

## Proposal

- Add `Song` (name, ordered list of tracks) and a mixed `Timeline` output.
- `evaluate_song(&Song) -> Timeline`: events from every track, tagged with
  their track index, merged in a stable order (start tick, then track
  index, then pitch).
- Pure and deterministic like `evaluate`; integer ticks only.

## Done when

Rust tests cover ordering ties and empty tracks; docs/data-model.md describes the new types.
