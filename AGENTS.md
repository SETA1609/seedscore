# AGENTS.md

_Last updated: 2026-12-23T06:06:19Z_

Rules for any contributor, human or AI agent, working in this repository.
Read this file before changing code. The rules apply to new code and to
code you touch.

## 1. Names are verbose and descriptive

- Prefer a long, clear name over a short, clever one. `current_tick` beats
  `cursor`, `expected_events_json` beats `golden`, `formatter` beats `f`.
- No single-letter names except conventional loop indices in tiny closures.
- No unexplained abbreviations. Spell out the domain word (`duration_ticks`,
  not `dur`; `velocity`, not `vel`). Established music/MIDI acronyms
  (`MIDI`, `PPQ`) are fine.
- Function names say what they do with a verb (`evaluate`, `validate`,
  `events_to_json_string`).

## 2. Repeated literals become a `const` or an `enum`

- A literal string (or magic number) used more than once must be a named
  `const`, or an `enum` variant if it belongs to a closed set of choices.
- Even a literal used once should be a `const` if its meaning is not
  obvious from context (for example `960` is `TICKS_PER_QUARTER_NOTE`).
- Test fixtures may use literal note values, but name the fixture itself.

## 3. Many branches become a state machine

- When a function grows a chain of `if` / `else if` statements (more than
  three related branches) or nested conditionals deciding "what happens next",
  model it as an explicit state machine: an `enum` of states plus a
  `match`-based transition function.
- Each state and each transition gets a descriptive name and a doc comment.

## 4. Determinism is non-negotiable

- Time is integer ticks, never floating point.
- Engine functions are pure: no I/O, no clocks, no unseeded randomness.
- Any change to evaluation output must update the golden files in
  `tests/golden/` deliberately, and the PR must say why.

## 5. Checks before every commit

```sh
python3 tools/check.py
```

It runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`, the documentation conventions check
(`tools/check_docs.py`) and the Python tool tests, and prints a summary.
CI runs the same command.

## 6. AI-assisted work: at least four commits per change

Any change made with an AI agent is split into at least four commits, in
this order, so a reviewer can follow the reasoning step by step:

1. **Plan and problem.** Write `docs/plan.md` stating the issue ID, the
   problem, the goal, the intended design and what is out of scope.
   No code changes. See "One plan per branch" below.
2. **Tests and API/interface (red).** Add or update tests and the public
   types and function signatures they need. Bodies may be stubs. The new
   tests must fail (red) at this commit; say which ones in the message.
3. **Implementation.** Make the tests pass. Keep this commit to
   implementation code only.
4. **Docs and green run.** Update `docs/`, `README.md` and doc comments,
   then run the checks in section 5. All must pass (green); note the result
   in the commit message.

More commits are fine (for example several implementation steps); fewer are
not.

### One plan per branch

- A branch has exactly one plan, always at `docs/plan.md`. There is no
  plan archive; the issue files and commit history keep the record.
- In the last commit before merging, either delete `docs/plan.md`, or leave
  it for the next branch to overwrite. Never keep two plans side by side.

## 7. Commit messages and AI attribution

- Start every commit subject with the issue ID it works on, then a colon:
  `DE_S05_I01: Write MIDI header chunk`. Several IDs are separated by
  commas: `SE_S03_I01, QA_S03_I02: ...`.
- Do **not** use `Co-Authored-By:` trailers for AI agents.
- When an AI agent helped with a commit, add a trailer naming it:

  ```
  Supported-by: <ai-agent>
  ```

  for example `Supported-by: Claude Opus 5.5 <noreply@anthropic.com>`.

## 8. Documentation

- Design notes live in `docs/`. Update the relevant page when behaviour or
  the data model changes.
- Every public item has a doc comment.
- **Comments:** explain behaviour in doc comments (`///`, docstrings) and in
  `docs/`, never in inline comments (`//`, `#`) inside bodies. Put the
  reason, the edge case or the worked arithmetic in the item's doc comment,
  or in the `docs/` page that describes the behaviour. Only shebang lines
  and tool directives may stay as plain comments.
- **Timestamps:** every Markdown file starts with its `# Title`, then a
  blank line, then `_Last updated: YYYY-MM-DDTHH:MM:SSZ_`: an ISO 8601
  date and time **in UTC**, with the `Z` suffix (for example
  `_Last updated: 2026-12-17T13:25:00Z_`). Never use local time. Update it
  whenever you change the file's content, so readers can spot a stale
  page. Run `python3 tools/timestamp.py FILE.md ...` to set it, or
  `python3 tools/timestamp.py` to print the current value.
- **Theory:** when the code introduces a concept or pattern a junior
  contributor may not know (a state machine, a data structure, a protocol,
  a library idiom), add or update a short explainer in `docs/theory/`: what
  it is, why we use it, where it is in the code.

## 9. Issues

Issues are tracked as Markdown files in `issues/`, not only in GitHub.

- New work must serve `docs/vision.md` and follow `docs/mission.md`. If
  it does not fit, discuss it with the Product Owner (PO) before filing it.
- Work is organised as **roadmap → stories → issues** (see
  `docs/theory/roadmap-stories-issues.md`):
  - `docs/roadmap.md` states the project goal and orders the stories;
  - each story is `stories/SNN-short-title.md` with a goal and its issues;
  - each issue is one file in `issues/open/` or `issues/closed/`.
- **Issue IDs** are `ROLE_SNN_INN`, for example `DE_S01_I01`:
  - `ROLE` is the owning role code from `docs/roles.md` (PO, AR, SE, DE,
    AE, QA, DO, TW, UX, AI). Add a row there to introduce a new role;
  - `SNN` is the story number, `INN` the issue number within that story
    (the next free number, whatever the role).
- Issue files are named `ROLE_SNN_INN-short-title.md` (lowercase slug),
  and the story file lists the issue ID.
- **The folder is the status.** A file in `issues/open/` is open; a file
  in `issues/closed/` is closed. Issue files have no `Status:` line.
- When an issue is **done**, **deferred** or **no longer planned**,
  `git mv` it to `issues/closed/`, add `Closed:` and a `Reason:` line whose
  first word is `done`, `deferred` or `not-doing` (for example
  `Reason: done - delivered in PR 7`), and update its timestamp. Close it
  in the same PR that finishes the work.
- A deferred issue that becomes active again moves back to `issues/open/`.

Template:

```markdown
# ROLE_SNN_INN: Short title

_Last updated: YYYY-MM-DDTHH:MM:SSZ_

Opened: YYYY-MM-DD
Closed: YYYY-MM-DD                          (closed issues only)
Reason: done|deferred|not-doing - why       (closed issues only)

## Problem

## Proposal
```

`tools/check_docs.py` enforces the timestamp rule, the issue
ID scheme, the folder-is-the-status rule, stories on the roadmap and the
single-plan rule.

## 10. CI and DevOps tooling is Python

- Every CI, DevOps and repository-maintenance tool (checks, scripts,
  automation, release helpers) is written in **Python 3**, standard library
  only unless a dependency is agreed, and lives in `tools/`.
- Not shell scripts, not Rust. CI configuration files (such as a GitHub
  Actions workflow) only install toolchains and call a Python tool; the
  logic stays in Python.
- Rust is for the library and its tests in `tests/`.
- Each tool has a module docstring with usage, follows rules 1 to 3 (names,
  constants and enums, state machines), and has `unittest` tests in
  `tools/tests/`.
- See `docs/tooling.md` for the current tools.
