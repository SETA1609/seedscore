# Issues

_Last updated: 2026-12-17T13:23:33Z_

Our issues live in this repository as Markdown files, one per issue.

- `open/`: work that is planned or in progress. `Status: open`.
- `closed/`: work that is finished or no longer planned. The status is one
  of `done`, `deferred` or `not-doing`, with a `Closed:` date and a
  `Reason:` line.

To close an issue, `git mv` it from `open/` to `closed/`, change its
status, add `Closed:` and `Reason:`, and update its `_Last updated:_` line (UTC, see AGENTS.md section 8).
A deferred issue that becomes active again moves back to `open/`.

File names are `ROLE_SNN_INN-short-title.md`, for example
`DE_S05_I01-midi-export.md`: owning role (see `docs/roles.md`), story
(see `stories/`) and issue number within the story. The template is in
AGENTS.md section 9. `tests/documentation_conventions.rs` checks these
rules.
