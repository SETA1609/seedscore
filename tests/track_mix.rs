//! AE_S03_I02: volume and pan on tracks and on the mix bus.

use seedscore::{
    effective_mix, evaluate_song, EffectiveMix, InvalidMixValue, MidiField, MixBus, Note, Pattern,
    Song, SongTrack, SongValidationError, Track, TrackMix, ValidationError, CENTER_PAN, MAX_PAN,
    MAX_VOLUME, MIN_PAN, TICKS_PER_QUARTER_NOTE,
};

const MIDI_C4: u8 = 60;
const TEST_VELOCITY: u8 = 100;
const OUT_OF_RANGE_MIDI_VALUE: u8 = 128;
const VOLUME_ABOVE_MAXIMUM: u8 = MAX_VOLUME + 1;
const PAN_BELOW_MINIMUM: i8 = MIN_PAN - 1;
const PAN_ABOVE_MAXIMUM: i8 = MAX_PAN + 1;

fn track_mix(volume: u8, pan: i8) -> TrackMix {
    TrackMix {
        volume,
        pan,
        ..TrackMix::default()
    }
}

/// A song with one single-note track per given mix.
fn build_song(track_mixes: &[TrackMix], mix_bus: MixBus) -> Song {
    let tracks = track_mixes
        .iter()
        .map(|mix| SongTrack {
            track: Track {
                name: "part".to_string(),
                pattern: Pattern {
                    notes: vec![Note::new(MIDI_C4, TICKS_PER_QUARTER_NOTE, TEST_VELOCITY)],
                },
            },
            mix: *mix,
        })
        .collect();
    Song {
        cues: Vec::new(),
        name: "mix test".to_string(),
        tracks,
        mix_bus,
    }
}

#[test]
fn default_mix_bus_leaves_the_track_mix_unchanged() {
    for (volume, pan) in [(0, MIN_PAN), (64, CENTER_PAN), (MAX_VOLUME, MAX_PAN)] {
        assert_eq!(
            effective_mix(&track_mix(volume, pan), &MixBus::default()),
            EffectiveMix { volume, pan }
        );
    }
}

/// 100 * 100 / 127 = 78.7, 64 * 64 / 127 = 32.3 and 1 * 126 / 127 = 0.99, all rounded down.
#[test]
fn volumes_multiply_and_round_down() {
    for (track_volume, bus_volume, expected_volume) in [
        (100, 100, 78),
        (64, 64, 32),
        (1, 126, 0),
        (MAX_VOLUME, 50, 50),
        (MAX_VOLUME, 0, 0),
    ] {
        let mix_bus = MixBus {
            volume: bus_volume,
            pan: CENTER_PAN,
        };
        assert_eq!(
            effective_mix(&track_mix(track_volume, CENTER_PAN), &mix_bus).volume,
            expected_volume,
            "track volume {track_volume}, bus volume {bus_volume}"
        );
    }
}

#[test]
fn pans_add_and_stop_at_the_edges() {
    for (track_pan, bus_pan, expected_pan) in [
        (10, -30, -20),
        (-20, -50, MIN_PAN),
        (40, 40, MAX_PAN),
        (MIN_PAN, MIN_PAN, MIN_PAN),
        (MAX_PAN, MAX_PAN, MAX_PAN),
    ] {
        let mix_bus = MixBus {
            volume: MAX_VOLUME,
            pan: bus_pan,
        };
        assert_eq!(
            effective_mix(&track_mix(MAX_VOLUME, track_pan), &mix_bus).pan,
            expected_pan,
            "track pan {track_pan}, bus pan {bus_pan}"
        );
    }
}

#[test]
fn validate_accepts_values_at_both_ends_of_the_range() {
    let song = build_song(
        &[track_mix(0, MIN_PAN), track_mix(MAX_VOLUME, MAX_PAN)],
        MixBus {
            volume: 0,
            pan: MIN_PAN,
        },
    );
    assert_eq!(song.validate(), Ok(()));
}

