# Plan: Issue status is the folder

_Last updated: 2026-12-17T13:26:40Z_

Issue: TW_S02_I05

## Problem

Each issue file has a `Status:` line that repeats what its folder already
says (`issues/open/` or `issues/closed/`). Two sources of truth can
disagree, and moving a file is the action that should close an issue.

## Goal

The folder is the only source of truth for an issue's state:

- a file in `issues/open/` is open;
- a file in `issues/closed/` is closed.

## Design

- Remove the `Status:` line from every issue and from the template.
- Closed issues keep a `Reason:` line whose first word is the kind of
  closing, so they stay distinguishable:
  `Reason: done - delivered in PR 1`, `Reason: deferred - ...`,
  `Reason: not-doing - ...`.
- Open issues have neither `Status:` nor `Reason:`.
- Story issue lists drop the "(open)" / "(done)" notes; the link path
  shows the folder.
- `tests/documentation_conventions.rs`: replace the status-versus-folder
  check with: no issue has a `Status:` line; closed issues have a
  `Reason:` starting with done, deferred or not-doing; open issues have
  no `Reason:`.
- Stories keep their own `Status:` line; they do not move between folders.

## Out of scope

Renaming the `open` and `closed` folders.
