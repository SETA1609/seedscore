# MIDI basics

_Last updated: 2026-12-17T13:23:23Z_

MIDI is the standard way instruments and software describe notes as numbers.
We borrow two of its values.

## Pitch

A note number from 0 to 127. 60 is middle C (C4). Each step up is one
semitone, so 61 is C#4, 64 is E4, 67 is G4 and 72 is C5, one octave
(12 semitones) above middle C.

## Velocity

How hard a note is played, from 0 to 127. Higher is louder. Most
instruments treat 0 as silent.

## Rests

MIDI has no "rest" message; silence is just time with no notes. In our
model a rest is a `Note` whose `pitch` is `None`: it moves time forward and
produces no event.

## In the code

`MIDI_MAX_VALUE` and `Track::validate` in `src/model.rs` reject values
above 127.
