# DO_S02_I06: Write CI and DevOps tooling in Python

_Last updated: 2026-12-17T13:29:50Z_

Opened: 2026-12-17

## Problem

Repository checks live in a Rust test and timestamps come from a shell
command; CI and DevOps tooling should be Python.

## Proposal

Move the tooling to `tools/` in Python. See `docs/plan.md`.
