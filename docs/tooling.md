# Tooling

_Last updated: 2026-12-17T13:31:50Z_

CI and DevOps tooling is Python 3, standard library only, in `tools/`
(AGENTS.md section 10). Rust tests cover only the library.

| Tool | What it does |
| --- | --- |
| `python3 tools/check.py` | Runs every required check: rustfmt, clippy, `cargo test`, the docs check and the tool tests. Use it before each commit; CI runs it too. |
| `python3 tools/check_docs.py` | Checks documentation conventions: UTC timestamps, issue IDs and roles, stories and roadmap, folder-is-status, one plan per branch. |
| `python3 tools/timestamp.py [FILE.md ...]` | Prints the current UTC timestamp, or sets the `_Last updated:_` line of the given files. |

Tool tests:

```sh
python3 -m unittest discover -s tools/tests -t tools
```

Planned: a GitHub Actions workflow that calls `tools/check.py`
(issue DO_S02_I07).
