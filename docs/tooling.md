# Tooling

_Last updated: 2026-12-24T02:57:41Z_

CI and DevOps tooling is Python 3, standard library only, in `tools/`
(AGENTS.md section 10). Rust tests cover only the library.

| Tool | What it does |
| --- | --- |
| `python3 tools/validate_song.py FILE.json ...` | Validate complete JSON songs using the local song schema. Reports file and field errors. The standard checks run it on `examples/song.json`. |
| `python3 tools/check.py` | Runs every required check: song schema, rustfmt, clippy, `cargo test`, the docs check and the tool tests. Use it before each commit; CI runs it too. |
| `python3 tools/check_docs.py` | Checks documentation conventions: UTC timestamps, issue IDs and roles, stories and roadmap, folder-is-status, one plan per branch, and that `docs/data-model.md` exists and keeps its class diagram, ER diagram, `Model type` and `Normal forms` sections. |
| `python3 tools/check_ci_workflow.py [ROOT]` | Checks that `.github/workflows/ci.yml` triggers on pull requests, checks out the repository and only calls `python3 tools/check.py` (no `cargo` run lines). Its unit tests also run the check on the real workflow. |
| `python3 tools/check_vendor.py [ROOT]` | Checks that `vendor/` matches `Cargo.lock`: every locked registry package is vendored with the same checksum, and nothing else is. Not part of `tools/check.py` yet: it fails until `vendor/` exists. |
| `python3 tools/timestamp.py [FILE.md ...]` | Prints the current UTC timestamp, or sets the `_Last updated:_` line of the given files. |

Tool tests:

```sh
python3 -m unittest discover -s tools/tests -t tools
```

## CI

`.github/workflows/ci.yml` runs on every pull request and on pushes to
`main`. It checks out the repository, installs the Rust toolchain pinned
by `rust-toolchain.toml`, sets up Python 3 and runs
`python3 tools/check.py`. All logic stays in the Python tool.

The job sets `GIT_DEFAULT_HASH: sha256` because this repository uses
SHA-256 object ids and `actions/checkout` otherwise fails with
`couldn't find remote ref` (upstream issue actions/checkout#1843).
`tools/check_ci_workflow.py` requires the setting.

## Vendored crates (DO_S02_I08, in progress)

`tools/check_vendor.py` is done. Still to do on a machine with Rust and
network: run `cargo vendor`, commit `vendor/`, add `.cargo/config.toml`
that points cargo at it, then add the tool to `tools/check.py` and close
the issue.
