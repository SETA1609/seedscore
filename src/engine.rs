//! Evaluation: turns a track into a flat list of timed events.
//!
//! Everything here is a pure function: no I/O, no randomness, no clocks.
//! The same input always yields the same output.

use serde::{Deserialize, Serialize};

use crate::model::Track;

/// Panic message for JSON export. `TimedEvent` holds only integers, so
/// serialization cannot fail; reaching this would be a serde bug.
const TIMED_EVENT_SERIALIZATION_INVARIANT: &str =
    "TimedEvent contains only integers and always serializes to JSON";

/// A sounding note placed on the timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedEvent {
    /// Tick at which the note starts, counted from the start of the track.
    pub start_tick: u64,
    /// How long the note sounds, in ticks.
    pub duration_ticks: u32,
    /// MIDI note number.
    pub pitch: u8,
    /// MIDI velocity.
    pub velocity: u8,
}

/// Evaluate a track into timed events.
///
/// Notes play sequentially starting at tick 0. Rests advance time but emit
/// no event. Events are returned in start order.
pub fn evaluate(track: &Track) -> Vec<TimedEvent> {
    let mut current_tick: u64 = 0;
    let mut timed_events = Vec::with_capacity(track.pattern.notes.len());
    for note in &track.pattern.notes {
        if let Some(pitch) = note.pitch {
            timed_events.push(TimedEvent {
                start_tick: current_tick,
                duration_ticks: note.duration_ticks,
                pitch,
                velocity: note.velocity,
            });
        }
        current_tick += u64::from(note.duration_ticks);
    }
    timed_events
}

/// Export events as a `serde_json::Value`.
pub fn events_to_json_value(timed_events: &[TimedEvent]) -> serde_json::Value {
    serde_json::to_value(timed_events).expect(TIMED_EVENT_SERIALIZATION_INVARIANT)
}

/// Export events as pretty-printed JSON. Field order is fixed by the struct
/// definition, so the output is stable byte for byte.
pub fn events_to_json_string(timed_events: &[TimedEvent]) -> String {
    serde_json::to_string_pretty(timed_events).expect(TIMED_EVENT_SERIALIZATION_INVARIANT)
}
