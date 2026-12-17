# Data model

_Last updated: 2026-12-17T13:23:23Z_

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
