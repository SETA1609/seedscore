# Serialization with serde

_Last updated: 2026-12-29T05:53:25Z_

## The idea

**Serialization** turns in-memory data into text or bytes (for example
JSON); **deserialization** turns it back. In Rust the standard library for
this is **serde**, with **serde_json** for the JSON format.

Adding `#[derive(Serialize, Deserialize)]` to a struct generates the code
for both directions. Field names become JSON keys, and fields are written in
the order they are declared, which is what makes our JSON output stable.

```rust
#[derive(Serialize, Deserialize)]
pub struct Note {
    pub pitch: Option<u8>,   // None becomes null
    pub duration_ticks: u32,
    pub velocity: u8,
}
```

## Round-trip tests

A **round trip** serializes a value and deserializes it again; the result
must equal the original. It proves that no information is lost in JSON.

## A caution

Deserialization accepts any `u8`, so JSON can contain a pitch of 200. Call
`Track::validate()` on data that came from outside.

## In the code

All types in `src/model.rs` and `TimedEvent` in `src/engine.rs`; tests
`track_survives_json_round_trip` and `timed_events_survive_json_round_trip`.

## A versioned export

A format version tells readers which fields and meanings to expect.
In `src/exports.rs`, `VersionedTimeline` holds the version, tick resolution
and references to the original track and event slices. These references
let serde read the rows without copying the whole timeline. The lifetime
`'timeline` ensures the borrowed rows remain available during serialization.
