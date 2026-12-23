# Plan: Run the checks in GitHub Actions

_Last updated: 2026-12-23T03:59:03Z_

Issue: DO_S02_I07

## Problem

Checks only run when a contributor remembers to run them locally. Pull
requests have no CI beyond a secrets scan.

## Goal

Every pull request shows a passing or failing check from a GitHub Actions
workflow that runs `python3 tools/check.py`.

## Design

- `.github/workflows/ci.yml`: triggers on `pull_request` and pushes to
  `main`; checks out the repository, installs the Rust toolchain pinned
  by `rust-toolchain.toml`, sets up Python 3 and runs
  `python3 tools/check.py`. No other logic (AGENTS.md section 10).
- `tools/check_ci_workflow.py`: stdlib-only guard that reads the workflow
  and reports violations (missing trigger, missing checkout, missing
  `python3 tools/check.py` step, any `cargo` command in a `run:` line,
  commented-out lines do not count). Its unit tests in `tools/tests/`
  also check the real workflow file, so `tools/check.py` keeps CI honest.
- `docs/tooling.md` lists the new tool and the workflow.

## Out of scope

Release automation, caching, a build matrix, vendoring (DO_S02_I08).
