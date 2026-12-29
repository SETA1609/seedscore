//! Standard MIDI File format 1 export.
use crate::audibility::{song_track_audibilities, TrackAudibility};
use crate::mix::effective_mix;
use crate::model::TICKS_PER_QUARTER_NOTE;
use crate::song::{MixBus, SongTrack, MIN_PAN};
use crate::{Song, SongValidationError};

/// Magic bytes that begin every MIDI file header chunk.
const HEADER_CHUNK_MAGIC: &[u8; 4] = b"MThd";
/// Magic bytes that begin every MIDI track chunk.
const TRACK_CHUNK_MAGIC: &[u8; 4] = b"MTrk";
/// Length in bytes of the fixed MIDI file header data.
const HEADER_CHUNK_LENGTH: u32 = 6;
/// Standard MIDI File type 1 permits several tracks at one division.
const MIDI_FILE_FORMAT: u16 = 1;
/// Highest number of track chunks a MIDI file can count in its header.
const MAX_TRACK_COUNT: u16 = u16::MAX;
/// Number of channels in the General MIDI channel space.
const MIDI_CHANNEL_COUNT: usize = 16;
/// Engine ticks per quarter note as stored in the MIDI division field.
const MIDI_DIVISION: u16 = TICKS_PER_QUARTER_NOTE as u16;
/// Four-byte big-endian length field of a track chunk.
const TRACK_LENGTH_FIELD_BYTES: usize = 4;
/// Largest track body length a four-byte chunk length can represent.
const MAX_TRACK_CHUNK_LENGTH: u32 = u32::MAX;
/// Largest delta a four-byte variable-length quantity can represent.
const MAX_VARIABLE_LENGTH_DELTA: u128 = 0x0fff_ffff;
/// Bits carried by one variable-length quantity byte.
const VARIABLE_LENGTH_GROUP_BITS: u32 = 7;
/// Mask selecting the seven value bits of a variable-length quantity byte.
const VARIABLE_LENGTH_VALUE_MASK: u8 = 0x7f;
/// Bit marking that another variable-length quantity byte follows.
const VARIABLE_LENGTH_CONTINUATION_BIT: u8 = 0x80;
/// Maximum number of bytes in a variable-length quantity.
const VARIABLE_LENGTH_MAXIMUM_BYTES: usize = 4;
/// Status nibble for a channel note-on message.
const NOTE_ON_STATUS: u8 = 0x90;
/// Status nibble for a channel note-off message.
const NOTE_OFF_STATUS: u8 = 0x80;
/// Status nibble for a channel control change message.
const CONTROL_CHANGE_STATUS: u8 = 0xb0;
/// Controller number for channel volume (CC7).
const VOLUME_CONTROLLER_NUMBER: u8 = 7;
/// Controller number for stereo pan (CC10).
const PAN_CONTROLLER_NUMBER: u8 = 10;
/// Explicit velocity of every note-off message, independent of note velocity.
const NOTE_OFF_VELOCITY: u8 = 0;
/// Immediate delta used by controller messages and silenced track endings.
const ZERO_DELTA: u128 = 0;
/// End-of-track meta event payload following its delta.
const END_OF_TRACK_META_MESSAGE: [u8; 3] = [0xff, 0x2f, 0x00];

/// A validation or file format limit prevented MIDI export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MidiExportError {
    /// An input note or mix setting is invalid.
    InvalidSong(SongValidationError),
    /// A file can hold at most 65,535 track chunks.
    TooManyTracks,
    /// Independent controller settings need one channel per audible track.
    TooManyChannels,
    /// A delta exceeds the four-byte variable-length limit.
    DeltaTooLarge,
    /// A track chunk length cannot fit in four bytes.
    TrackTooLarge,
}

impl std::fmt::Display for MidiExportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSong(validation_error) => {
                write!(formatter, "invalid song: {validation_error}")
            }
            Self::TooManyTracks => write!(
                formatter,
                "a MIDI file can hold at most {MAX_TRACK_COUNT} track chunks"
            ),
            Self::TooManyChannels => write!(
                formatter,
                "at most {MIDI_CHANNEL_COUNT} audible tracks can have independent MIDI channels"
            ),
            Self::DeltaTooLarge => write!(
                formatter,
                "delta exceeds the four-byte variable-length limit of {MAX_VARIABLE_LENGTH_DELTA}"
            ),
            Self::TrackTooLarge => write!(
                formatter,
                "track chunk length cannot fit in four bytes (maximum {MAX_TRACK_CHUNK_LENGTH})"
            ),
        }
    }
}

