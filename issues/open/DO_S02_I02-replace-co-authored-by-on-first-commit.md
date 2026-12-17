# DO_S02_I02: Replace the Co-Authored-By trailer on the first commit

_Last updated: 2026-12-17T13:23:23Z_

Status: open
Opened: 2026-12-17

## Problem

The first commit of PR 1 ("Add deterministic engine foundation...") uses a
`Co-Authored-By:` trailer, which AGENTS.md no longer allows; later commits
use `Supported-by:`.

## Proposal

Reword that commit's message to use `Supported-by:`. This rewrites the
branch history and needs a force-push, so it waits for the maintainer's
explicit go-ahead. Alternatively close as not-doing and leave history as is.
