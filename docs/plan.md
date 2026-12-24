# DE_S04_I03 – strict song schemas

_Last updated: 2026-12-24T02:52:30Z_

## Problem and goal

DE_S04_I03 needs a machine-readable contract and precise diagnostics
for unknown, missing and out-of-range fields.

## Design

Publish the resolved Song shape as a Draft 2020-12 JSON Schema.
Require explicit null for a rest. Check both loaders against invalid
fixtures and indexed paths. Add a standard-library Python validator
for the keywords used in this schema to the normal CI check sequence.

## Out of scope

General-purpose schema evaluation, external references and pack syntax.
