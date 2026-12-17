# DO_S02_I06: Write CI and DevOps tooling in Python

_Last updated: 2026-12-17T13:31:31Z_

Opened: 2026-12-17
Closed: 2026-12-17
Reason: done - delivered in PR 1 (tools/check_docs.py, tools/timestamp.py, tools/check.py; Rust conventions test removed).

## Problem

Repository checks live in a Rust test and timestamps come from a shell
command; CI and DevOps tooling should be Python.

## Proposal

Move the tooling to `tools/` in Python. See `docs/plan.md`.
