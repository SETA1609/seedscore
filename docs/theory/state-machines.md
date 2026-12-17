# State machines

_Last updated: 2026-12-17T13:23:23Z_

## The idea

A **state machine** describes something that is always in exactly one of a
fixed set of **states**, and moves between them through named
**transitions** in response to **events**. In Rust it is an `enum` for the
states plus a function that `match`es on (state, event) and returns the next
state.

## Why AGENTS.md asks for it

Long `if / else if` chains that decide "what happens next" hide which
combinations are possible. It is easy to forget a case or to reach an
impossible one. A state machine makes every state and transition explicit,
and `match` forces you to handle every case: the compiler complains when you
miss one.

## Example

Before: flags and conditions.

```rust
if is_playing && !is_paused { /* ... */ }
else if is_playing && is_paused { /* ... */ }
else if !is_playing && reached_end { /* ... */ }
```

After: one enum, one match.

```rust
enum PlaybackState { Stopped, Playing, Paused, Finished }
enum PlaybackEvent { Play, Pause, ReachEnd, Stop }

fn next_state(current_state: PlaybackState, event: PlaybackEvent) -> PlaybackState {
    use PlaybackEvent::*;
    use PlaybackState::*;
    match (current_state, event) {
        (Stopped | Paused, Play) => Playing,
        (Playing, Pause) => Paused,
        (Playing, ReachEnd) => Finished,
        (_, Stop) => Stopped,
        (unchanged_state, _) => unchanged_state,
    }
}
```

`is_playing && is_paused && reached_end` cannot even be written now, because
the machine can be in only one state.

## When to use it

When there are more than three related branches, or nested conditions that
depend on what happened before. Simple one-off checks stay as `if`.

## In the code

Not needed yet: the engine is a single loop. Expect state machines in
playback, parsing and interactive interfaces (see `issues/open/`).
