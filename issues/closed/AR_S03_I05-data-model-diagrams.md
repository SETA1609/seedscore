# AR_S03_I05: Data model with UML and ER diagrams in third normal form

_Last updated: 2026-12-23T05:41:45Z_

Opened: 2026-12-23
Closed: 2026-12-23
Reason: done - class and ER diagrams, model types and the 3NF review are in docs/data-model.md

## Problem

`docs/data-model.md` lists fields type by type. It has no diagrams, no
statement of which entities the engine has and how they relate, and nothing
says whether the model avoids redundancy. A review of the S03 code found
that the timeline output repeats `volume` and `pan` on every event although
both depend only on the track (AE_S03_I06).

## Proposal

- `docs/data-model.md` states which type of data model the project
  follows at each level (conceptual, logical, physical, output), gets a
  Mermaid class diagram (the Rust types as
  implemented), a Mermaid ER diagram (the logical model, in third normal
  form), the functional dependencies of every entity and a short argument
  per normal form.
- `docs/theory/normal-forms.md` explains 1NF, 2NF and 3NF for newcomers.
- `tools/check_docs.py` requires both diagrams and the normal-form section
  in `docs/data-model.md`, and the `Model type` section, so they cannot be
  dropped silently.

## Done when

`python3 tools/check.py` passes and `docs/data-model.md` shows both
diagrams and the normal-form review.
