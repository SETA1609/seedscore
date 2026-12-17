//! seedscore: a deterministic music engine.
//!
//! Describe a [`Track`] as data, call [`evaluate`], and get the same
//! [`TimedEvent`] list every time. See `docs/` for design notes and
//! `AGENTS.md` for contribution rules.

pub mod engine;
pub mod model;

pub use engine::{evaluate, events_to_json_string, events_to_json_value, TimedEvent};
pub use model::{
    MidiField, Note, Pattern, Track, ValidationError, MIDI_MAX_VALUE, REST_VELOCITY,
    TICKS_PER_QUARTER_NOTE,
};
