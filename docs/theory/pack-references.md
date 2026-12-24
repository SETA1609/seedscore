# Pack references

_Last updated: 2026-12-24T03:04:22Z_

A song and the pack members it uses form a directed graph. A reference
is an edge from a document to a named value. For example, the
[fixture template](../../examples/packs/fixture.yaml) points to a preset
and to a scale in the same pack.

Two tracks may share a preset. That is different from a template
referring back to itself, which would never finish expanding.
The resolver in `src/packs.rs` limits expansion before passing a
complete document to the song loader. The evaluator sees only the
resulting song.
