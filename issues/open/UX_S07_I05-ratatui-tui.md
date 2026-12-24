# UX_S07_I05: Ratatui terminal UI for interactive mixing

_Last updated: 2026-12-24T11:00:00Z_

Opened: 2026-12-24

## Problem

The headless REPL (SE_S07_I03) is sufficient for scripting-style interaction, but humans also benefit from a richer terminal interface that shows tracks, mix levels, pan, mute/solo and a timeline while editing.

## Proposal

- Build a Ratatui + Crossterm TUI that drives the same engine as the REPL and data files.
- Show a track list, volume/pan gauges or sliders, mute/solo controls, and a symbolic timeline view.
- Support keyboard navigation and live updates of mix parameters.
- Keep all evaluation deterministic; the TUI is a frontend only.
- Session state can be saved as a script or data file and replayed to the same golden timeline.

## Done when

A recorded TUI session that creates and mixes a simple multi-track song produces an identical golden timeline when replayed.
