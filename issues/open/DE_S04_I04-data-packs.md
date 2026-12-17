# DE_S04_I04: Data packs

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

Songs should reuse shared material instead of repeating it.

## Proposal

- JSON/YAML packs for scales, instruments, drum kits, presets and song
  templates, referenced by name from song files.
- Packs are versioned; the same packs always give the same output.

## Done when

A song using a pack evaluates to a golden timeline; a missing pack gives a clear error.
