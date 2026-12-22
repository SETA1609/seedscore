# Plan: Shared types for the multi-track and mixing story

_Last updated: 2026-12-22T09:44:34Z_

Issues: AE_S03_I01, AE_S03_I02, AE_S03_I03, QA_S03_I04 (story S03)

## Problem

The four issues of S03 all need `Song`, `TrackMix` and `Timeline`. If each
issue branch declared its own version, every merge into the story branch
would conflict.

## Goal

The story branch declares the shared types and function signatures once,
with bodies that panic as unimplemented. Each issue branch starts here,
overwrites this plan with its own, adds its failing tests, and later
implements only the functions it owns.

## Shared types

- `SongTrack { track, mix }`: a `Track` plus its `TrackMix`. `Track` itself
  does not change, so single-track `evaluate` and its golden file stay as
  they are.
- `Song { name, tracks, mix_bus }`.
- `TrackMix { volume, pan, mute, solo }` and `MixBus { volume, pan }`.
  Volume is `0..=127`, pan is `-64..=63` with `0` as centre. Defaults are
  volume 127, pan 0, not muted, not soloed.
- `Timeline { events }` of `TimelineEvent { start_tick, track_index,
  duration_ticks, pitch, velocity, volume, pan }`, in that JSON order.

## Function ownership

| Function | Issue |
| --- | --- |
| `evaluate_song` | AE_S03_I01 |
| `Song::validate`, `Display` of its errors, `effective_mix` | AE_S03_I02 |
| `resolve_track_audibility`, `song_track_audibilities` | AE_S03_I03 |
| Golden file and test only, no library code | QA_S03_I04 |

AE_S03_I02 and AE_S03_I03 also wire their functions into `evaluate_song`.

## Branches and merge order

Issue branches are cut from `story/S03-multi-track-and-mixing` and merge
back into it in the order I01, I02, I03, I04. Tests that go through
`evaluate_song` on a later branch need the earlier issues merged first, so
bring the story branch into the issue branch before implementing it. The
story branch merges into `main` once all four are green.

## Out of scope

Volume and pan automation, data loading (S04) and exporters (S05).
