# PO_S07_I01: Choose the scripting language: Rhai or Lua

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

The REPL and scripts need an embedded language. Rhai is pure Rust, safe and simple to embed; Lua (mlua) is more familiar to humans and AI models.

## Proposal

- Compare both on: determinism, sandboxing, build with vendored crates
  and no internet, familiarity, error messages.
- Record the decision in docs/architecture.md.

## Done when

A decision is written down with its reasons. This is an open decision.
