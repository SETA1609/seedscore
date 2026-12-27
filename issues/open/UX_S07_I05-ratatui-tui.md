# UX_S07_I05: Optional Ratatui terminal UI for interactive mixing

_Last updated: 2026-12-24T11:15:00Z_

Opened: 2026-12-24

## Problem

The headless REPL (SE_S07_I03) is sufficient for scripting-style interaction, but some humans also benefit from a richer terminal interface that shows tracks, mix levels, pan, mute/solo and a timeline while editing.

## Proposal

- Build an **optional** Ratatui + Crossterm TUI that drives the same engine as the REPL and data files.
- Show a track list, volume/pan gauges or sliders, mute/solo controls, and a symbolic timeline view.
- Support keyboard navigation and live updates of mix parameters.
- Keep all evaluation deterministic; the TUI is a frontend only.
- Session state can be saved as a script or data file and replayed to the same golden timeline.
- Headless paths (REPL, pure data files, MCP tools) remain fully available and are not dependent on the TUI.

## Done when

A recorded TUI session that creates and mixes a simple multi-track song produces an identical golden timeline when replayed. Users can still complete the same task entirely headless.
