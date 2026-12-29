//! QA_S03_I04: locks the mixed timeline of a fixed song byte for byte.

use seedscore::{
    evaluate_song, MixBus, Note, Pattern, Song, SongTrack, Track, TrackMix, TICKS_PER_QUARTER_NOTE,
};

/// Expected timeline of [`build_golden_song`], checked in as JSON.
const EXPECTED_GOLDEN_TIMELINE_JSON: &str = include_str!("golden/mixed_timeline.json");

const EIGHTH_NOTE: u32 = TICKS_PER_QUARTER_NOTE / 2;
const QUARTER_NOTE: u32 = TICKS_PER_QUARTER_NOTE;
const HALF_NOTE: u32 = TICKS_PER_QUARTER_NOTE * 2;
const WHOLE_NOTE: u32 = TICKS_PER_QUARTER_NOTE * 4;

const MIDI_C2: u8 = 36;
const MIDI_G2: u8 = 43;
const MIDI_C4: u8 = 60;
const MIDI_E4: u8 = 64;
const MIDI_G4: u8 = 67;

fn build_song_track(name: &str, notes: Vec<Note>, mix: TrackMix) -> SongTrack {
    SongTrack {
        track: Track {
            name: name.to_string(),
            pattern: Pattern { notes },
        },
        mix,
    }
}

/// A fixed song using volume, pan, mute, solo and the mix bus.
fn build_golden_song() -> Song {
    Song {
        cues: Vec::new(),
        name: "golden song".to_string(),
        tracks: vec![
            build_song_track(
                "lead",
                vec![
                    Note::new(MIDI_C4, QUARTER_NOTE, 100),
                    Note::new(MIDI_E4, EIGHTH_NOTE, 90),
                    Note::rest(EIGHTH_NOTE),
                    Note::new(MIDI_G4, HALF_NOTE, 110),
                ],
                TrackMix {
                    volume: 100,
                    pan: -20,
                    mute: false,
                    solo: true,
                },
            ),
            build_song_track(
                "bass",
                vec![
                    Note::new(MIDI_C2, HALF_NOTE, 120),
                    Note::new(MIDI_G2, HALF_NOTE, 115),
                ],
                TrackMix {
                    volume: 127,
                    pan: 10,
                    mute: false,
                    solo: true,
                },
            ),
            build_song_track(
                "pad silenced by solo",
                vec![Note::new(MIDI_E4, WHOLE_NOTE, 70)],
                TrackMix::default(),
            ),
            build_song_track(
                "drums muted and soloed",
                vec![Note::new(MIDI_C2, QUARTER_NOTE, 127)],
                TrackMix {
                    volume: 127,
                    pan: 0,
                    mute: true,
                    solo: true,
                },
            ),
        ],
        mix_bus: MixBus {
            volume: 100,
            pan: -50,
        },
    }
}

fn golden_song_timeline_json() -> String {
    serde_json::to_string_pretty(&evaluate_song(&build_golden_song())).unwrap()
}

#[test]
fn mixed_timeline_matches_golden_file_byte_for_byte() {
    assert_eq!(
        golden_song_timeline_json(),
        EXPECTED_GOLDEN_TIMELINE_JSON.trim_end(),
        "evaluate_song output drifted from tests/golden/mixed_timeline.json"
    );
}

#[test]
fn mixed_timeline_json_is_identical_on_every_run() {
    assert_eq!(golden_song_timeline_json(), golden_song_timeline_json());
}
