# Plan: UTC timestamps on docs

_Last updated: 2026-12-17T13:23:23Z_

Issue: TW_S02_I04

## Problem

Doc timestamps are plain dates (`2026-12-17`) with no time zone. A reader
cannot tell whether two pages changed on the same day in different zones,
and same-day edits cannot be ordered.

## Goal

Every Markdown timestamp is an ISO 8601 UTC date and time with a `Z`
suffix: `_Last updated: 2026-12-17T13:25:00Z_`.

## Design

- `tests/documentation_conventions.rs`: replace the date check with a UTC
  timestamp check (`YYYY-MM-DDTHH:MM:SSZ`, valid ranges, `Z` required).
- Update every Markdown file's timestamp to the UTC time of this change.
- AGENTS.md: document the format and how to get the value
  (`date -u +%Y-%m-%dT%H:%M:%SZ`).
- `Opened:` and `Closed:` lines in issues stay plain dates; they are not
  edit timestamps.

## Out of scope

Automatic timestamp updates (for example a pre-commit hook).
