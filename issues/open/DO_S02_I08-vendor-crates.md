# DO_S02_I08: Vendor crates for offline builds

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

The guideline desktop has no internet, so `cargo` cannot download dependencies there.

## Proposal

- Vendor all crates (`cargo vendor`) with a `.cargo/config.toml` that
  uses them.
- A Python tool checks that the vendor directory matches `Cargo.lock`.

## Done when

`cargo build --offline` and `tools/check.py` pass with the network disabled.
