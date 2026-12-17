# Roadmap, stories and issues

_Last updated: 2026-12-17T13:23:23Z_

## The idea

Agile teams plan work at three sizes:

- A **roadmap** is the big picture: which goals come first.
- A **story** (often called a user story) is one goal a user can notice,
  such as "export my song as MIDI". It is too big for one change.
- An **issue** (a task) is one concrete piece of work toward a story,
  small enough for one branch and one reviewer.

Each level answers a different question: the roadmap says *when*, a story
says *why*, an issue says *what exactly*.

## Roles

Teams also say *what kind of work* an issue is: product decisions, data
formats, audio, tests, docs. We put that in a short role code
(`PO` Product Owner, `DE` Data Engineer, ...) listed in `docs/roles.md`.
A role is a hat, not a person: one contributor or AI agent may wear many.

## Our IDs

An issue ID combines all three: `DE_S05_I01` reads "Data Engineer work,
story 05, issue 01". Because the same ID starts every commit subject, you
can go from a line of history to its issue and story, and back:

```sh
git log --oneline --grep DE_S05_I01
```

## Where it lives here

- `docs/roadmap.md`: ordered stories.
- `stories/SNN-*.md`: one story each, listing its issues.
- `issues/open/` and `issues/closed/`: one file per issue.
- `docs/roles.md`: role codes.
- `tests/documentation_conventions.rs`: checks that all of the above agree.
