# S10: Instruments and sound design

_Last updated: 2026-12-29T06:07:27Z_

Status: planned

## Goal

A composer can play the same pattern on piano or violin by changing the
instrument assigned to the track. A game or MIDI player can tell which
sound was requested without guessing from the track name.

## Issues

- [AR_S10_I01](../issues/open/AR_S10_I01-track-instruments.md) — Assign instruments to tracks
- [AE_S10_I02](../issues/open/AE_S10_I02-general-midi-and-percussion.md) — Map General MIDI programs and percussion channels
- [DE_S10_I03](../issues/open/DE_S10_I03-instrument-banks.md) — Load instrument banks from versioned data packs
- [DE_S10_I04](../issues/open/DE_S10_I04-midi-bank-and-program.md) — Export MIDI Bank Select and Program Change
- [AE_S10_I05](../issues/open/AE_S10_I05-synthesizer-and-sampler-definitions.md) — Describe synthesizer and sampler instruments
- [AE_S10_I06](../issues/open/AE_S10_I06-envelopes-and-parameters.md) — Define ADSR envelopes and instrument parameters
- [QA_S10_I07](../issues/open/QA_S10_I07-instrument-golden-vectors.md) — Verify deterministic instrument output with golden files

## Delivery order

Start with track assignment. General MIDI mapping and pack support can
then proceed independently. Use both for MIDI export. Build synthesizer
and sampler definitions on the same assignment model and add envelopes
to those definitions. Add golden cases as each feature lands.

## Acceptance tests

| Given | When | Expected result |
| --- | --- | --- |
| A song without instrument assignments | Export it through the S05 exporters | Existing golden files still match byte for byte. |
| Two tracks using the same pattern | Assign piano and violin, then swap them | The requested sounds swap. Pitch, velocity, timing and mix stay unchanged. |
| A melodic track and a drum kit | Export the song twice | Both MIDI files match. The kit uses the percussion channel and the melodic track retains its own settings. |
| An inline instrument and the same definition in a pinned pack | Load equivalent JSON and YAML songs | Both resolve to the same instrument and produce identical symbolic output. |
| A sample reference and an envelope | Validate on a machine without audio hardware or sample files | Valid metadata loads offline. Bad parameter values identify the field that failed. |

## Scope

S10 describes the intended sound as data. It preserves the existing
[track templates in data packs](../docs/data-packs.md) and builds on
[S05 export formats](../docs/exporters.md). [S09](S09-audio-rendering.md)
handles sample decoding, synthesis and offline audio rendering.
