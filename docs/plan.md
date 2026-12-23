# Plan: Normalize the timeline output to third normal form

_Last updated: 2026-12-23T05:45:32Z_

Issue: AE_S03_I06

## Problem

`TimelineEvent` repeats `volume` and `pan`, which depend only on the
event's track (`track_index` -> `volume`, `pan`). The timeline is not in
third normal form (see `docs/data-model.md`).

## Goal

`Timeline { tracks, events }` with one `TimelineTrack { track_index, volume,
pan }` per audible track and `TimelineEvent { start_tick, track_index,
duration_ticks, pitch, velocity }` that keeps only the key into it.

## Design

- `tracks` has one row per **audible** track, in track-index order, even
  when the track has no events (a consumer can still see its mix).
  Silenced tracks (mute or solo) have neither a row nor events.
- `events` keep the order start tick, track index, pitch.
- JSON field order: `tracks` first, then `events`; track rows are
  `track_index`, `volume`, `pan`; events are `start_tick`, `track_index`,
  `duration_ticks`, `pitch`, `velocity`.
- Volume and pan stay what `effective_mix` returns.
- **Golden output changes on purpose** (AGENTS.md section 4): the track mix
  moves from every event into `tracks`. `tests/golden/mixed_timeline.json`
  is rewritten from the old file by that rule only; the values are the same
  numbers.
- `docs/data-model.md`: the class diagram and the code-differs table lose
  the timeline exception.

## Tests

Existing timeline tests move to the new shape. New tests: a track row per
audible track (including an empty track), none for silenced tracks, and the
exact JSON keys of both tables.

## Out of scope

The `Note` / `SOUNDING_NOTE` encoding, data-file schemas (S04).
