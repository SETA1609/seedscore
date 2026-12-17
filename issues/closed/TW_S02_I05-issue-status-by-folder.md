# TW_S02_I05: Track issue status by folder only

_Last updated: 2026-12-17T13:27:07Z_

Opened: 2026-12-17
Closed: 2026-12-17
Reason: done - delivered in PR 1 (Status: lines removed; the folder is the status, enforced by the conventions test).

## Problem

Issue files repeat their state in a `Status:` line that can disagree with
their folder.

## Proposal

Make the folder the single source of truth. See `docs/plan.md`.
