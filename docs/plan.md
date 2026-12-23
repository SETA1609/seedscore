# Plan: Vendor crates for offline builds

_Last updated: 2026-12-23T03:59:15Z_

Issue: DO_S02_I08

## Problem

The guideline desktop has no internet, so `cargo` cannot download
dependencies there.

## Goal

`cargo build --offline` and `tools/check.py` pass with the network
disabled. This branch delivers the Python guard; the vendored sources
need a machine with Rust (see "Out of scope").

## Design

- `tools/check_vendor.py`: stdlib-only tool that reads `Cargo.lock` and the
  `vendor/` directory and reports problems: no `vendor/` directory, a
  locked registry package with no vendored copy, a vendored copy whose
  `.cargo-checksum.json` `package` value differs from the `Cargo.lock`
  checksum, and vendored directories that `Cargo.lock` does not list.
  Both `vendor/<name>` and `vendor/<name>-<version>` layouts are accepted
  (`cargo vendor` uses the second when several versions exist).
- Unit tests in `tools/tests/` build fake lock files and vendor trees in
  temporary directories.
- `docs/tooling.md` lists the tool.

## Out of scope (needs a machine with Rust and network)

- Running `cargo vendor` and committing `vendor/`.
- `.cargo/config.toml` that points cargo at `vendor/`: adding it before
  `vendor/` exists would break every build.
- Adding the tool to `tools/check.py`: it fails until `vendor/` exists.
- Closing DO_S02_I08: stays open until those three steps are done.
