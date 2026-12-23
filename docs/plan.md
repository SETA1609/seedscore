# Plan: Close the S03 review gaps

_Last updated: 2026-12-23T13:23:07Z_

Issue: QA_S03_I09

## Problem

The S03 review left five low-severity findings:

- **R-001.** `tools/check_docs.py` checks `docs/data-model.md` only when the
  file exists, so deleting or renaming it makes the check pass silently.
- **R-006.** Three behaviours have no test: the tie order of equal events,
  two inputs of `resolve_track_audibility`, and a mix bus pan below the
  minimum together with the volume-before-pan report order.
- **R-005.** In the ER diagram `TIMELINE_TRACK` is keyed by `track_index`
  and `TIMELINE_EVENT` by `event_index`, so neither can reference
  `SONG_TRACK`, whose key is (`song_id`, `track_index`).
- **R-003.** `evaluate_song` limits mix values but copies pitch and velocity
  unchanged; an unvalidated song can yield values above 127. This is not
  documented.
- **R-004.** The data model says a rest has the constant velocity
  `REST_VELOCITY`. Only `Note::rest` sets it; other values are kept,
  ignored in evaluation and range-checked by `validate`.

## Goal

Each finding is closed by a test or a documentation change. No engine
behaviour changes and no golden file changes.

## Design

- R-001: add `DATA_MODEL_DOCUMENT_PATH` to `REQUIRED_DOCUMENT_PATHS`, so a
  missing file is reported once by the required-documents check. Update the
  module docstring, `docs/tooling.md` and the test fixture; add a test.
- R-006: add regression-guard tests (they pass on the current code). The
  tie test uses many events equal in start tick and pitch with distinct
  velocities and a zero-length first note, and compares whole events. It is
  checked by mutation: `sort_unstable_by_key`, and velocity or
  `duration_ticks` appended to the key.
- R-005: `TIMELINE_TRACK` PK (`song_id`, `track_index`), also the FK to
  `SONG_TRACK`; `TIMELINE_EVENT` PK (`song_id`, `event_index`) with FK
  (`song_id`, `track_index`) to `TIMELINE_TRACK`. Update functional
  dependencies, key identity, "one set per evaluation", the 2NF/3NF
  arguments and `docs/theory/normal-forms.md`. `song_id` is implicit in the
  Rust and JSON `Timeline` because one `Timeline` belongs to one song. The
  Rust structs, the class diagram and the JSON do not change.
- R-003, R-004: documentation only (`docs/data-model.md`, the doc comment of
  `evaluate_song`).

## Tests

New: a repository without `docs/data-model.md` reports the violation once
(red until the implementation commit); the R-006 tests above.

## Out of scope

R-002 (code fences in `check_docs.py`), the review nits, any engine
behaviour change and any golden file change.
