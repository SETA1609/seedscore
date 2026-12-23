# Plan: Golden vector for a mixed timeline

_Last updated: 2026-12-22T09:45:54Z_

Issue: QA_S03_I04

## Problem

Multi-track mixing must be protected byte for byte, like single-track
evaluation.

## Goal

A fixed song using volume, pan, mute, solo and the mix bus is compared byte
for byte with `tests/golden/mixed_timeline.json`.

## Design

- Four tracks: soloed lead, soloed bass, a pad silenced by the solos, and
  drums that are both muted and soloed.
- The bus volume forces rounding down (100 * 100 / 127 = 78) and the bus pan
  pushes the lead past the left edge (-20 - 50, limited to -64).
- Lead and bass share start ticks, so track order is covered.
- The golden file was worked out from the rules in the S03 issues, not
  copied from engine output.
- The timeline is serialized with `serde_json::to_string_pretty` in the
  test. A public timeline exporter belongs to DE_S05_I02.

## Tests

`tests/mixed_timeline_golden.rs`. This issue adds no library code: its
tests turn green once AE_S03_I01, AE_S03_I02 and AE_S03_I03 are merged into
the story branch and that branch is merged in here.

## Out of scope

Seeded golden vectors (QA_S06_I03).
