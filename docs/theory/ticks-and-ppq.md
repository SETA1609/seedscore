# Ticks and PPQ

_Last updated: 2026-12-29T05:55:18Z_

## The idea

Music is measured in beats, not seconds. We split each quarter note into a
fixed number of small steps called **ticks**. The number of ticks per
quarter note is called **PPQ** (pulses per quarter). We use 960, stored as
`TICKS_PER_QUARTER_NOTE`.

| Note value | Ticks |
| --- | --- |
| Whole | 3840 |
| Half | 1920 |
| Quarter | 960 |
| Eighth | 480 |
| Sixteenth | 240 |
| Eighth-note triplet | 320 |

960 divides evenly by 2, 3, 4, 5, 6, 8, 10, 12, 16 and more, so common
rhythms, triplets included, land exactly on whole ticks.

## Why integers instead of seconds

Floating-point numbers (`f64`) round. Adding `0.1` ten times does not give
exactly `1.0`. Over a long song those tiny errors pile up, and the result
can differ between machines or compiler versions. Integer ticks never round,
so timing is exact and reproducible. Seconds only appear at the very end,
when tempo is applied for playback.

## In the code

`src/model.rs` (`TICKS_PER_QUARTER_NOTE`, `Note::duration_ticks`) and
`src/engine.rs` (`current_tick` in `evaluate`).

## Converting ticks for games

At a constant tempo, a minute contains `tempo_bpm × PPQ` ticks and
60,000 milliseconds. In `src/game.rs` the timestamp is the integer
quotient of `tick × 60,000` divided by `tempo_bpm × PPQ`. Widening
to `u128` before multiplying keeps the largest possible tick exact.

At 120 BPM a tick takes just over half a millisecond. Ticks 1 and 2
fall in milliseconds 0 and 1. A note between them spans one millisecond
on that clock, even though converting its length of one tick directly
would give zero. Subtracting the rounded endpoints keeps adjacent notes
and markers in sync.