#[test]
fn validate_rejects_out_of_range_track_mix() {
    for (invalid_mix, invalid_value) in [
        (
            track_mix(VOLUME_ABOVE_MAXIMUM, CENTER_PAN),
            InvalidMixValue::Volume(VOLUME_ABOVE_MAXIMUM),
        ),
        (
            track_mix(MAX_VOLUME, PAN_BELOW_MINIMUM),
            InvalidMixValue::Pan(PAN_BELOW_MINIMUM),
        ),
        (
            track_mix(MAX_VOLUME, PAN_ABOVE_MAXIMUM),
            InvalidMixValue::Pan(PAN_ABOVE_MAXIMUM),
        ),
    ] {
        let song = build_song(&[TrackMix::default(), invalid_mix], MixBus::default());
        assert_eq!(
            song.validate(),
            Err(SongValidationError::InvalidTrackMix {
                track_index: 1,
                invalid_value,
            })
        );
    }
}

#[test]
fn validate_rejects_out_of_range_mix_bus() {
    for (mix_bus, invalid_value) in [
        (
            MixBus {
                volume: VOLUME_ABOVE_MAXIMUM,
                pan: CENTER_PAN,
            },
            InvalidMixValue::Volume(VOLUME_ABOVE_MAXIMUM),
        ),
        (
            MixBus {
                volume: MAX_VOLUME,
                pan: PAN_ABOVE_MAXIMUM,
            },
            InvalidMixValue::Pan(PAN_ABOVE_MAXIMUM),
        ),
        (
            MixBus {
                volume: MAX_VOLUME,
                pan: PAN_BELOW_MINIMUM,
            },
            InvalidMixValue::Pan(PAN_BELOW_MINIMUM),
        ),
    ] {
        assert_eq!(
            build_song(&[TrackMix::default()], mix_bus).validate(),
            Err(SongValidationError::InvalidMixBus { invalid_value })
        );
    }
}

#[test]
fn validate_reports_the_mix_bus_volume_before_its_pan() {
    let mix_bus = MixBus {
        volume: VOLUME_ABOVE_MAXIMUM,
        pan: PAN_BELOW_MINIMUM,
    };
    assert_eq!(
        build_song(&[TrackMix::default()], mix_bus).validate(),
        Err(SongValidationError::InvalidMixBus {
            invalid_value: InvalidMixValue::Volume(VOLUME_ABOVE_MAXIMUM),
        })
    );
}

#[test]
fn validate_reports_a_note_problem_before_a_mix_problem() {
    let mut song = build_song(
        &[
            TrackMix::default(),
            track_mix(VOLUME_ABOVE_MAXIMUM, CENTER_PAN),
        ],
        MixBus::default(),
    );
    song.tracks[1].track.pattern.notes[0].pitch = Some(OUT_OF_RANGE_MIDI_VALUE);
    assert_eq!(
        song.validate(),
        Err(SongValidationError::InvalidNote {
            track_index: 1,
            note_error: ValidationError {
                note_index: 0,
                field: MidiField::Pitch,
                invalid_value: OUT_OF_RANGE_MIDI_VALUE,
            },
        })
    );
}

#[test]
fn validation_errors_name_the_place_value_and_range() {
    let note_error = SongValidationError::InvalidNote {
        track_index: 2,
        note_error: ValidationError {
            note_index: 0,
            field: MidiField::Pitch,
            invalid_value: OUT_OF_RANGE_MIDI_VALUE,
        },
    };
    let track_mix_error = SongValidationError::InvalidTrackMix {
        track_index: 1,
        invalid_value: InvalidMixValue::Volume(VOLUME_ABOVE_MAXIMUM),
    };
    let mix_bus_error = SongValidationError::InvalidMixBus {
        invalid_value: InvalidMixValue::Pan(PAN_BELOW_MINIMUM),
    };
    assert_eq!(
        note_error.to_string(),
        "track 2: note 0: pitch 128 is outside 0..=127"
    );
    assert_eq!(
        track_mix_error.to_string(),
        "track 1: volume 128 is outside 0..=127"
    );
    assert_eq!(
        mix_bus_error.to_string(),
        "mix bus: pan -65 is outside -64..=63"
    );
}

#[test]
fn timeline_tracks_carry_the_effective_mix() {
    let song = build_song(
        &[track_mix(100, -20), track_mix(MAX_VOLUME, 10)],
        MixBus {
            volume: 100,
            pan: -50,
        },
    );
    let indices_volumes_and_pans: Vec<(usize, u8, i8)> = evaluate_song(&song)
        .tracks
        .iter()
        .map(|timeline_track| {
            (
                timeline_track.track_index,
                timeline_track.volume,
                timeline_track.pan,
            )
        })
        .collect();
    assert_eq!(
        indices_volumes_and_pans,
        vec![(0, 78, MIN_PAN), (1, 100, -40)]
    );
}
