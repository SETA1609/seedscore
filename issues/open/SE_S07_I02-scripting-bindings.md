# SE_S07_I02: Scripting bindings

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

Scripts should be able to create tracks, patterns and mix settings.

## Proposal

- Bind the chosen language (PO_S07_I01) to the engine: create tracks, add
  patterns, set mix, render.
- Scripts are sandboxed: no file, network or clock access.

## Done when

The same script always yields the same golden timeline.
