# Roles

_Last updated: 2026-12-17T13:23:23Z_

Every issue is owned by one role. The role code is the first part of the
issue ID (`DE` in `DE_S01_I01`) and of commit subjects. One person or agent
can act in several roles; the code says what kind of work it is, not who
does it.

To add a role, add a row to this table. The code is two or three uppercase
letters and must be unique. `tests/documentation_conventions.rs` reads the
first column of this table.

| Code | Role | Typical work |
| --- | --- | --- |
| PO | Product Owner | Priorities, roadmap, stories, acceptance criteria |
| AR | Software Architect | Module boundaries, data model, determinism contract |
| SE | Software Engineer | Engine and library code |
| DE | Data Engineer | Data formats, JSON schemas, import and export pipelines |
| AE | Audio Engineer | Mixing, MIDI and audio rendering, signal processing |
| QA | Quality Assurance | Tests, golden files, test tooling |
| DO | DevOps | CI, toolchain, builds, releases, repository hygiene |
| TW | Technical Writer | Docs, theory pages, contributor guides |
| UX | UX Designer | REPL, CLI and GUI experience |
| AI | AI Integration Engineer | MCP server and other agent-facing interfaces |
