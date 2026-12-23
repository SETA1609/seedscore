# Plan: Close the Co-Authored-By trailer issue as not-doing

_Last updated: 2026-12-23T04:03:46Z_

Issue: DO_S02_I02

## Problem

The squash commit "Add deterministic engine foundation (#1)" on `main`
still carries a `Co-Authored-By:` trailer from the branch's first commit.
AGENTS.md no longer allows that trailer for AI agents.

## Goal

Record the maintainer's decision: leave history as it is and close the
issue as `not-doing`.

## Design

- Rewriting it means rewriting `main` and force-pushing the default
  branch, which affects every clone. The cost is higher than the benefit.
- Every later commit already uses `Supported-by:`, so the rule holds going
  forward.
- Move the issue to `issues/closed/` with `Reason: not-doing - ...` and
  link it from story S02.

## Out of scope

Rewriting history, force-pushing, any code change. There is nothing to
test, so the red-test commit is replaced by the decision commit.