impl std::error::Error for MidiExportError {}

/// Validate the song and return format 1 bytes at the engine PPQ.
///
/// Each source track has a chunk. Silenced tracks contain only an immediate
/// end marker. An empty song has one such chunk. Audible tracks take channels
/// 0 through 15 in order. Send effective CC7 and CC10 at tick zero, then
/// explicit note-on and note-off pairs in pattern order, including zero
/// durations. Preserve rests up to and including the final end marker.
pub fn export_midi(song: &Song) -> Result<Vec<u8>, MidiExportError> {
    song.validate().map_err(MidiExportError::InvalidSong)?;
    let track_audibilities = song_track_audibilities(song);
    let audible_track_count = track_audibilities
        .iter()
        .filter(|audibility| **audibility == TrackAudibility::Audible)
        .count();
    if audible_track_count > MIDI_CHANNEL_COUNT {
        return Err(MidiExportError::TooManyChannels);
    }
    let track_count =
        u16::try_from(song.tracks.len().max(1)).map_err(|_| MidiExportError::TooManyTracks)?;
    let mut output = Vec::new();
    append_file_header(&mut output, track_count);
    if song.tracks.is_empty() {
        append_silenced_track_chunk(&mut output)?;
        return Ok(output);
    }
    let mut next_channel: u8 = 0;
    for (song_track, track_audibility) in song.tracks.iter().zip(track_audibilities) {
        if track_audibility == TrackAudibility::Audible {
            let channel = next_channel;
            next_channel += 1;
            let body_length_offset = append_track_chunk_header(&mut output);
            append_audible_track_body(&mut output, song_track, &song.mix_bus, channel)?;
            finish_track_chunk(&mut output, body_length_offset)?;
        } else {
            append_silenced_track_chunk(&mut output)?;
        }
    }
    Ok(output)
}

/// Append the fixed format 1 file header with the given track chunk count.
fn append_file_header(output: &mut Vec<u8>, track_count: u16) {
    output.extend_from_slice(HEADER_CHUNK_MAGIC);
    output.extend_from_slice(&HEADER_CHUNK_LENGTH.to_be_bytes());
    output.extend_from_slice(&MIDI_FILE_FORMAT.to_be_bytes());
    output.extend_from_slice(&track_count.to_be_bytes());
    output.extend_from_slice(&MIDI_DIVISION.to_be_bytes());
}

/// Append a track chunk containing only an immediate end-of-track event.
fn append_silenced_track_chunk(output: &mut Vec<u8>) -> Result<(), MidiExportError> {
    let body_length_offset = append_track_chunk_header(output);
    append_end_of_track(output, ZERO_DELTA)?;
    finish_track_chunk(output, body_length_offset)
}

/// Append the track magic and reserve its body length field.
fn append_track_chunk_header(output: &mut Vec<u8>) -> usize {
    output.extend_from_slice(TRACK_CHUNK_MAGIC);
    let body_length_offset = output.len();
    output.extend_from_slice(&[0u8; TRACK_LENGTH_FIELD_BYTES]);
    body_length_offset
}

/// Fill the reserved track body length field with the bytes written after it.
fn finish_track_chunk(output: &mut [u8], body_length_offset: usize) -> Result<(), MidiExportError> {
    let body_length = output.len() - body_length_offset - TRACK_LENGTH_FIELD_BYTES;
    let encoded_body_length =
        u32::try_from(body_length).map_err(|_| MidiExportError::TrackTooLarge)?;
    output[body_length_offset..body_length_offset + TRACK_LENGTH_FIELD_BYTES]
        .copy_from_slice(&encoded_body_length.to_be_bytes());
    Ok(())
}

