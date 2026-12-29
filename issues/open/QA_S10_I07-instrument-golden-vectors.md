# QA_S10_I07: Verify deterministic instrument output with golden files

_Last updated: 2026-12-29T06:08:05Z_

Opened: 2026-12-29

## Problem

Changes to pack resolution, channel assignment or MIDI message ordering
can alter a song while individual note and mix tests continue to pass.

## Proposal

Build a small reference song with melodic instruments, percussion and a
silenced track. Supply equivalent JSON and YAML inputs and a pinned pack.
Check the resolved track assignments and MIDI bytes against independently
reviewed golden files. Include synthesizer, sampler and envelope metadata
in the symbolic checks.

## Done when

- Repeated exports and equivalent inputs agree byte for byte. Swapping
  instruments changes only the expected instrument metadata and messages.
- Tests cover missing references, invalid parameters, channel exhaustion
  and compatibility with the original S05 fixtures.
- `python3 tools/check.py` runs the cases offline without audio hardware.
  The change explains each new or revised golden file.
