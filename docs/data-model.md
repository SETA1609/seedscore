# Data model

_Last updated: 2026-12-29T05:55:18Z_

## Model type

The project follows a different kind of model at each level. Keeping them
apart is what lets the logical model be strict while the JSON stays simple.

| Level | Kind of model | What it is here |
| --- | --- | --- |
| Conceptual | Entity-relationship, in plain words | A song has ordered tracks and named cues; a track plays notes in order; a mix places a track; evaluating a song yields a timeline. |
| Logical | **Relational, third normal form** | The ER diagram below: tables, keys and functional dependencies with no redundancy. The reference for every schema and data file (S04). |
| Physical | **Hierarchical / document** | Nested Rust structs serialized to JSON with serde. A `Song` owns its tracks, a track owns its notes, so owned parts are embedded and list order is the order column. This JSON shape is the public contract. |
| Output | **Derived read model** | `TimedEvent` and `Timeline` are computed by pure functions from a song, are never edited and are never stored. They are ordered event lists (a time series). |

Other choices that shape the model: all values are integers (time in ticks,
volume and pan as small integers), every type is plain immutable data
(no identity, no hidden state) and rules live in pure functions, not in the
data.

## Class diagram

The Rust types as implemented. Diamonds mean "owns" (composition); dashed
arrows mean "is computed by".

```mermaid
classDiagram
  class Song {
    +String name
    +Vec~SongTrack~ tracks
    +MixBus mix_bus
    +Vec~Cue~ cues
    +validate() Result
  }
  class Cue {
    +String name
    +u64 tick
  }
  class SongTrack {
    +Track track
    +TrackMix mix
  }
  class Track {
    +String name
    +Pattern pattern
    +validate() Result
  }
  class Pattern {
    +Vec~Note~ notes
  }
  class Note {
    +Option~u8~ pitch
    +u32 duration_ticks
    +u8 velocity
  }
  class TrackMix {
    +u8 volume
    +i8 pan
    +bool mute
    +bool solo
  }
  class MixBus {
    +u8 volume
    +i8 pan
  }
  class EffectiveMix {
    +u8 volume
    +i8 pan
  }
  class TrackAudibility {
    <<enumeration>>
    Audible
    SilencedByMute
    SilencedBySolo
  }
  class TimedEvent {
    +u64 start_tick
    +u32 duration_ticks
    +u8 pitch
    +u8 velocity
  }
  class Timeline {
    +Vec~TimelineTrack~ tracks
    +Vec~TimelineEvent~ events
  }
  class TimelineTrack {
    +usize track_index
    +u8 volume
    +i8 pan
  }
  class TimelineEvent {
    +u64 start_tick
    +usize track_index
    +u32 duration_ticks
    +u8 pitch
    +u8 velocity
  }
  Song "1" *-- "0..*" Cue : cues
  Song "1" *-- "0..*" SongTrack : tracks
  Song "1" *-- "1" MixBus : mix_bus
  SongTrack "1" *-- "1" Track : track
  SongTrack "1" *-- "1" TrackMix : mix
  Track "1" *-- "1" Pattern : pattern
  Pattern "1" *-- "0..*" Note : notes
  Timeline "1" *-- "0..*" TimelineTrack : tracks
  Timeline "1" *-- "0..*" TimelineEvent : events
  TimelineEvent "0..*" --> "1" TimelineTrack : track_index
  Track ..> TimedEvent : evaluate
  Song ..> Timeline : evaluate_song
  TrackMix ..> EffectiveMix : effective_mix with MixBus
  TrackMix ..> TrackAudibility : resolve_track_audibility
```

## Logical model (ER diagram)

The relational model in third normal form. The code matches it except where the next section says otherwise. `PK` is a
primary key, `FK` a foreign key. A `Vec` becomes a child table whose key
ends in the position of the element (`track_index`, `note_index` or `cue_index`).
Songs, tracks and events have no stored id in Rust: a value's place in its
list is its identity, so `song_id`, `track_id` and `event_index` exist only
in this logical model.

The timeline tables are keyed by the song as well, so that they can
reference `SONG_TRACK`, whose key is (`song_id`, `track_index`):
`TIMELINE_TRACK` has the key (`song_id`, `track_index`), which is also its
foreign key to `SONG_TRACK`, and `TIMELINE_EVENT` has the key (`song_id`,
`event_index`) with the foreign key (`song_id`, `track_index`) to
`TIMELINE_TRACK`. `song_id` is implicit in the Rust and JSON `Timeline`:
one `Timeline` belongs to exactly one song, so the column would repeat one
value in every row. The structs and the JSON therefore do not contain it.

