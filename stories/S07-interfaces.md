# S07: Interfaces

_Last updated: 2026-12-24T11:15:00Z_

Status: planned

## Goal

Ways to create and mix: scripts and a headless REPL for humans, an optional Ratatui terminal UI (TUI) for interactive mixing and composition, data files (S04), and MCP tools for AI agents.

The TUI is completely optional. All functionality remains available headless through the REPL, pure data files, and MCP tools.

## Issues

- [PO_S07_I01](../issues/open/PO_S07_I01-choose-scripting-language.md): Choose the scripting language: Rhai or Lua
- [SE_S07_I02](../issues/open/SE_S07_I02-scripting-bindings.md): Scripting bindings
- [SE_S07_I03](../issues/open/SE_S07_I03-repl.md): Headless REPL
- [AI_S07_I04](../issues/open/AI_S07_I04-mcp-tools.md): MCP tools for AI agents
- [UX_S07_I05](../issues/open/UX_S07_I05-ratatui-tui.md): Optional Ratatui terminal UI for interactive mixing

## Notes

The scripting language is an open decision (PO_S07_I01).
The TUI is an optional richer interactive frontend on top of the same deterministic core. Headless operation (REPL, data files, MCP) is the baseline and remains fully supported. Real-time audio playback remains out of scope.
