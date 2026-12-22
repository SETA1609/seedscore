# Plan: Shared types for the multi-track and mixing story

_Last updated: 2026-12-22T12:32:20Z_

Issues: AE_S03_I01, AE_S03_I02, AE_S03_I03, QA_S03_I04 (story S03)

## Problem

The four issues of S03 all need `Song`, `TrackMix` and `Timeline`. If each
issue branch declared its own version, every merge into the story branch
would conflict.

## Goal

The story branch declares only the data types all four issues share. Each
issue branch adds, in its red step, the interface it owns (types, function
names, parameters and return types, with unimplemented bodies) together
with the tests that use it. The implementation follows later.

## Shared types (`src/song.rs`)

- `SongTrack { track, mix }`: a `Track` plus its `TrackMix`. `Track` itself
  does not change, so single-track `evaluate` and its golden file stay as
  they are.
- `Song { name, tracks, mix_bus }`.
- `TrackMix { volume, pan, mute, solo }` and `MixBus { volume, pan }`.
  Volume is `0..=127`, pan is `-64..=63` with `0` as centre. Defaults are
  volume 127, pan 0, not muted, not soloed.

## Interface owned by each issue

| Issue | File | Interface |
| --- | --- | --- |
| AE_S03_I01 | `src/timeline.rs` | `TimelineEvent`, `Timeline`, `evaluate_song` |
| AE_S03_I02 | `src/mix.rs` | `InvalidMixValue`, `SongValidationError`, `Song::validate`, `EffectiveMix`, `effective_mix` |
| AE_S03_I03 | `src/audibility.rs` | `TrackAudibility`, `resolve_track_audibility`, `song_track_audibilities` |
| QA_S03_I04 | none | Golden file and test only |

AE_S03_I02 and AE_S03_I03 also wire their functions into `evaluate_song`.

## Branches and merge order

Issue branches merge into `story/S03-multi-track-and-mixing` in the order
I01, I02, I03, I04. The last three have tests that call `evaluate_song`, so
they contain the I01 branch. The story branch merges into `main` once all
four are green.

## Out of scope

Volume and pan automation, data loading (S04) and exporters (S05).
