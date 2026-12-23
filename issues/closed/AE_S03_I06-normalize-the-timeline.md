# AE_S03_I06: Normalize the timeline output to third normal form

_Last updated: 2026-12-23T05:46:22Z_

Opened: 2026-12-23
Closed: 2026-12-23
Reason: done - Timeline has tracks and events tables; golden file changed on purpose

## Problem

`TimelineEvent` carries `volume` and `pan`, but both depend only on
`track_index` (the track's mix combined with the mix bus), not on the
event. That is a transitive dependency, so the timeline is not in third
normal form: a track's mix is repeated on every one of its events and a
consumer cannot see the mix of a track that has no events.

## Proposal

- `Timeline { tracks: Vec<TimelineTrack>, events: Vec<TimelineEvent> }`
  where `TimelineTrack { track_index, volume, pan }` has one row per
  audible track, and `TimelineEvent { start_tick, track_index,
  duration_ticks, pitch, velocity }` keeps only the key into it.
- Update `tests/song_timeline.rs`, `tests/track_mix.rs`,
  `tests/mute_and_solo.rs` and the golden file
  `tests/golden/mixed_timeline.json`. The pull request states why the
  golden output changes (AGENTS.md section 4).
- Update `docs/data-model.md`.

## Done when

The timeline JSON has the two tables, the golden file is regenerated
deliberately and `python3 tools/check.py` passes.
