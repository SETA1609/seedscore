use seedscore::{
    evaluate, events_to_json_string, MidiField, Note, Pattern, TimedEvent, Track,
    TICKS_PER_QUARTER_NOTE,
};

/// Expected `evaluate` output for [`build_golden_track`], checked in as JSON.
const EXPECTED_GOLDEN_EVENTS_JSON: &str = include_str!("golden/basic_track.json");

const GOLDEN_TRACK_NAME: &str = "lead";
const QUARTER_NOTE: u32 = TICKS_PER_QUARTER_NOTE;
const EIGHTH_NOTE: u32 = TICKS_PER_QUARTER_NOTE / 2;
const SIXTEENTH_NOTE: u32 = TICKS_PER_QUARTER_NOTE / 4;
const HALF_NOTE: u32 = TICKS_PER_QUARTER_NOTE * 2;
const WHOLE_NOTE: u32 = TICKS_PER_QUARTER_NOTE * 4;

const MIDI_C3: u8 = 48;
const MIDI_C4: u8 = 60;
const MIDI_E4: u8 = 64;
const MIDI_G4: u8 = 67;
const MIDI_C5: u8 = 72;

const OUT_OF_RANGE_MIDI_VALUE: u8 = 128;

/// A fixed track covering notes, rests, varied durations and velocities.
fn build_golden_track() -> Track {
    Track {
        name: GOLDEN_TRACK_NAME.to_string(),
        pattern: Pattern {
            notes: vec![
                Note::new(MIDI_C4, QUARTER_NOTE, 100),
                Note::new(MIDI_E4, EIGHTH_NOTE, 90),
                Note::rest(EIGHTH_NOTE),
                Note::new(MIDI_G4, HALF_NOTE, 110),
                Note::new(MIDI_C5, SIXTEENTH_NOTE, 64),
                Note::rest(QUARTER_NOTE),
                Note::new(MIDI_C3, WHOLE_NOTE, 127),
            ],
        },
    }
}

#[test]
fn golden_vector_matches_byte_for_byte() {
    let actual_events_json = events_to_json_string(&evaluate(&build_golden_track()));
    assert_eq!(
        actual_events_json,
        EXPECTED_GOLDEN_EVENTS_JSON.trim_end(),
        "evaluate output drifted from tests/golden/basic_track.json"
    );
}

#[test]
fn evaluate_is_deterministic() {
    let golden_track = build_golden_track();
    assert_eq!(evaluate(&golden_track), evaluate(&golden_track));
}

/// G4 starts after a quarter, an eighth and an eighth rest, which is one half note.
#[test]
fn rests_advance_time_without_emitting_events() {
    let timed_events = evaluate(&build_golden_track());
    let pitched_note_count = 5;
    assert_eq!(timed_events.len(), pitched_note_count);
    let g4_event = &timed_events[2];
    assert_eq!(g4_event.pitch, MIDI_G4);
    assert_eq!(g4_event.start_tick, u64::from(HALF_NOTE));
}

#[test]
fn track_survives_json_round_trip() {
    let original_track = build_golden_track();
    let track_json = serde_json::to_string(&original_track).unwrap();
    let deserialized_track: Track = serde_json::from_str(&track_json).unwrap();
    assert_eq!(original_track, deserialized_track);
    assert_eq!(evaluate(&original_track), evaluate(&deserialized_track));
}

#[test]
fn timed_events_survive_json_round_trip() {
    let original_events = evaluate(&build_golden_track());
    let events_json = events_to_json_string(&original_events);
    let deserialized_events: Vec<TimedEvent> = serde_json::from_str(&events_json).unwrap();
    assert_eq!(original_events, deserialized_events);
}

#[test]
fn validate_accepts_golden_track() {
    assert!(build_golden_track().validate().is_ok());
}

#[test]
fn validate_rejects_out_of_range_velocity() {
    let mut invalid_track = build_golden_track();
    invalid_track.pattern.notes[1].velocity = OUT_OF_RANGE_MIDI_VALUE;
    let validation_error = invalid_track.validate().unwrap_err();
    assert_eq!(validation_error.note_index, 1);
    assert_eq!(validation_error.field, MidiField::Velocity);
    assert_eq!(validation_error.invalid_value, OUT_OF_RANGE_MIDI_VALUE);
}

#[test]
fn validate_rejects_out_of_range_pitch() {
    let mut invalid_track = build_golden_track();
    invalid_track.pattern.notes[0].pitch = Some(OUT_OF_RANGE_MIDI_VALUE);
    let validation_error = invalid_track.validate().unwrap_err();
    assert_eq!(validation_error.note_index, 0);
    assert_eq!(validation_error.field, MidiField::Pitch);
    assert_eq!(
        validation_error.to_string(),
        "note 0: pitch 128 is outside 0..=127"
    );
}
