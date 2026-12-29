# DE_S10_I03: Load instrument banks from versioned data packs

_Last updated: 2026-12-29T06:08:05Z_

Opened: 2026-12-29

## Problem

The existing `instruments` section of a data pack contains tracks with
patterns. Reinterpreting it as a sound bank would break published packs.

## Proposal

Add a distinct collection of named sound definitions. Reuse the S04
reference format and exact pack versions for track assignments. Document
the difference between a reusable track and a reusable sound. Include an
inline definition and its equivalent in JSON and YAML packs.

## Done when

- Two songs can select the same sound from one pinned bank while keeping
  their own patterns. Different versions resolve independently.
- Missing members, unknown versions and cycles report useful paths.
- The existing [pack fixtures](../../examples/packs/fixture.json) and
  their YAML equivalents continue to load without changes.
