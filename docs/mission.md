# Mission

_Last updated: 2026-12-17T13:41:34Z_

We build seedscore, a deterministic music sequencing, mixing and generation
engine, so that humans and AI agents can create songs together through
code and data, and trust that what they made can be reproduced exactly.

## Who we serve

- **Musicians and developers** who want to compose with scripts, a REPL
  or data files instead of a mouse.
- **AI agents** that need a structured, predictable interface (MCP) to
  create and mix music.
- **Builders of other tools**, such as a future DAW or a game engine,
  that embed seedscore as a library.

## How we work

1. **Determinism first.** Integer time, pure evaluation, explicit seeds.
   A feature that cannot be reproduced is not finished.
2. **Symbolic before audio.** Verify with MIDI, JSON and timelines that
   run anywhere, including machines without sound hardware. Audio
   rendering builds on that.
3. **Data is a first-class interface.** Everything a script can do, a data
   file can describe.
4. **Tested by golden vectors.** Every output format has checked-in
   expected output.
5. **Built openly with AI.** Humans and agents follow the same rules
   (AGENTS.md): small reviewed steps, plans, red-green commits, docs kept
   current.

## How we decide

When choosing between options, prefer the one that keeps output
reproducible, keeps the core independent of any front-end, and can be
verified without audio hardware or internet access.

See also [vision](vision.md) and [roadmap](roadmap.md).
