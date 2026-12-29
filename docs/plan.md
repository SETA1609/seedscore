# DE_S05_I02 — JSON and text exports

_Last updated: 2026-12-29T05:51:59Z_

## Problem and goal

Consumers need a stable machine-readable stream and a score they can diff line by line. Both should describe the same evaluated timeline.

## Design and verification

Add two pure formatters. Version 1 JSON includes the tick resolution,
the ordered track mixes and the events. Keep the existing unversioned
serialization unchanged. Use decimal, right-aligned fields with room for
the largest representable value in each text column.

Compare both formats with fixed files and cover empty and sparse inputs,
wide numbers, simultaneous events and deterministic ordering.

## Out of scope

Song evaluation changes, file I/O and real-time conversion.
