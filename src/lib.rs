//! seedscore: a deterministic music engine.
//!
//! Describe a [`Track`] as data, call [`evaluate`], and get the same
//! [`TimedEvent`] list every time.

pub mod engine;
pub mod model;

pub use engine::{evaluate, events_to_json_string, events_to_json_value, TimedEvent};
pub use model::{Note, Pattern, Track, ValidationError, MIDI_MAX, PPQ};
