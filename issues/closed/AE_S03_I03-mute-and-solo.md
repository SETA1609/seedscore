# AE_S03_I03: Mute and solo

_Last updated: 2026-12-23T04:50:04Z_

Opened: 2026-12-17
Closed: 2026-12-23
Reason: done - mute and solo resolved as an explicit audibility state

## Problem

Arranging a song needs quick ways to silence tracks or hear one alone.

## Proposal

- `mute` and `solo` flags on `TrackMix`.
- Rule: if any track is soloed, only soloed tracks sound; muted tracks
  never sound. Model the combinations as an explicit state (AGENTS.md
  rule 3), not nested `if`s.

## Done when

Every mute/solo combination is covered by a test; muted tracks emit no events.
