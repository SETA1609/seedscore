# TW_S02_I04: Use UTC timestamps on docs

_Last updated: 2026-12-17T13:23:23Z_

Status: done
Opened: 2026-12-17
Closed: 2026-12-17
Reason: Delivered in PR 1 (UTC timestamps on all docs, enforced by the conventions test).

## Problem

Doc timestamps are dates without a time zone or time of day.

## Proposal

Use ISO 8601 UTC values with a `Z` suffix, enforced by the conventions test.
See `docs/plan.md`.
