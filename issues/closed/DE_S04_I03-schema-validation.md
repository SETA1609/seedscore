# DE_S04_I03: Schema validation for data files

_Last updated: 2026-12-24T02:57:41Z_

Opened: 2026-12-17
Closed: 2026-12-24
Reason: done - both loaders and CI report invalid field paths

## Problem

Agents and humans need precise feedback when a data file is wrong.

## Proposal

- Publish a JSON Schema for the song format.
- Validate on load: unknown fields, missing fields and out-of-range values
  are reported with their path.
- Python tool to validate files in CI (AGENTS.md section 10).

## Done when

Invalid example files produce the expected error messages in tests.
