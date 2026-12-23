# DO_S02_I02: Replace the Co-Authored-By trailer on the first commit

_Last updated: 2026-12-23T04:03:46Z_

Opened: 2026-12-17
Closed: 2026-12-23
Reason: not-doing - rewriting main and force-pushing affects every clone; later commits already use Supported-by

## Problem

PR 1 was squash-merged, and the squash commit on `main` ("Add deterministic
engine foundation (#1)") still contains a `Co-Authored-By:` trailer from
the branch's first commit. AGENTS.md no longer allows that trailer; every
later commit uses `Supported-by:`.

## Decision

Fixing it means rewriting `main`'s history and force-pushing the default
branch, which affects every clone. The maintainer decided to leave history
as is and close this as not-doing. Every later commit uses `Supported-by:`.
