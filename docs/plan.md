# AR_S10_I01 through QA_S10_I07 — Plan instruments and sound design

_Last updated: 2026-12-29T06:07:01Z_

## Problem and goal

The S04 pack section called `instruments` supplies tracks with patterns.
S05 exports their notes and mix settings. A composer still cannot assign
a sound independently of the notes. Record the work needed for a song
to carry that choice into MIDI and future offline rendering.

## Design

Schedule S10 before S09 while keeping the existing story identifiers.
Define seven open issues for assignment, General MIDI, versioned banks,
MIDI messages, synthesis and sampling descriptions, envelopes and tests.
Use the S05 defaults as the compatibility baseline.

## Verification

Follow the roadmap link, check all seven issue links and verify the
handoff to S09. Run the repository checks at each step. The story alone
should fail the roadmap check until its entry and issues are added.

## Out of scope

This change plans future work. It leaves code, data formats, fixtures
and current playback behaviour untouched.
