# DO_S02_I02: Replace the Co-Authored-By trailer on the first commit

_Last updated: 2026-12-17T13:41:34Z_

Opened: 2026-12-17

## Problem

PR 1 was squash-merged, and the squash commit on `main` ("Add deterministic
engine foundation (#1)") still contains a `Co-Authored-By:` trailer from
the branch's first commit. AGENTS.md no longer allows that trailer; every
later commit uses `Supported-by:`.

## Proposal

Fixing it means rewriting `main`'s history and force-pushing the default
branch, which affects every clone. Recommended: close as not-doing and
leave history as is. Only the maintainer can decide.
