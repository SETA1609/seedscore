# AGENTS.md

_Last updated: 2026-12-17_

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
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 6. AI-assisted work: at least four commits per change

Any change made with an AI agent is split into at least four commits, in
this order, so a reviewer can follow the reasoning step by step:

1. **Plan and problem.** Add `docs/plans/NNNN-short-title.md` stating the
   problem, the goal, the intended design and what is out of scope.
   No code changes.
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

## 7. Commit messages and AI attribution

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