/// Append one audible track's controller messages, notes and trailing silence.
///
/// Tick totals use `u128` so accumulating durations across a pattern cannot
/// wrap; each individual delta is checked against the four-byte limit when it
/// is encoded. Pan is shifted from the engine's -64..=63 range to MIDI's
/// 0..=127 range.
fn append_audible_track_body(
    output: &mut Vec<u8>,
    song_track: &SongTrack,
    mix_bus: &MixBus,
    channel: u8,
) -> Result<(), MidiExportError> {
    let effective_mix = effective_mix(&song_track.mix, mix_bus);
    append_channel_message(
        output,
        ZERO_DELTA,
        CONTROL_CHANGE_STATUS | channel,
        VOLUME_CONTROLLER_NUMBER,
        effective_mix.volume,
    )?;
    let midi_pan = (i16::from(effective_mix.pan) - i16::from(MIN_PAN)) as u8;
    append_channel_message(
        output,
        ZERO_DELTA,
        CONTROL_CHANGE_STATUS | channel,
        PAN_CONTROLLER_NUMBER,
        midi_pan,
    )?;
    let mut current_tick: u128 = 0;
    let mut last_message_tick: u128 = 0;
    for note in &song_track.track.pattern.notes {
        let duration_ticks = u128::from(note.duration_ticks);
        if let Some(pitch) = note.pitch {
            let note_start_tick = current_tick;
            let note_end_tick = note_start_tick + duration_ticks;
            append_channel_message(
                output,
                note_start_tick - last_message_tick,
                NOTE_ON_STATUS | channel,
                pitch,
                note.velocity,
            )?;
            append_channel_message(
                output,
                note_end_tick - note_start_tick,
                NOTE_OFF_STATUS | channel,
                pitch,
                NOTE_OFF_VELOCITY,
            )?;
            last_message_tick = note_end_tick;
        }
        current_tick += duration_ticks;
    }
    append_end_of_track(output, current_tick - last_message_tick)
}

/// Append a three-byte channel message preceded by its variable-length delta.
fn append_channel_message(
    output: &mut Vec<u8>,
    delta: u128,
    status: u8,
    first_data_byte: u8,
    second_data_byte: u8,
) -> Result<(), MidiExportError> {
    append_variable_length_quantity(output, delta)?;
    output.push(status);
    output.push(first_data_byte);
    output.push(second_data_byte);
    Ok(())
}

/// Append an end-of-track meta event with the given delta.
fn append_end_of_track(output: &mut Vec<u8>, delta: u128) -> Result<(), MidiExportError> {
    append_variable_length_quantity(output, delta)?;
    output.extend_from_slice(&END_OF_TRACK_META_MESSAGE);
    Ok(())
}

/// Encode a delta as a big-endian variable-length quantity of at most four bytes.
///
/// A value above [`MAX_VARIABLE_LENGTH_DELTA`] is rejected instead of being
/// truncated or wrapped. The fixed stack buffer avoids an allocation per message.
fn append_variable_length_quantity(
    output: &mut Vec<u8>,
    value: u128,
) -> Result<(), MidiExportError> {
    if value > MAX_VARIABLE_LENGTH_DELTA {
        return Err(MidiExportError::DeltaTooLarge);
    }
    let mut remaining = value as u32;
    let mut encoded_groups = [0u8; VARIABLE_LENGTH_MAXIMUM_BYTES];
    let mut group_count = 0;
    loop {
        encoded_groups[VARIABLE_LENGTH_MAXIMUM_BYTES - 1 - group_count] =
            (remaining as u8) & VARIABLE_LENGTH_VALUE_MASK;
        group_count += 1;
        remaining >>= VARIABLE_LENGTH_GROUP_BITS;
        if remaining == 0 {
            break;
        }
    }
    let first_group_index = VARIABLE_LENGTH_MAXIMUM_BYTES - group_count;
    let last_group_position = group_count - 1;
    for (group_position, encoded_group) in encoded_groups[first_group_index..].iter().enumerate() {
        let continuation_bits = if group_position < last_group_position {
            VARIABLE_LENGTH_CONTINUATION_BIT
        } else {
            0
        };
        output.push(*encoded_group | continuation_bits);
    }
    Ok(())
}
