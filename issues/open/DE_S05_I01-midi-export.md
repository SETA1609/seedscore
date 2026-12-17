# DE_S05_I01: Export events as a Standard MIDI File

_Last updated: 2026-12-17T13:23:23Z_

Status: open
Opened: 2026-12-17

## Problem

Timed events can only be exported as JSON; users want to open results in a
DAW.

## Proposal

- Write a type 1 Standard MIDI File using `TICKS_PER_QUARTER_NOTE` as the
  division, one MIDI track per engine track.
- Golden test on the exported bytes.
