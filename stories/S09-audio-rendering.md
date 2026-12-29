# S09: Audio rendering

_Last updated: 2026-12-29T06:08:18Z_

Status: planned

## Goal

Render songs offline to WAV and MP3. This is a long-term capability outside the symbolic guideline tests, which run without sound hardware.

## Instrument inputs

[S10 Instruments and sound design](S10-instruments-and-sound-design.md)
defines the sound assigned to each track, including sampler references
and envelopes. The offline renderer uses those definitions to load sample
data, synthesize voices and produce audio. A song without assignments
still needs a documented default sound.

## Issues

- [AE_S09_I01](../issues/open/AE_S09_I01-wav-rendering.md): Offline WAV rendering
- [AE_S09_I02](../issues/open/AE_S09_I02-mp3-rendering.md): Offline MP3 rendering
