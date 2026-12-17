# Issues

_Last updated: 2026-12-17T13:27:23Z_

Our issues live in this repository as Markdown files, one per issue.

The folder is the status; issue files have no `Status:` line.

- `open/`: work that is planned or in progress.
- `closed/`: work that is finished or no longer planned. Each has a
  `Closed:` date and a `Reason:` line starting with `done`, `deferred` or
  `not-doing`, for example `Reason: done - delivered in PR 1`.

To close an issue, `git mv` it from `open/` to `closed/`, add `Closed:` and
`Reason:`, update the link in its story, and update its `_Last updated:_` line (UTC, see AGENTS.md section 8).
A deferred issue that becomes active again moves back to `open/`.

File names are `ROLE_SNN_INN-short-title.md`, for example
`DE_S05_I01-midi-export.md`: owning role (see `docs/roles.md`), story
(see `stories/`) and issue number within the story. The template is in
AGENTS.md section 9. `tests/documentation_conventions.rs` checks these
rules.
