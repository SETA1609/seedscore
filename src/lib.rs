//! seedscore: a deterministic music engine.
//!
//! Describe a [`Track`] as data, call [`evaluate`], and get the same
//! [`TimedEvent`] list every time. See `docs/` for design notes and
//! `AGENTS.md` for contribution rules.
//!
//! Load a complete song with [`load_song_from_json`] or [`load_song_from_yaml`].
//! For versioned references, use [`load_song_from_json_with_packs`] or
//! [`load_song_from_yaml_with_packs`]. Pass the returned [`Song`] to [`evaluate_song`].
//! Use [`export_midi`] to produce Standard MIDI File bytes directly from a song.
//! Format the mixed result with [`timeline_to_json_string`] or [`timeline_to_text_score`].
//! For named cues and optional milliseconds use [`game_timeline_to_json_string`].

pub mod audibility;
pub mod engine;
pub mod mix;
pub mod model;
pub mod song;
pub mod timeline;

pub use audibility::{resolve_track_audibility, song_track_audibilities, TrackAudibility};
pub use engine::{evaluate, events_to_json_string, events_to_json_value, TimedEvent};
pub use mix::{effective_mix, EffectiveMix, InvalidMixValue, SongValidationError};
pub use model::{
    MidiField, Note, Pattern, Track, ValidationError, MIDI_MAX_VALUE, REST_VELOCITY,
    TICKS_PER_QUARTER_NOTE,
};
pub use song::{MixBus, Song, SongTrack, TrackMix, CENTER_PAN, MAX_PAN, MAX_VOLUME, MIN_PAN};
pub use timeline::{evaluate_song, Timeline, TimelineEvent, TimelineTrack};

pub mod loader;
pub use loader::{load_song_from_json, load_song_from_yaml, LoadError};

pub mod packs;
pub use packs::{
    load_pack_from_json, load_pack_from_yaml, load_song_from_json_with_packs,
    load_song_from_yaml_with_packs, DataPack,
};

pub mod midi;
pub use midi::{export_midi, MidiExportError};

pub mod exports;
pub use exports::{timeline_to_json_string, timeline_to_text_score};

pub mod game;
pub use game::game_timeline_to_json_string;
pub use song::Cue;
