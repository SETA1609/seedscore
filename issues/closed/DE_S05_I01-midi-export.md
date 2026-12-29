# DE_S05_I01: Export events as a Standard MIDI File

_Last updated: 2026-12-29T05:51:37Z_

Opened: 2026-12-17
Closed: 2026-12-29
Reason: done - MIDI export

## Problem

Timelines can only be exported as JSON; users want to open results in a
DAW or any MIDI tool.

## Proposal

- Write a type 1 Standard MIDI File with `TICKS_PER_QUARTER_NOTE` as the
  division, one MIDI track per engine track, volume and pan as controller
  messages.
- No audio hardware needed: the file is the output.

## Done when

The exported bytes of a fixed song match a golden `.mid` file.
