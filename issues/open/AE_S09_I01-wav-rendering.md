# AE_S09_I01: Offline WAV rendering

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

Symbolic output is not audible without an external synthesizer.

## Proposal

- Offline renderer from the mixed timeline to WAV with simple built-in
  instruments.
- Deterministic: fixed sample rate, specified arithmetic, golden checks on
  output hashes.
- Not part of the symbolic guideline test suite (no sound hardware there).

## Done when

A fixed song renders to a WAV whose hash matches a golden value.
