# DE_S05_I01 — MIDI export

_Last updated: 2026-12-29T05:46:23Z_

## Problem and goal

DAWs need a Standard MIDI File. Return deterministic format 1 bytes from a validated song so callers can save the result anywhere.

## Design and verification

Write the engine PPQ and one chunk per source track. Keep silenced slots
as end markers only. Give each audible track its own channel and emit
effective volume and pan before its notes. Encode rests in delta times
and preserve trailing silence. Use a single empty chunk for an empty song.
Report invalid songs, excess channels and unrepresentable sizes.

Check the example song against a hand-encoded binary fixture. Exercise
timing boundaries, silence, invalid inputs and repeatability.

## Out of scope

Audio rendering, file I/O, tempo maps and instrument assignment.
