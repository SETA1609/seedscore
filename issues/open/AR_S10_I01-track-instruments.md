# AR_S10_I01: Assign instruments to tracks

_Last updated: 2026-12-29T06:08:05Z_

Opened: 2026-12-29

## Problem

A track name and pattern describe what to play. Changing a piano part to
violin currently requires the listener to configure an external player.
The song cannot communicate that choice.

## Proposal

Give a song track an optional instrument assignment, separate from its
pattern and mix. Define how a resolved assignment follows the original
track index into symbolic output. Keep instrument data at track level.
Document the Rust types, song schema, JSON and YAML forms and the policy
for versioning exported metadata.

## Done when

- Two tracks can share a pattern and select different instruments.
- Swapping assignments leaves note content, timing, audibility and mix unchanged.
- Missing assignments preserve existing song files and S05 output. Invalid
  assignments report the track and field in both loaders.
