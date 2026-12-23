# TW_S03_I08: Explain behaviour in doc comments and docs, not inline comments

_Last updated: 2026-12-23T06:06:50Z_

Opened: 2026-12-23
Closed: 2026-12-23
Reason: done - rule added to AGENTS.md; inline comments moved into doc comments

## Problem

Code written for S03 explains behaviour in inline comments (`// ...`,
`# ...`) inside function bodies: why a value is computed in a wider
integer, what each `match` arm means, why a sort is stable. The same facts
belong in the item's doc comment and in `docs/`, where they are read and
kept up to date. AGENTS.md says nothing about it.

## Proposal

- AGENTS.md section 8 gets a rule: behaviour is explained in doc comments
  and in `docs/`, never in inline comments.
- Remove the inline comments from `src/`, `tools/` and `tests/`; move
  each fact into the doc comment of its item (or the test's doc comment).
  Behaviour that `docs/data-model.md` already describes stays only there.

## Done when

No inline comment is left outside shebang lines and tool directives, and
`python3 tools/check.py` passes.
