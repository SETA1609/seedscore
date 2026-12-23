# Plan: Behaviour in doc comments and docs, not inline comments

_Last updated: 2026-12-23T06:06:19Z_

Issue: TW_S03_I08

## Problem

Inline comments inside function bodies explain behaviour that belongs in
doc comments and in `docs/`. There is no written rule against it.

## Goal

One rule in AGENTS.md, and code that follows it.

## Design

- AGENTS.md section 8: behaviour is explained in doc comments (`///`,
  docstrings) and in `docs/`; no inline comments (`//`, `#`), except shebang
  lines and tool directives.
- Remove the inline comments in `src/` (3 files), `tools/` (2 files) and
  `tests/` (4 files). Each fact moves into the doc comment of its item; a
  test's worked arithmetic goes into the test's doc comment.
- Comments only: no logic, tests or golden files change, so there is no red
  test commit. The rule commit stands in for the interface step.

## Out of scope

A tool that rejects inline comments (can be filed later).
