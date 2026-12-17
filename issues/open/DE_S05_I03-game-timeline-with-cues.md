# DE_S05_I03: Game timeline with cues

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

Games need named markers to sync gameplay with music.

## Proposal

- Add `Cue { name, tick }` to the song model.
- Export a game-ready timeline: cues and events, with ticks and, given a
  tempo, milliseconds computed with integer arithmetic.

## Done when

A song with cues exports to a golden game timeline.
