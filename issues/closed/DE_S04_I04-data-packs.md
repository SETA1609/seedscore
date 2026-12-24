# DE_S04_I04: Data packs

_Last updated: 2026-12-24T03:04:22Z_

Opened: 2026-12-17
Closed: 2026-12-24
Reason: done - JSON and YAML packs resolve to the mixed timeline with exact version checks

## Problem

Songs should reuse shared material instead of repeating it.

## Proposal

- JSON/YAML packs for scales, instruments, drum kits, presets and song
  templates, referenced by name from song files.
- Packs are versioned; the same packs always give the same output.

## Done when

A song using a pack evaluates to a golden timeline; a missing pack gives a clear error.
