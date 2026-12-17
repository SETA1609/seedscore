# Plan 0002: Issue tracking in the repo, doc timestamps, theory docs

_Last updated: 2026-12-17_

## Problem

- Follow-up work (multi-track, seeds, MIDI export, the old commit trailer)
  lives only in conversation and in the roadmap, not as trackable items.
- Docs carry no date, so a reader cannot tell whether a page is stale.
- Junior contributors have no place to learn the concepts the code relies
  on (state machines, ticks/PPQ, determinism, golden tests, serde).

## Goal

1. An `issues/` directory with `open/` and `closed/` subfolders. One
   Markdown file per issue. An issue moves from `open/` to `closed/` when it
   is done, deferred or no longer planned, and records why.
2. Every Markdown doc carries a `_Last updated: YYYY-MM-DD_` line directly
   under its title.
3. A `docs/theory/` folder with short beginner-friendly explainers.
4. Rules for all of the above in `AGENTS.md`.

## Design

- Issue files are named `NNNN-short-title.md` and contain a
  `Status:` line. Allowed statuses: `open` (only in `open/`), and `done`,
  `deferred`, `not-doing` (only in `closed/`, with a `Reason:` line).
- A new integration test, `tests/documentation_conventions.rs`, enforces
  the timestamp line on every Markdown file (except `LICENSE`, which is not
  Markdown) and the issue status rules, so the conventions cannot drift.
  It uses only the standard library.
- Theory pages: state machines, ticks and PPQ, determinism, golden-vector
  tests, serialization with serde, MIDI basics, the red-green commit
  workflow.

## Out of scope

Engine features. Rewriting the first commit's trailer (tracked as an issue).
