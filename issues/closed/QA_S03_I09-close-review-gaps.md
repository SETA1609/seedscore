# QA_S03_I09: Close the low-severity S03 review gaps

_Last updated: 2026-12-23T13:24:33Z_

Opened: 2026-12-23
Closed: 2026-12-23
Reason: done - data model check requires the file, tests added, data model keys and notes corrected

## Problem

The S03 review found five low-severity gaps: the data model check passes
when `docs/data-model.md` is missing (R-001), three behaviours without tests
(R-006), timeline keys in the ER diagram that cannot reference
`SONG_TRACK` (R-005), unvalidated songs that can yield pitch and velocity
above 127 without this being documented (R-003), and a wrong claim that rest
velocity is constant (R-004).

## Proposal

Require the data model document in `tools/check_docs.py`, add the missing
tests, and correct `docs/data-model.md`, `docs/theory/normal-forms.md` and
the `evaluate_song` doc comment. No engine behaviour or golden file changes.
R-002 and the nits are out of scope.

## Done when

`python3 tools/check.py` passes and the issue is closed with the plan's
changes delivered.
