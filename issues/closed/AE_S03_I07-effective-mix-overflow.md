# AE_S03_I07: effective_mix wraps on unvalidated volumes

_Last updated: 2026-12-23T05:44:31Z_

Opened: 2026-12-23
Closed: 2026-12-23
Reason: done - effective_mix limits the volume to MAX_VOLUME instead of wrapping

## Problem

`effective_mix` computes `track volume * bus volume / 127` in `u16` and
casts the result to `u8`. `evaluate_song` does not call `Song::validate`,
so out-of-range input reaches it: volume 255 on both the track and the bus
gives 65025 / 127 = 512, which the cast wraps to 0. A very loud, invalid
mix becomes silent without any error. Found in the S03 review and
reproduced with a probe test.

## Proposal

Decide one behaviour and test it: either `evaluate_song` validates first
and returns a `Result`, or `effective_mix` limits its result to
`MAX_VOLUME` (as it already limits pan). The decision and its reason go in
`docs/data-model.md`.

## Done when

A test with volume 255 on track and bus no longer yields volume 0, and
`python3 tools/check.py` passes.
