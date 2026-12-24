# DE_S04_I04 – versioned data packs

_Last updated: 2026-12-24T02:57:48Z_

## Problem and goal

DE_S04_I04 needs reusable, versioned material. Both formats must
reproduce the same golden timeline and identify a missing pack.

## Design

Accept packs explicitly from the caller. Resolve a reference by its
pack name, positive version, section and member name. A scale index or
drum key selects one pitch. Instruments provide tracks, presets provide
mixes and templates provide songs. Resolve nested references with bounded
expansion and validate the resulting song using the existing loader.
Test both formats, exact lookup, order independence, missing data,
cycles, bad selectors and invalid resolved values.

## Out of scope

File discovery, automatic upgrades, synthesis and changes to evaluation.
