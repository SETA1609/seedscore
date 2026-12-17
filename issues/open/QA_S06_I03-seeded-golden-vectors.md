# QA_S06_I03: Golden vectors for seeded generation

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

Seeded output must not drift silently.

## Proposal

- Golden timelines for fixed songs at several seeds.
- A test that different seeds give different, but stable, results.

## Done when

Changing the RNG or a helper fails the golden tests.
