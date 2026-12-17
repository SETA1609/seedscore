# Plan: Vision, mission and a roadmap built from the project plan

_Last updated: 2026-12-17T13:39:48Z_

Issue: PO_S02_I09

## Problem

The roadmap and stories were sketched before the project plan
(`Music_Engine_Project_Plan.md`) was taken into account. They miss data
loading, game timelines, the stable library API and the REPL/MCP paths,
and there is no written vision or mission to judge new work against.

## Goal

- `docs/vision.md`: where the project is going.
- `docs/mission.md`: what we do, for whom, and how we decide.
- `docs/roadmap.md`: the project goal, the success criterion and the
  ordered stories.
- Stories and issues rewritten to match the project plan. Done work stays
  in `issues/closed/`. Docs only, no engine code.

## Stories and issues

| Story | Issues |
| --- | --- |
| S01 Engine foundation (done) | SE_S01_I01 |
| S02 Contributor workflow | DO_S02_I02 trailer, DO_S02_I07 GitHub Actions, DO_S02_I08 vendor crates, PO_S02_I09 this change |
| S03 Multi-track and mixing | AE_S03_I01 song/timeline types, AE_S03_I02 TrackMix volume and pan, AE_S03_I03 mute and solo, QA_S03_I04 mixed-timeline golden vector |
| S04 Data loader | DE_S04_I01 JSON song files, DE_S04_I02 YAML, DE_S04_I03 schema validation, DE_S04_I04 data packs |
| S05 Exporters | DE_S05_I01 MIDI, DE_S05_I02 JSON timeline and text score, DE_S05_I03 game timeline with cues |
| S06 Seeds and generation | SE_S06_I01 stable seeded RNG, SE_S06_I02 generative helpers, QA_S06_I03 seeded golden vectors |
| S07 Interfaces | PO_S07_I01 choose Rhai or Lua, SE_S07_I02 scripting bindings, SE_S07_I03 REPL, AI_S07_I04 MCP tools |
| S08 Stable library API | AR_S08_I01 public API and stability policy |
| S09 Audio rendering | AE_S09_I01 WAV, AE_S09_I02 MP3 |

Existing open issues are moved with `git mv` where they map
(seeded variation to SE_S06_I01, audio to AE_S09_I01, interfaces to
AI_S07_I04, multi-track to AE_S03_I01).

## Checks

`tools/check_docs.py` gains: required product docs exist
(`docs/vision.md`, `docs/mission.md`, `docs/roadmap.md`,
`docs/roles.md`), and every story has a `Status:` of planned,
in-progress, done, deferred or not-doing.

## Out of scope

Engine code, the CI workflow itself, rewriting history on `main`.
