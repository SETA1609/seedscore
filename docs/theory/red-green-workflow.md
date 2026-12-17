# Red-green commit workflow

_Last updated: 2026-12-17T13:23:23Z_

## The idea

**Red-green** is the core loop of test-driven development: first write a
test that fails (red), then write the code that makes it pass (green). We
extend it into a fixed sequence of commits for AI-assisted work (AGENTS.md
section 6):

1. **Plan:** write down the problem and the design in `docs/plan.md`.
2. **Tests and API (red):** add the tests and the public types or function
   signatures. The new tests fail.
3. **Implementation:** make the tests pass.
4. **Docs and green run:** update docs and confirm every check passes.

## Why

- A reviewer can read the plan before reading any code.
- A failing test at step 2 proves the test can actually detect the problem;
  a test that passes before the code exists checks nothing.
- Small, single-purpose commits are easy to review and to revert.
- AI agents can produce a lot of code quickly; this structure keeps the
  reasoning visible and the human in control.

## In this repository

See the commits of PR 1 for examples. Each commit subject starts with its
issue ID, such as `TW_S02_I03: ...`.
