# Plan: Roles, stories and role-based issue IDs

_Last updated: 2026-12-17_

Issue: TW_S02_I03

## Problem

- Issues are numbered `NNNN` with no link to who owns them or to a larger
  goal. The roadmap is a flat list.
- Plans pile up in `docs/plans/`, one per change, and quickly go stale.

## Goal

1. **Roles.** A list of role codes (`PO` Product Owner, `DE` Data Engineer,
   and so on) in `docs/roles.md`, extendable by adding a table row.
2. **Roadmap and stories.** `docs/roadmap.md` lists stories in order; each
   story is a file `stories/SNN-short-title.md` that lists its issues.
3. **Issue IDs.** Every issue is named `ROLE_SNN_INN`, for example
   `DE_S01_I01`: owning role, story number, issue number within the story.
   Files are `issues/{open,closed}/ROLE_SNN_INN-short-title.md`.
4. **Commits.** Commit subjects start with the issue ID they work on.
5. **One plan per branch.** The plan lives at a single fixed path,
   `docs/plan.md`. It is deleted in the last commit before merge, or the
   next branch overwrites it. `docs/plans/` goes away.

## Design

- `tests/documentation_conventions.rs` gains checks: issue file names
  match the ID scheme; the role exists in `docs/roles.md`; the story file
  exists and mentions the issue ID; the title line starts with the ID; no
  two issues share a story and issue number; `docs/plans/` does not exist.
- Existing issues are renamed:

  | Old | New | Story |
  | --- | --- | --- |
  | 0001 engine foundation | SE_S01_I01 | S01 Engine foundation |
  | 0002 contributor rules | TW_S02_I01 | S02 Contributor workflow |
  | 0006 Co-Authored-By trailer | DO_S02_I02 | S02 Contributor workflow |
  | (this change) | TW_S02_I03 | S02 Contributor workflow |
  | 0003 multi-track and mixing | AE_S03_I01 | S03 Multi-track mixing |
  | 0004 seeded variation | SE_S04_I01 | S04 Seeded variation |
  | 0005 MIDI export | SE_S05_I01 | S05 Export |
  | 0008 audio rendering | AE_S05_I02 | S05 Export |
  | 0007 REPL and MCP | SE_S06_I01 | S06 Interactive interfaces |

- A theory note explains roadmap, stories and issues.

## Out of scope

Engine features. Rewriting old commit messages to add IDs (history stays).
