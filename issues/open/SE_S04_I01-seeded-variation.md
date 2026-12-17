# SE_S04_I01: Seeded, reproducible variation

_Last updated: 2026-12-17T13:23:23Z_

Status: open
Opened: 2026-12-17

## Problem

The engine should be able to generate variation (for example humanised
velocity or alternative notes) without losing determinism.

## Proposal

- An explicit seed in the input data, and a small, versioned pseudo-random
  generator implemented in the crate so results never change with a
  dependency update.
- Same seed and same input always give the same output; golden tests per seed.
