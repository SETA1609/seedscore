# Determinism

_Last updated: 2026-12-17T13:23:23Z_

## The idea

A function is **deterministic** when the same input always produces the
same output. A **pure** function goes further: it also has no side effects
(no file or network access, no reading the clock, no global state).

## Why it matters here

seedscore promises that a track described as data sounds the same every
time, on every machine, for humans and for AI agents. That only holds if the
engine never depends on hidden inputs. Things that break determinism:

- reading the current time or date;
- random numbers without an explicit, stored seed;
- iterating a `HashMap` (its order can change between runs); use `Vec` or
  `BTreeMap` instead;
- floating-point time (see [Ticks and PPQ](ticks-and-ppq.md));
- reading files or environment variables inside the engine.

## How we check it

- `evaluate` takes `&Track` and returns a `Vec`; it touches nothing else.
- The test `evaluate_is_deterministic` runs it twice and compares.
- [Golden-vector tests](golden-vector-tests.md) compare against saved output.

## In the code

`src/engine.rs`.
