# MIDI basics

_Last updated: 2026-12-29T05:51:37Z_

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

## Standard MIDI Files

A chunk starts with a four-byte tag and the number of bytes that follow
as a big-endian integer. The `MThd` header tells a reader how to interpret
the `MTrk` chunks. In format 1 those tracks run concurrently.

Each message starts with a delta, the ticks since the previous message
on that track. A variable-length quantity packs seven bits into each
byte, highest group first. A set high bit means another byte follows.
For example, 960 is 7 × 128 + 64, so one quarter note takes two bytes,
`87 40` in hexadecimal. This keeps small delays compact. In `src/midi.rs`
rests add to the next delta and every track ends with the meta event
`FF 2F 00`.
