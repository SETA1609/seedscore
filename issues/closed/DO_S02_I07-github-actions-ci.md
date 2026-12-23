# DO_S02_I07: Run the checks in GitHub Actions

_Last updated: 2026-12-23T03:59:03Z_

Opened: 2026-12-17
Closed: 2026-12-23
Reason: done - workflow added in .github/workflows/ci.yml, guarded by tools/check_ci_workflow.py

## Problem

Checks only run when a contributor remembers to run them locally. Pull
requests have no CI beyond a secrets scan.

## Proposal

Add a GitHub Actions workflow that sets up Rust (from
`rust-toolchain.toml`) and Python 3, then runs `python3 tools/check.py`.
All logic stays in the Python tool; the workflow file only calls it.

## Done when

Every pull request shows a passing or failing check from the workflow.
