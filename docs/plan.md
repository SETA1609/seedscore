# Plan: Mute and solo

_Last updated: 2026-12-22T12:32:48Z_

Issue: AE_S03_I03

## Problem

Arranging a song needs quick ways to silence tracks or hear one alone.

## Goal

If any track is soloed, only soloed tracks sound. Muted tracks never sound.

## Interface (`src/audibility.rs`)

Declared with the red tests; bodies are unimplemented until the
implementation commit.

- `TrackAudibility` (`Audible`, `SilencedByMute`, `SilencedBySolo`)
- `resolve_track_audibility(track_mix: &TrackMix, any_track_is_soloed: bool)
  -> TrackAudibility`
- `song_track_audibilities(song: &Song) -> Vec<TrackAudibility>`

## Design

`resolve_track_audibility` is one `match` over (mute, solo, any track
soloed) that returns a `TrackAudibility` state (AGENTS.md rule 3):

| Mute | Solo | Any track soloed | Result |
| --- | --- | --- | --- |
| yes | any | any | `SilencedByMute` |
| no | yes | any | `Audible` |
| no | no | yes | `SilencedBySolo` |
| no | no | no | `Audible` |

A track that is both muted and soloed stays silent but still counts as
soloed, so it silences the tracks that are not soloed.

`song_track_audibilities` applies this to every track, and `evaluate_song`
skips tracks that are not `Audible`. Track indices do not shift.

## Tests

`tests/mute_and_solo.rs`. `silenced_tracks_emit_no_events` needs AE_S03_I01
merged first; the others depend only on this issue.

## Out of scope

Volume and pan (AE_S03_I02).
