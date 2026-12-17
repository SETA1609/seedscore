# AI_S07_I04: MCP tools for AI agents

_Last updated: 2026-12-17T13:41:10Z_

Opened: 2026-12-17

## Problem

AI agents need a structured interface to compose and mix songs.

## Proposal

- An MCP server exposing `create_track`, `add_pattern`, `set_mix` and
  `render_song`, with JSON inputs validated against the data schema
  (DE_S04_I03).
- Requests are deterministic: the same requests and seed give the same
  output.

## Done when

A scripted sequence of MCP calls produces a golden timeline.
