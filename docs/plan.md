# Plan: CI checkout on a SHA-256 repository

_Last updated: 2026-12-23T04:42:22Z_

Issue: DO_S02_I10

## Problem

`actions/checkout` fails on every pull request: this repository uses
SHA-256 object ids and the action creates a SHA-1 repository (upstream bug
actions/checkout#1843).

## Goal

The checkout step passes, and the workflow guard keeps the fix in place.

## Design

- `.github/workflows/ci.yml`: add `env: GIT_DEFAULT_HASH: sha256` to the
  job, so the action's `git init` makes a SHA-256 repository.
- `tools/check_ci_workflow.py`: new `MISSING_SHA256_OBJECT_FORMAT`
  violation when no active line sets `GIT_DEFAULT_HASH: sha256`.
- `docs/tooling.md` explains why the variable is there.

## Out of scope

Replacing the checkout action, converting the repository to SHA-1.