```mermaid
erDiagram
  SONG ||--o{ CUE : "marks"
  SONG ||--o{ SONG_TRACK : "has, in order"
  SONG_TRACK }o--|| TRACK : "plays"
  TRACK ||--o{ NOTE : "contains, in order"
  NOTE ||--o| SOUNDING_NOTE : "is a pitched note"
  SONG_TRACK ||--o| TIMELINE_TRACK : "audible tracks only"
  TIMELINE_TRACK ||--o{ TIMELINE_EVENT : "sounds"

  SONG {
    int song_id PK
    string name
    int bus_volume "0..127"
    int bus_pan "-64..63"
  }
  CUE {
    int song_id PK, FK
    int cue_index PK "source order"
    string name
    int tick
  }
  TRACK {
    int track_id PK
    string name
  }
  NOTE {
    int track_id PK, FK
    int note_index PK "position in the pattern"
    int duration_ticks
  }
  SOUNDING_NOTE {
    int track_id PK, FK
    int note_index PK, FK
    int pitch "0..127"
    int velocity "0..127"
  }
  SONG_TRACK {
    int song_id PK, FK
    int track_index PK "position in the song"
    int track_id FK
    int volume "0..127"
    int pan "-64..63"
    bool mute
    bool solo
  }
  TIMELINE_TRACK {
    int song_id PK, FK
    int track_index PK, FK "position in the song"
    int volume "effective, after the bus"
    int pan "effective, after the bus"
  }
  TIMELINE_EVENT {
    int song_id PK, FK
    int event_index PK "position in the sorted timeline"
    int start_tick
    int track_index FK "with song_id, references TIMELINE_TRACK"
    int duration_ticks
    int pitch
    int velocity
  }
```

`NOTE` without a `SOUNDING_NOTE` row is a rest. `TIMELINE_TRACK` and
`TIMELINE_EVENT` are derived: they are computed from the song, never
stored, and one set exists per song and evaluation (the `song_id` in their
keys). A note's start tick is not stored
on `NOTE`; it is the sum of the durations before it and is computed by
`evaluate`.

## Functional dependencies

| Entity | Key | Functional dependencies |
| --- | --- | --- |
| `SONG` | `song_id` | `song_id` -> `name`, `bus_volume`, `bus_pan` |
| `CUE` | (`song_id`, `cue_index`) | (`song_id`, `cue_index`) -> `name`, `tick` |
| `TRACK` | `track_id` | `track_id` -> `name` |
| `NOTE` | (`track_id`, `note_index`) | (`track_id`, `note_index`) -> `duration_ticks` |
| `SOUNDING_NOTE` | (`track_id`, `note_index`) | (`track_id`, `note_index`) -> `pitch`, `velocity` |
| `SONG_TRACK` | (`song_id`, `track_index`) | (`song_id`, `track_index`) -> `track_id`, `volume`, `pan`, `mute`, `solo` |
| `TIMELINE_TRACK` | (`song_id`, `track_index`) | (`song_id`, `track_index`) -> `volume`, `pan` |
| `TIMELINE_EVENT` | (`song_id`, `event_index`) | (`song_id`, `event_index`) -> `start_tick`, `track_index`, `duration_ticks`, `pitch`, `velocity` |

These are all of them: in every row the left side is a key, so there is no
other determinant.

## Normal forms

- **First normal form.** Every attribute holds one atomic value. Lists are
  not stored in a column: a pattern's notes are rows of `NOTE` ordered by
  `note_index`, a song's tracks are rows of `SONG_TRACK` ordered by
  `track_index`.
- **Second normal form.** Where a key has two columns (`CUE`, `NOTE`,
  `SOUNDING_NOTE`, `SONG_TRACK`, `TIMELINE_TRACK`, `TIMELINE_EVENT`), every
  other column depends on both of them, not on one: a duration belongs to
  *this note of this track*, a mix to *this track of this song*, an
  effective mix to *this audible track of this song*, an event's start tick
  to *this event of this song*. `song_id` is half of the key but not a
  separate determinant: the track index and the event index are positions
  within one song and mean nothing alone. The other tables have one-column
  keys, which cannot be partially dependent.
- **Third normal form.** No non-key column determines another non-key
  column. That is why the track name lives in `TRACK` and not in
  `SONG_TRACK` (`track_id` -> `name` would be transitive), why pitch and
  velocity live in `SOUNDING_NOTE` (in one table a rest's velocity would
  be decided by the note kind, not by the key; in the code a rest still
  has a `velocity` field, see the table below), and why the effective mix
  lives in `TIMELINE_TRACK` and not on every `TIMELINE_EVENT`
  ((`song_id`, `track_index`) -> `volume`, `pan`, while the key of an event
  is (`song_id`, `event_index`)).
- **Boyce-Codd normal form** also holds: every determinant in the table
  above is a key. A track is owned by one song track today, so `track_id`
  is also a key of `SONG_TRACK`; when data packs let songs share tracks
  (S04) it stops being one, and the table stays in 3NF.

