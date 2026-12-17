use seedscore::{evaluate, events_to_json_string, Note, Pattern, TimedEvent, Track, PPQ};

const GOLDEN: &str = include_str!("golden/basic_track.json");

/// A fixed track covering notes, a rest, varied durations and velocities.
fn golden_track() -> Track {
    Track {
        name: "lead".to_string(),
        pattern: Pattern {
            notes: vec![
                Note::new(60, PPQ, 100),     // C4, quarter
                Note::new(64, PPQ / 2, 90),  // E4, eighth
                Note::rest(PPQ / 2),         // eighth rest
                Note::new(67, PPQ * 2, 110), // G4, half
                Note::new(72, PPQ / 4, 64),  // C5, sixteenth
                Note::rest(PPQ),             // quarter rest
                Note::new(48, PPQ * 4, 127), // C3, whole
            ],
        },
    }
}

#[test]
fn golden_vector_matches_byte_for_byte() {
    let out = events_to_json_string(&evaluate(&golden_track()));
    assert_eq!(
        out,
        GOLDEN.trim_end(),
        "evaluate output drifted from golden file"
    );
}

#[test]
fn evaluate_is_deterministic() {
    let track = golden_track();
    assert_eq!(evaluate(&track), evaluate(&track));
}

#[test]
fn rests_advance_time_without_events() {
    let events = evaluate(&golden_track());
    assert_eq!(events.len(), 5);
    // G4 starts after quarter + eighth + eighth rest = 2 quarters.
    assert_eq!(events[2].start_tick, u64::from(PPQ * 2));
}

#[test]
fn track_json_round_trip() {
    let track = golden_track();
    let json = serde_json::to_string(&track).unwrap();
    let back: Track = serde_json::from_str(&json).unwrap();
    assert_eq!(track, back);
    assert_eq!(evaluate(&track), evaluate(&back));
}

#[test]
fn events_json_round_trip() {
    let events = evaluate(&golden_track());
    let back: Vec<TimedEvent> = serde_json::from_str(&events_to_json_string(&events)).unwrap();
    assert_eq!(events, back);
}

#[test]
fn validate_rejects_out_of_range_values() {
    let mut track = golden_track();
    assert!(track.validate().is_ok());
    track.pattern.notes[1].velocity = 128;
    assert!(track.validate().is_err());
    track.pattern.notes[1].velocity = 90;
    track.pattern.notes[0].pitch = Some(200);
    assert!(track.validate().is_err());
}
