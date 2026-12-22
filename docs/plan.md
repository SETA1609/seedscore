# Plan: Song and timeline types

_Last updated: 2026-12-22T09:45:53Z_

Issue: AE_S03_I01

## Problem

A song has several parts, but the engine only evaluates one `Track` at a
time.

## Goal

`evaluate_song(&Song) -> Timeline` merges the events of every track into one
list with a stable order.

## Design

- Call `evaluate` for each track and tag its events with the track index.
- Sort by start tick, then track index, then pitch. The sort is stable, so
  notes equal in all three keep their pattern order. Pitch only matters
  within one track when a zero-length note shares a tick with the next note.
- Until AE_S03_I02 lands, events carry the track's own volume and pan.
- Pure function, integer ticks only.

## Tests

`tests/song_timeline.rs`: merged order, both kinds of tie, empty song,
empty and rest-only tracks, note data kept intact, repeatability.

## Out of scope

Applying the mix bus (AE_S03_I02), mute and solo (AE_S03_I03), the golden
file (QA_S03_I04).
