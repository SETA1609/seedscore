# DO_S02_I07: Run the checks in GitHub Actions

_Last updated: 2026-12-17T13:29:50Z_

Opened: 2026-12-17

## Problem

Checks only run when a contributor remembers to run them locally. The PR
has no CI beyond a secrets scan.

## Proposal

Add a GitHub Actions workflow that sets up Rust (from
`rust-toolchain.toml`) and Python 3, then runs `python3 tools/check.py`.
All logic stays in the Python tool; the workflow file only calls it.
