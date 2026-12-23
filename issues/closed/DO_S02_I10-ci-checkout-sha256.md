# DO_S02_I10: CI checkout fails on this SHA-256 repository

_Last updated: 2026-12-23T04:43:11Z_

Opened: 2026-12-23
Closed: 2026-12-23
Reason: done - GIT_DEFAULT_HASH: sha256 set in ci.yml and required by tools/check_ci_workflow.py

## Problem

Every run of the CI workflow fails in `actions/checkout@v4` with
`fatal: couldn't find remote ref <64 hex digits>`. This repository uses
SHA-256 object ids, and the action initialises a SHA-1 repository, so the
fetch cannot match the commit. It is an open upstream bug
(actions/checkout#1843).

## Proposal

Set `GIT_DEFAULT_HASH: sha256` in the job environment so the action's
`git init` creates a SHA-256 repository. Teach `tools/check_ci_workflow.py`
to require it, so the fix cannot be removed unnoticed.

## Done when

The `checks` job passes its checkout step on a pull request.
