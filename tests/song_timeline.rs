//! AE_S03_I01: evaluating several tracks into one ordered timeline.

use seedscore::{
    evaluate_song, MixBus, Note, Pattern, Song, SongTrack, Timeline, TimelineEvent, Track,
    TrackMix, TICKS_PER_QUARTER_NOTE,
};

const QUARTER_NOTE: u32 = TICKS_PER_QUARTER_NOTE;
const EIGHTH_NOTE: u32 = TICKS_PER_QUARTER_NOTE / 2;
const HALF_NOTE: u32 = TICKS_PER_QUARTER_NOTE * 2;
const ZERO_LENGTH: u32 = 0;

const MIDI_C3: u8 = 48;
const MIDI_C4: u8 = 60;
const MIDI_E4: u8 = 64;
const MIDI_G4: u8 = 67;

const TEST_VELOCITY: u8 = 100;

/// Enough tied events that an unstable sort would plausibly reorder them.
const TIED_EVENTS_PER_GROUP: u8 = 30;
const TIED_GROUP_COUNT: usize = 8;
const HIGHEST_TIED_VELOCITY: u8 = 100;

fn build_song(patterns: Vec<Vec<Note>>) -> Song {
    let tracks = patterns
        .into_iter()
        .enumerate()
        .map(|(track_index, notes)| SongTrack {
            track: Track {
                name: format!("track {track_index}"),
                pattern: Pattern { notes },
            },
            mix: TrackMix::default(),
        })
        .collect();
    Song {
        name: "test song".to_string(),
        tracks,
        mix_bus: MixBus::default(),
    }
}

/// The ordering key of each event: start tick, track index, pitch.
fn ordering_keys(timeline: &Timeline) -> Vec<(u64, usize, u8)> {
    timeline
        .events
        .iter()
        .map(|event| (event.start_tick, event.track_index, event.pitch))
        .collect()
}

#[test]
fn events_from_all_tracks_are_merged_by_start_tick() {
    let song = build_song(vec![
        vec![
            Note::new(MIDI_C4, HALF_NOTE, TEST_VELOCITY),
            Note::new(MIDI_E4, QUARTER_NOTE, TEST_VELOCITY),
        ],
        vec![
            Note::rest(QUARTER_NOTE),
            Note::new(MIDI_C3, HALF_NOTE, TEST_VELOCITY),
            Note::new(MIDI_G4, QUARTER_NOTE, TEST_VELOCITY),
        ],
    ]);
    assert_eq!(
        ordering_keys(&evaluate_song(&song)),
        vec![
            (0, 0, MIDI_C4),
            (u64::from(QUARTER_NOTE), 1, MIDI_C3),
            (u64::from(HALF_NOTE), 0, MIDI_E4),
            (u64::from(HALF_NOTE + QUARTER_NOTE), 1, MIDI_G4),
        ]
    );
}

#[test]
fn same_start_tick_is_ordered_by_track_index_before_pitch() {
    // Track 0 has the higher pitch, so sorting by pitch first would fail.
    let song = build_song(vec![
        vec![Note::new(MIDI_G4, QUARTER_NOTE, TEST_VELOCITY)],
        vec![Note::new(MIDI_C3, QUARTER_NOTE, TEST_VELOCITY)],
        vec![Note::new(MIDI_C4, QUARTER_NOTE, TEST_VELOCITY)],
    ]);
    assert_eq!(
        ordering_keys(&evaluate_song(&song)),
        vec![(0, 0, MIDI_G4), (0, 1, MIDI_C3), (0, 2, MIDI_C4)]
    );
}

#[test]
fn same_start_tick_within_a_track_is_ordered_by_pitch() {
    let song = build_song(vec![vec![
        Note::new(MIDI_G4, ZERO_LENGTH, TEST_VELOCITY),
        Note::new(MIDI_C4, QUARTER_NOTE, TEST_VELOCITY),
    ]]);
    assert_eq!(
        ordering_keys(&evaluate_song(&song)),
        vec![(0, 0, MIDI_C4), (0, 0, MIDI_G4)]
    );
}

