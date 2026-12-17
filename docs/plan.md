# Plan: CI and DevOps tooling in Python

_Last updated: 2026-12-17T13:29:50Z_

Issue: DO_S02_I06

## Problem

Repository tooling is spread across languages: the documentation
conventions check is a Rust integration test, and the timestamp is
produced with a shell `date` command. The maintainer wants all CI and
DevOps tooling in Python, with Rust reserved for the library and its tests.

## Goal

- CI and DevOps tooling lives in `tools/` and is written in Python 3,
  standard library only.
- Rust tests cover only the library (`tests/engine.rs`).

## Design

- `tools/check_docs.py`: a Python port of
  `tests/documentation_conventions.rs` (timestamps, issue IDs, roles,
  stories, roadmap, folder-is-status, single plan). Exits non-zero with a
  list of violations.
- `tools/timestamp.py`: prints the current UTC timestamp; with file
  arguments, rewrites their `_Last updated:_` line.
- `tools/check.py`: the one command to run before committing and in CI:
  `cargo fmt --check`, `cargo clippy`, `cargo test`, the docs check and
  the Python unit tests.
- `tools/tests/`: `unittest` tests for the tools.
- Remove `tests/documentation_conventions.rs`.
- AGENTS.md: rule that CI/DevOps tooling is Python; section 5 points at
  `python3 tools/check.py`.
- New open issue DO_S02_I07 for a GitHub Actions workflow that runs
  `tools/check.py`.

## Out of scope

Writing the CI workflow itself (DO_S02_I07).
