//! Game timeline with named markers and optional real-time coordinates.
use serde::Serialize;
use std::num::NonZeroU32;

use crate::{
    evaluate_song, Cue, Song, SongValidationError, TimelineEvent, TimelineTrack,
    TICKS_PER_QUARTER_NOTE,
};

/// Version number of the game timeline JSON document.
const GAME_TIMELINE_VERSION: u32 = 1;

/// Number of milliseconds in one minute, used to convert ticks at a tempo.
const MILLISECONDS_PER_MINUTE: u128 = 60_000;

/// Panic message for game timeline JSON export. The document holds only
/// integers and strings, so serialization cannot fail; reaching this would
/// be a serde bug.
const GAME_TIMELINE_SERIALIZATION_INVARIANT: &str =
    "Game timeline contains only integers and strings and always serializes to JSON";

/// Versioned game timeline document that borrows its tracks and cues.
#[derive(Serialize)]
struct GameTimeline<'timeline> {
    /// Format version of this JSON document.
    version: u32,
    /// Ticks in one quarter note, shared by all events.
    ticks_per_quarter_note: u32,
    /// Optional tempo used to compute millisecond coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    tempo_bpm: Option<u32>,
    /// Effective mix of each audible track.
    tracks: &'timeline [TimelineTrack],
    /// Evaluated events with optional millisecond coordinates.
    events: Vec<GameTimelineEvent>,
    /// Markers sorted stably by tick with optional millisecond coordinates.
    cues: Vec<GameTimelineCue<'timeline>>,
}

/// Evaluated event augmented with optional millisecond coordinates.
#[derive(Serialize)]
struct GameTimelineEvent {
    /// Tick at which the note starts.
    start_tick: u64,
    /// Position of the note's track in the song.
    track_index: usize,
    /// How long the note sounds, in ticks.
    duration_ticks: u32,
    /// MIDI note number.
    pitch: u8,
    /// MIDI velocity.
    velocity: u8,
    /// Rounded start time in milliseconds when a tempo is given.
    #[serde(skip_serializing_if = "Option::is_none")]
    start_ms: Option<u128>,
    /// Rounded start time subtracted from rounded end time in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    duration_ms: Option<u128>,
}

/// Named marker augmented with an optional millisecond coordinate.
#[derive(Serialize)]
struct GameTimelineCue<'timeline> {
    /// Label passed to the game.
    name: &'timeline str,
    /// Absolute position in engine ticks.
    tick: u64,
    /// Rounded absolute time in milliseconds when a tempo is given.
    #[serde(skip_serializing_if = "Option::is_none")]
    time_ms: Option<u128>,
}

/// Convert an absolute tick position to whole milliseconds, rounding down.
/// Use u128 arithmetic so the last u64 tick stays exact at slow tempos.
fn tick_to_milliseconds(tick: u128, tempo_bpm: NonZeroU32) -> u128 {
    let denominator = u128::from(tempo_bpm.get()) * u128::from(TICKS_PER_QUARTER_NOTE);
    tick * MILLISECONDS_PER_MINUTE / denominator
}

/// Compute optional start and duration milliseconds for one event at a tempo.
fn event_milliseconds(
    event: &TimelineEvent,
    tempo_bpm: Option<NonZeroU32>,
) -> (Option<u128>, Option<u128>) {
    let Some(tempo) = tempo_bpm else {
        return (None, None);
    };
    let start_ms = tick_to_milliseconds(u128::from(event.start_tick), tempo);
    let end_tick = u128::from(event.start_tick) + u128::from(event.duration_ticks);
    let end_ms = tick_to_milliseconds(end_tick, tempo);
    (Some(start_ms), Some(end_ms - start_ms))
}

/// Compute the optional millisecond coordinate for one cue at a tempo.
fn cue_milliseconds(tick: u64, tempo_bpm: Option<NonZeroU32>) -> Option<u128> {
    tempo_bpm.map(|tempo| tick_to_milliseconds(u128::from(tick), tempo))
}

/// Validate the song and pretty-print a version 1 game timeline, without
/// a final newline. Include the evaluated tracks and events and a separate
/// list of cues ordered by tick, keeping input order for ties.
///
/// With a constant tempo, include tempo_bpm, cue time_ms and event start_ms
/// and duration_ms. Round absolute times down, then subtract start from end
/// for durations. Use u128 arithmetic so even the last u64 tick is exact.
/// Without tempo omit every tempo and millisecond field.
pub fn game_timeline_to_json_string(
    song: &Song,
    tempo_bpm: Option<NonZeroU32>,
) -> Result<String, SongValidationError> {
    song.validate()?;
    let timeline = evaluate_song(song);
    let events = timeline
        .events
        .iter()
        .map(|event| {
            let (start_ms, duration_ms) = event_milliseconds(event, tempo_bpm);
            GameTimelineEvent {
                start_tick: event.start_tick,
                track_index: event.track_index,
                duration_ticks: event.duration_ticks,
                pitch: event.pitch,
                velocity: event.velocity,
                start_ms,
                duration_ms,
            }
        })
        .collect();
    let mut ordered_cues: Vec<&Cue> = song.cues.iter().collect();
    ordered_cues.sort_by_key(|cue| cue.tick);
    let cues = ordered_cues
        .into_iter()
        .map(|cue| GameTimelineCue {
            name: &cue.name,
            tick: cue.tick,
            time_ms: cue_milliseconds(cue.tick, tempo_bpm),
        })
        .collect();
    let game_timeline = GameTimeline {
        version: GAME_TIMELINE_VERSION,
        ticks_per_quarter_note: TICKS_PER_QUARTER_NOTE,
        tempo_bpm: tempo_bpm.map(NonZeroU32::get),
        tracks: &timeline.tracks,
        events,
        cues,
    };
    Ok(serde_json::to_string_pretty(&game_timeline).expect(GAME_TIMELINE_SERIALIZATION_INVARIANT))
}
