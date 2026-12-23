# QA_S03_I04: Golden vector for a mixed timeline

_Last updated: 2026-12-23T04:50:25Z_

Opened: 2026-12-17
Closed: 2026-12-23
Reason: done - golden vector passes against the S03 implementations

## Problem

Multi-track mixing must be protected byte for byte, like single-track evaluation.

## Proposal

- A fixed multi-track song with volume, pan, mute and solo in use.
- Its JSON timeline checked in under `tests/golden/` and compared byte for
  byte.

## Done when

Any change in order, timing or mix values fails the test.
