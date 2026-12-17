# SE_S06_I01: Stable seeded random number generator

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

Generation needs randomness, but output must stay identical for the same
seed on every machine and every dependency version.

## Proposal

- Implement a small, documented PRNG in the crate (no external RNG crate
  whose algorithm could change).
- An explicit `Seed` in the song data controls every generative decision.
- Add a theory page on seeded randomness.

## Done when

Known seeds produce known sequences, checked by tests.
