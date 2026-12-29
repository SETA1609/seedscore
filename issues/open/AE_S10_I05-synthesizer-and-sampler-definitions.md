# AE_S10_I05: Describe synthesizer and sampler instruments

_Last updated: 2026-12-29T06:08:05Z_

Opened: 2026-12-29

## Problem

A MIDI program alone cannot describe a custom synthesized voice or
identify the sample a future offline renderer should use.

## Proposal

Define separate data shapes for a synthesizer voice and a sampled
instrument. Include a waveform and tuning for the voice, and a stable
sample identifier and root pitch for the sampler. Specify integer units
and defaults. Allow either definition to carry an explicit MIDI mapping.
Leave file access and sound generation to S09.

## Done when

- JSON and YAML examples for both kinds load and round-trip with the
  same values, including through a versioned bank.
- Invalid waveform names, empty sample identifiers, invalid pitches and
  fields belonging to the other kind produce indexed validation errors.
- Validation requires no sample bytes, network access or audio device.