#[test]
fn events_equal_in_all_ordering_keys_keep_their_pattern_order() {
    // Track 1 repeats a group of tied notes: the same start tick, track and
    // pitch, so they differ only in duration and velocity. A note starts
    // where the previous one ends, so every tied note but the last of a group
    // has no length. Velocities fall along the pattern, so a key that also
    // sorted by velocity would reverse them. Track 0 has a note at every
    // group start; it sorts before the group but comes first in the input,
    // so the merged input is far from sorted and the tied events are spread
    // over many groups.
    let tied_velocities: Vec<u8> = (0..TIED_EVENTS_PER_GROUP)
        .map(|tied_position| HIGHEST_TIED_VELOCITY - tied_position)
        .collect();
    let mut tied_group: Vec<Note> = tied_velocities
        .iter()
        .map(|velocity| Note::new(MIDI_C4, ZERO_LENGTH, *velocity))
        .collect();
    let last_tied_position = tied_group.len() - 1;
    tied_group[last_tied_position].duration_ticks = QUARTER_NOTE;
    let tied_notes: Vec<Note> = (0..TIED_GROUP_COUNT)
        .flat_map(|_| tied_group.clone())
        .collect();
    let interleaved_notes: Vec<Note> = (0..TIED_GROUP_COUNT)
        .map(|_| Note::new(MIDI_G4, QUARTER_NOTE, TEST_VELOCITY))
        .collect();
    let song = build_song(vec![interleaved_notes, tied_notes.clone()]);

    let tied_events_in_timeline: Vec<TimelineEvent> = evaluate_song(&song)
        .events
        .into_iter()
        .filter(|event| event.track_index == 1)
        .collect();
    let mut expected_tied_events = Vec::new();
    let mut group_start_tick = 0;
    for tied_note in &tied_notes {
        expected_tied_events.push(TimelineEvent {
            start_tick: group_start_tick,
            track_index: 1,
            duration_ticks: tied_note.duration_ticks,
            pitch: MIDI_C4,
            velocity: tied_note.velocity,
        });
        group_start_tick += u64::from(tied_note.duration_ticks);
    }
    assert_eq!(tied_events_in_timeline, expected_tied_events);
}

#[test]
fn every_audible_track_gets_one_timeline_track_even_without_events() {
    let empty_track = vec![];
    let sounding_track = vec![Note::new(MIDI_C4, QUARTER_NOTE, TEST_VELOCITY)];
    let song = build_song(vec![empty_track, sounding_track]);
    let track_indices: Vec<usize> = evaluate_song(&song)
        .tracks
        .iter()
        .map(|timeline_track| timeline_track.track_index)
        .collect();
    assert_eq!(track_indices, vec![0, 1]);
}

#[test]
fn song_without_tracks_gives_an_empty_timeline() {
    assert_eq!(evaluate_song(&build_song(vec![])), Timeline::default());
}

#[test]
fn silent_tracks_add_no_events_and_keep_later_track_indices() {
    let empty_track = vec![];
    let rest_only_track = vec![Note::rest(QUARTER_NOTE)];
    let sounding_track = vec![Note::new(MIDI_C4, QUARTER_NOTE, TEST_VELOCITY)];
    let song = build_song(vec![empty_track, rest_only_track, sounding_track]);
    assert_eq!(ordering_keys(&evaluate_song(&song)), vec![(0, 2, MIDI_C4)]);
}

#[test]
fn duration_and_velocity_are_kept() {
    let quiet_velocity = 33;
    let song = build_song(vec![
        vec![Note::new(MIDI_C4, EIGHTH_NOTE, TEST_VELOCITY)],
        vec![Note::new(MIDI_C3, HALF_NOTE, quiet_velocity)],
    ]);
    let durations_and_velocities: Vec<(u32, u8)> = evaluate_song(&song)
        .events
        .iter()
        .map(|event| (event.duration_ticks, event.velocity))
        .collect();
    assert_eq!(
        durations_and_velocities,
        vec![(EIGHTH_NOTE, TEST_VELOCITY), (HALF_NOTE, quiet_velocity)]
    );
}

#[test]
fn evaluate_song_is_deterministic() {
    let song = build_song(vec![
        vec![Note::new(MIDI_C4, QUARTER_NOTE, TEST_VELOCITY)],
        vec![Note::new(MIDI_E4, QUARTER_NOTE, TEST_VELOCITY)],
    ]);
    assert_eq!(evaluate_song(&song), evaluate_song(&song));
}
