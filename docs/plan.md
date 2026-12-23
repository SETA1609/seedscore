# Plan: Data model with UML and ER diagrams in third normal form

_Last updated: 2026-12-23T05:39:07Z_

Issue: AR_S03_I05

## Problem

The data model is a list of fields. There are no diagrams, no entity
relationships and no statement about redundancy. The S03 review found that
the timeline repeats a track's `volume` and `pan` on every event.

## Goal

Everything stored or exchanged by the engine has one documented, diagrammed
shape in third normal form, and the docs check keeps the diagrams in place.

## Design

- `docs/data-model.md` opens with a `## Model type` section that says which
  kind of model we follow, per level: **conceptual** (entities and
  relations in plain words), **logical** (relational, third normal form,
  drawn as the ER diagram), **physical** (nested, document-style Rust
  structs serialized to JSON with serde; owned parts are embedded, and the
  JSON shape is the public contract), and **output** (a derived read
  model computed by pure functions, never edited, never stored).
- `docs/data-model.md`: Mermaid `classDiagram` of the Rust types as
  implemented; Mermaid `erDiagram` of the logical model (Song, Track, Note
  split into sounding notes and rests, SongTrack, Timeline split into
  timeline tracks and events); functional dependencies per entity; 1NF,
  2NF and 3NF argument; a table of where the code differs (timeline
  repeats the mix, `Option` pitch encodes the rest subtype).
- `docs/theory/normal-forms.md`: short explainer.
- `tools/check_docs.py`: `find_missing_data_model_sections` requires a
  `classDiagram` block, an `erDiagram` block and the headings `## Model
  type` and `## Normal forms` in `docs/data-model.md`, and `collect_violations` reports them.
- Maintainer decision: the timeline is normalized (AE_S03_I06), not kept as
  a documented exception.
- Follow-up issues opened from the review: AE_S03_I06 (normalize the
  timeline), AE_S03_I07 (`effective_mix` wraps on unvalidated volumes).
- Story S03 and the roadmap go back to in progress until they land.

## Out of scope

Changing library code or golden files (AE_S03_I06, AE_S03_I07).
