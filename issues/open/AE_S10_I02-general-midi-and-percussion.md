# AE_S10_I02: Map General MIDI programs and percussion channels

_Last updated: 2026-12-29T06:08:05Z_

Opened: 2026-12-29

## Problem

A melodic program selects a sound for a channel. Percussion uses note
numbers to choose drums. Assigning every track the next available channel
can route a melody to the percussion channel.

## Proposal

Define a General MIDI mapping for the instruments from AR_S10_I01.
Distinguish a melodic program from a drum kit. Document zero-based program
values and the corresponding user-facing numbering. Reserve channel 10
(index 9) for percussion when using this mapping. Allocate the remaining
channels deterministically in audible track order.

## Done when

- A mixed song assigns a kit and melodic voices to distinct appropriate
  channels. Muted tracks consume no channels.
- An invalid program, excess melodic parts or incompatible independent
  percussion mixes produce a clear error without silently sharing settings.
- Songs with no explicit instrument mapping keep the S05 channel order.
