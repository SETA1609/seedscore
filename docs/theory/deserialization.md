# Deserializing songs

_Last updated: 2026-12-24T02:49:24Z_

Deserialization turns text into typed values. In `src/loader.rs`,
Serde constructs the nested types described in the
[data model](../data-model.md). The adapter `serde_path_to_error`
tracks the fields and array indices traversed by the decoder.
This lets an editor highlight which of many notes failed to load.

A number can fit its Rust storage type and still be invalid for MIDI.
A second pass through `Song::validate` catches those values before
evaluation.
