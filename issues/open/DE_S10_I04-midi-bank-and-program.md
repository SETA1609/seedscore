# DE_S10_I04: Export MIDI Bank Select and Program Change

_Last updated: 2026-12-29T06:08:05Z_

Opened: 2026-12-29

## Problem

The S05 MIDI writer sends volume, pan and notes. A receiver must guess
which sound to use because the file contains no program selection.

## Proposal

Use the channel mapping from AE_S10_I02 and the resolved assignment
from AR_S10_I01. For a selected MIDI bank, write Bank Select most
significant byte (CC0) and least significant byte (CC32) before Program
Change. Set up the channel at tick zero before the first note. Define
how a sound without a MIDI mapping is reported.

## Done when

- A byte-level fixture verifies channel, controller order, program,
  volume, pan and first note, including a note starting at tick zero.
- Program-only selections omit bank messages. Silenced tracks emit no
  setup messages. Out-of-range fields fail validation.
- An unassigned song still matches the S05 MIDI golden file.
