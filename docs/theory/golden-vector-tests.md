# Golden-vector tests

_Last updated: 2026-12-17T13:23:23Z_

## The idea

A **golden-vector** (or snapshot) test runs the code on a fixed input and
compares the output with a known-good copy saved in the repository, the
"golden" file. If anything changes the output, even one byte, the test
fails.

## Why we use it

Unit tests check the cases we thought of. A golden file checks *everything*
about the output at once: the order of events, start ticks, durations,
pitches and velocities. That makes accidental changes to the engine
impossible to miss.

## Changing the output on purpose

Sometimes a change should alter the output. Then:

1. Make the change and run the tests; the golden test fails and prints the
   difference.
2. Check the new output by hand and make sure every difference is intended.
3. Update the golden file in the same commit and explain why in the commit
   message and the PR.

Never update a golden file just to make a test pass.

## In the code

`tests/golden/basic_track.json` and `golden_vector_matches_byte_for_byte` in
`tests/engine.rs`.
