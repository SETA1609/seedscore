//! AE_S03_I03: which tracks sound for every combination of mute and solo.

use seedscore::{
    evaluate_song, resolve_track_audibility, song_track_audibilities, MixBus, Note, Pattern, Song,
    SongTrack, Track, TrackAudibility, TrackMix, TICKS_PER_QUARTER_NOTE,
};

const MIDI_C4: u8 = 60;
const TEST_VELOCITY: u8 = 100;

const PLAIN: TrackFlags = TrackFlags {
    mute: false,
    solo: false,
};
const MUTED: TrackFlags = TrackFlags {
    mute: true,
    solo: false,
};
const SOLOED: TrackFlags = TrackFlags {
    mute: false,
    solo: true,
};
const MUTED_AND_SOLOED: TrackFlags = TrackFlags {
    mute: true,
    solo: true,
};

#[derive(Debug, Clone, Copy)]
struct TrackFlags {
    mute: bool,
    solo: bool,
}

impl TrackFlags {
    fn to_track_mix(self) -> TrackMix {
        TrackMix {
            mute: self.mute,
            solo: self.solo,
            ..TrackMix::default()
        }
    }
}

/// A song with one single-note track per given flags.
fn build_song(all_track_flags: &[TrackFlags]) -> Song {
    let tracks = all_track_flags
        .iter()
        .map(|track_flags| SongTrack {
            track: Track {
                name: "part".to_string(),
                pattern: Pattern {
                    notes: vec![Note::new(MIDI_C4, TICKS_PER_QUARTER_NOTE, TEST_VELOCITY)],
                },
            },
            mix: track_flags.to_track_mix(),
        })
        .collect();
    Song {
        cues: Vec::new(),
        name: "mute and solo test".to_string(),
        tracks,
        mix_bus: MixBus::default(),
    }
}

fn assert_audibility(
    track_flags: TrackFlags,
    any_track_is_soloed: bool,
    expected_audibility: TrackAudibility,
) {
    assert_eq!(
        resolve_track_audibility(&track_flags.to_track_mix(), any_track_is_soloed),
        expected_audibility,
        "{track_flags:?}, any track soloed: {any_track_is_soloed}"
    );
}

#[test]
fn plain_track_sounds_only_when_nothing_is_soloed() {
    assert_audibility(PLAIN, false, TrackAudibility::Audible);
    assert_audibility(PLAIN, true, TrackAudibility::SilencedBySolo);
}

#[test]
fn muted_track_never_sounds() {
    assert_audibility(MUTED, false, TrackAudibility::SilencedByMute);
    assert_audibility(MUTED, true, TrackAudibility::SilencedByMute);
}

#[test]
fn soloed_track_sounds() {
    assert_audibility(SOLOED, true, TrackAudibility::Audible);
}

/// Not reachable through song_track_audibilities, but the function takes
/// the flag as an argument, so both values are defined.
#[test]
fn soloed_flag_without_any_soloed_track_is_still_audible() {
    assert_audibility(SOLOED, false, TrackAudibility::Audible);
}

#[test]
fn muted_and_soloed_track_is_silenced_by_mute_whatever_the_solo_flag() {
    assert_audibility(MUTED_AND_SOLOED, false, TrackAudibility::SilencedByMute);
}

#[test]
fn mute_wins_over_solo_on_the_same_track() {
    assert_audibility(MUTED_AND_SOLOED, true, TrackAudibility::SilencedByMute);
}

#[test]
fn without_solo_every_unmuted_track_is_audible() {
    assert_eq!(
        song_track_audibilities(&build_song(&[PLAIN, MUTED, PLAIN])),
        vec![
            TrackAudibility::Audible,
            TrackAudibility::SilencedByMute,
            TrackAudibility::Audible,
        ]
    );
}

#[test]
fn several_soloed_tracks_sound_together() {
    assert_eq!(
        song_track_audibilities(&build_song(&[SOLOED, PLAIN, MUTED, SOLOED])),
        vec![
            TrackAudibility::Audible,
            TrackAudibility::SilencedBySolo,
            TrackAudibility::SilencedByMute,
            TrackAudibility::Audible,
        ]
    );
}

#[test]
fn muted_solo_still_silences_the_other_tracks() {
    assert_eq!(
        song_track_audibilities(&build_song(&[MUTED_AND_SOLOED, PLAIN])),
        vec![
            TrackAudibility::SilencedByMute,
            TrackAudibility::SilencedBySolo,
        ]
    );
}

#[test]
fn silenced_tracks_emit_no_events() {
    for (all_track_flags, expected_track_indices) in [
        (vec![PLAIN, MUTED, PLAIN], vec![0, 2]),
        (vec![PLAIN, MUTED, SOLOED], vec![2]),
        (vec![MUTED_AND_SOLOED, PLAIN], vec![]),
    ] {
        let sounding_track_indices: Vec<usize> = evaluate_song(&build_song(&all_track_flags))
            .events
            .iter()
            .map(|event| event.track_index)
            .collect();
        assert_eq!(
            sounding_track_indices, expected_track_indices,
            "{all_track_flags:?}"
        );
    }
}

#[test]
fn silenced_tracks_have_no_timeline_track() {
    for (all_track_flags, expected_track_indices) in [
        (vec![PLAIN, MUTED, PLAIN], vec![0, 2]),
        (vec![PLAIN, MUTED, SOLOED], vec![2]),
        (vec![MUTED_AND_SOLOED, PLAIN], vec![]),
    ] {
        let timeline_track_indices: Vec<usize> = evaluate_song(&build_song(&all_track_flags))
            .tracks
            .iter()
            .map(|timeline_track| timeline_track.track_index)
            .collect();
        assert_eq!(
            timeline_track_indices, expected_track_indices,
            "{all_track_flags:?}"
        );
    }
}
