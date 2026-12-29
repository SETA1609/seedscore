//! AE_S03_I07: effective_mix never reports a volume above MAX_VOLUME.

use seedscore::{
    effective_mix, evaluate_song, MixBus, Note, Pattern, Song, SongTrack, Track, TrackMix, MAX_PAN,
    MAX_VOLUME, MIN_PAN,
};

const MIDI_C4: u8 = 60;
const TEST_VELOCITY: u8 = 100;
const QUARTER_NOTE_TICKS: u32 = 960;
const LARGEST_VOLUME_VALUE: u8 = u8::MAX;
const LARGEST_PAN_VALUE: i8 = i8::MAX;
const SMALLEST_PAN_VALUE: i8 = i8::MIN;
const MID_TRACK_VOLUME: u8 = 100;
const ROUNDED_DOWN_MID_VOLUME: u8 = 78;

fn track_mix(volume: u8, pan: i8) -> TrackMix {
    TrackMix {
        volume,
        pan,
        ..TrackMix::default()
    }
}

fn mix_bus(volume: u8, pan: i8) -> MixBus {
    MixBus { volume, pan }
}

#[test]
fn two_largest_volumes_are_limited_not_wrapped() {
    let effective = effective_mix(
        &track_mix(LARGEST_VOLUME_VALUE, 0),
        &mix_bus(LARGEST_VOLUME_VALUE, 0),
    );
    assert_eq!(effective.volume, MAX_VOLUME);
}

#[test]
fn track_volume_above_maximum_with_a_full_bus_is_limited() {
    let effective = effective_mix(&track_mix(200, 0), &mix_bus(MAX_VOLUME, 0));
    assert_eq!(effective.volume, MAX_VOLUME);
}

/// 128 * 128 / 127 = 129, which is limited to the maximum.
#[test]
fn a_product_just_above_the_maximum_is_limited() {
    let effective = effective_mix(&track_mix(128, 0), &mix_bus(128, 0));
    assert_eq!(effective.volume, MAX_VOLUME);
}

#[test]
fn silent_track_stays_silent_whatever_the_bus() {
    let effective = effective_mix(&track_mix(0, 0), &mix_bus(LARGEST_VOLUME_VALUE, 0));
    assert_eq!(effective.volume, 0);
}

#[test]
fn valid_volumes_still_round_down() {
    let effective = effective_mix(
        &track_mix(MID_TRACK_VOLUME, 0),
        &mix_bus(MID_TRACK_VOLUME, 0),
    );
    assert_eq!(effective.volume, ROUNDED_DOWN_MID_VOLUME);
}

#[test]
fn pans_stay_limited_at_both_extremes() {
    let far_right = effective_mix(
        &track_mix(MAX_VOLUME, LARGEST_PAN_VALUE),
        &mix_bus(MAX_VOLUME, LARGEST_PAN_VALUE),
    );
    let far_left = effective_mix(
        &track_mix(MAX_VOLUME, SMALLEST_PAN_VALUE),
        &mix_bus(MAX_VOLUME, SMALLEST_PAN_VALUE),
    );
    assert_eq!(far_right.pan, MAX_PAN);
    assert_eq!(far_left.pan, MIN_PAN);
}

#[test]
fn timeline_tracks_of_an_out_of_range_song_are_not_silent() {
    let song = Song {
        cues: Vec::new(),
        name: "too loud".to_string(),
        tracks: vec![SongTrack {
            track: Track {
                name: "lead".to_string(),
                pattern: Pattern {
                    notes: vec![Note::new(MIDI_C4, QUARTER_NOTE_TICKS, TEST_VELOCITY)],
                },
            },
            mix: track_mix(LARGEST_VOLUME_VALUE, 0),
        }],
        mix_bus: mix_bus(LARGEST_VOLUME_VALUE, 0),
    };
    let timeline = evaluate_song(&song);
    assert_eq!(timeline.events.len(), 1);
    assert_eq!(timeline.tracks[0].volume, MAX_VOLUME);
}
