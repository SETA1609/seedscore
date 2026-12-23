# Data model

_Last updated: 2026-12-23T04:50:25Z_

## Time

One quarter note is `TICKS_PER_QUARTER_NOTE` (960) ticks. An eighth note is
480, a sixteenth 240, a half note 1920, a whole note 3840.

## Note

| Field | Type | Meaning |
| --- | --- | --- |
| `pitch` | `Option<u8>` | MIDI note number 0..=127. `null` / `None` is a rest. |
| `duration_ticks` | `u32` | Length in ticks. Rests use it to advance time. |
| `velocity` | `u8` | MIDI velocity 0..=127. Ignored for rests. |

## Pattern and Track

A `Pattern` is an ordered list of notes played one after another from tick 0.
A `Track` is a `name` plus one `Pattern`.

## Validation

`Track::validate()` reports the first note whose pitch or velocity is above
`MIDI_MAX_VALUE` (127). Deserialized input should be validated before use.

## Timed events

`evaluate` emits one `TimedEvent { start_tick, duration_ticks, pitch, velocity }`
per pitched note. Rests emit nothing but move the start of the next note.

## Song and timeline

A `Song` is a `name`, an ordered list of `SongTrack { track, mix }` and a
`MixBus`. A track's position in the list is its **track index**.
`evaluate_song(&Song) -> Timeline` evaluates every track with `evaluate`,
tags each event with its track index and merges them into one list ordered
by start tick, then track index, then pitch. The sort is stable, so events
equal in all three keys keep their pattern order.

| `TimelineEvent` field | Meaning |
| --- | --- |
| `start_tick` | Start of the note, counted from the start of the song. |
| `track_index` | Position of the note's track in `Song::tracks`. |
| `duration_ticks`, `pitch`, `velocity` | Copied from the track's event. |
| `volume`, `pan` | The track's own mix for now; the mix bus (AE_S03_I02) and mute/solo (AE_S03_I03) are applied by later issues. |

## Track mix and mix bus

Mix values are integers. Volume is `0..=127` (`MAX_VOLUME` is full level);
pan is `-64..=63` (negative is left, `CENTER_PAN` is 0).

`effective_mix(track_mix, mix_bus)` combines a track with the bus:

- volume is `track * bus / 127`, rounded down, computed in a wider integer;
- pan is `track + bus`, limited to `-64..=63`.

A bus at its defaults leaves the track mix unchanged. `evaluate_song` writes
the effective volume and pan into every `TimelineEvent`.

`Song::validate()` checks tracks by index (notes, then volume, then pan),
then the bus, and returns the first `SongValidationError`. Its `Display`
names the place, the value and the valid range.

## Mute and solo

Each `TrackMix` has `mute` and `solo` flags. `resolve_track_audibility`
is one `match` over (mute, solo, any track soloed) that returns a
`TrackAudibility` state:

| Mute | Solo | Any track soloed | State |
| --- | --- | --- | --- |
| yes | any | any | `SilencedByMute` |
| no | yes | any | `Audible` |
| no | no | yes | `SilencedBySolo` |
| no | no | no | `Audible` |

Mute wins over solo, but a muted soloed track still counts as soloed, so it
silences the tracks that are not soloed. `evaluate_song` skips tracks that
are not `Audible`; track indices do not shift.

## Mixed-timeline golden vector

`tests/mixed_timeline_golden.rs` serializes the timeline of a fixed song
(volume, pan, mute, solo and the mix bus together) with
`serde_json::to_string_pretty` and compares it byte for byte with
`tests/golden/mixed_timeline.json`. The golden file was worked out by hand
from the mix rules, not copied from engine output. Changing it needs the
reason in the pull request (AGENTS.md section 4).
