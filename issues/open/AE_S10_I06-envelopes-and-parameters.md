# AE_S10_I06: Define ADSR envelopes and instrument parameters

_Last updated: 2026-12-29T06:08:05Z_

Opened: 2026-12-29

## Problem

A sound definition needs a reproducible way to describe how its level
changes as a note starts, sustains and ends. Unspecified units and defaults
make renderers interpret the same instrument differently.

## Proposal

Add an attack, decay, sustain and release (ADSR) envelope to the
definitions in AE_S10_I05. Express attack, decay and release in integer
ticks and sustain as a bounded integer level. Specify ranges and defaults
for the remaining tuning and level parameters. Describe zero-length
stages and release during attack or decay for the future S09 renderer.

## Done when

- A worked example shows the envelope at note-on and early note-off.
- Omitted defaults and explicit defaults resolve identically. Zero-length
  stages, boundary values and out-of-range values have tests.
- A release tail leaves the next note's start tick and the track mix unchanged.