New entities must come with their functional dependencies in the table
above. See [normal forms](theory/normal-forms.md) for the background.

## Where the code differs from the logical model

| Difference | Why | Plan |
| --- | --- | --- |
| `Note` is one struct with `pitch: Option<u8>`; a rest has `pitch: null`. `Note::rest` sets `velocity` to `REST_VELOCITY`, but the field is not forced: other values are kept, ignored by evaluation and still range-checked by `validate`. | The physical (JSON) encoding of the `NOTE` / `SOUNDING_NOTE` split. It is the public data-file shape. A rest's stored velocity is therefore not constrained by the key and carries no meaning; the logical model has no such column, so the code-side value does not weaken the 3NF argument. | Kept. A change would be a breaking JSON change and needs its own issue. |
| `Track` is embedded in `SongTrack` instead of referenced by `track_id`. | The physical model embeds owned parts. | Revisit with data packs (S04). |

# Field reference

## Time

One quarter note is `TICKS_PER_QUARTER_NOTE` (960) ticks. An eighth note is
480, a sixteenth 240, a half note 1920, a whole note 3840.

## Note

| Field | Type | Meaning |
| --- | --- | --- |
| `pitch` | `Option<u8>` | MIDI note number 0..=127. `null` / `None` is a rest. |
| `duration_ticks` | `u32` | Length in ticks. Rests use it to advance time. |
| `velocity` | `u8` | MIDI velocity 0..=127. Ignored for rests; `Note::rest` sets `REST_VELOCITY`, other values are kept and still range-checked by `validate`. |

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

A `Song` is a `name`, an ordered list of `SongTrack { track, mix }`, a
`MixBus` and an ordered list of `Cue { name, tick }` markers. A track's position in the list is its **track index**.
`evaluate_song(&Song) -> Timeline` evaluates every track with `evaluate`,
tags each event with its track index and merges them into one list ordered
by start tick, then track index, then pitch. The sort is stable, so events
equal in all three keys keep their pattern order.

A `Timeline` is two tables (third normal form, see the ER diagram):

| `TimelineTrack` field | Meaning |
| --- | --- |
| `track_index` | Position of the track in `Song::tracks`. One row per audible track, in this order, even when the track has no events. |
| `volume`, `pan` | Effective volume and pan: the track mix combined with the mix bus. |

| `TimelineEvent` field | Meaning |
| --- | --- |
| `start_tick` | Start of the note, counted from the start of the song. |
| `track_index` | Key into the `TimelineTrack` table. |
| `duration_ticks`, `pitch`, `velocity` | Copied from the track's event. |

The JSON has `tracks` first, then `events`. Muted tracks and tracks silenced
by a solo have neither a row nor events.

## Track mix and mix bus

Mix values are integers. Volume is `0..=127` (`MAX_VOLUME` is full level);
pan is `-64..=63` (negative is left, `CENTER_PAN` is 0).

`effective_mix(track_mix, mix_bus)` combines a track with the bus:

- volume is `track * bus / 127`, rounded down, computed in a wider integer;
- pan is `track + bus`, limited to `-64..=63`.

Both results are limited, so input that `Song::validate` would reject never
wraps around: volume 255 on the track and the bus gives 127, not 0.
`evaluate_song` does not validate; the limit keeps it total and pure, and
`Song::validate` stays the way to reject bad input (AE_S03_I07).

The limit covers only the mix values. `evaluate_song` copies pitch and
velocity unchanged, so an unvalidated song can still yield events with
values above 127. Callers that need MIDI-range values must run
`Song::validate` first.

A bus at its defaults leaves the track mix unchanged. `evaluate_song` writes
the effective volume and pan once per audible track, into `TimelineTrack`.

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
are not `Audible`: they get neither a `TimelineTrack` nor events, and track indices do not shift.

## Mixed-timeline golden vector

`tests/mixed_timeline_golden.rs` serializes the timeline (both tables) of a
fixed song (volume, pan, mute, solo and the mix bus together) with
`serde_json::to_string_pretty` and compares it byte for byte with
`tests/golden/mixed_timeline.json`. The golden file was worked out by hand
from the mix rules, not copied from engine output. Changing it needs the
reason in the pull request (AGENTS.md section 4).

## Song files and packs

The [song schema](../schemas/song.schema.json) describes the nested
input after [pack references](data-packs.md) have been resolved.
A pack is identified by its name and version. A member is identified
by its pack, section and name. These identifiers belong to the source
document. The resulting `Song` owns its content and carries no external
references into evaluation.

## Cue identity

A cue belongs to a song. Its position in the source list distinguishes
even two markers with the same name and tick. The game exporter sorts by
tick while preserving that order for ties. Cues leave the evaluated
timeline unchanged. Millisecond positions depend on the selected tempo
and are calculated only for the [game export](exporters.md#game-timeline).
