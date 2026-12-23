# Normal forms

_Last updated: 2026-12-23T13:24:33Z_

## The idea

A **normal form** is a rule that a set of tables must follow so that every
fact is stored in exactly one place. Breaking the rules causes *update
anomalies*: change a fact in one row and forget its copies, and the data
now contradicts itself.

Each rule builds on the one before. They are stated with **functional
dependencies**: "`A` -> `B`" means that knowing `A` fixes `B`.

- **1NF (first).** Every column holds one atomic value. No lists in a
  cell, no repeating columns (`note1`, `note2`). A list becomes rows with an
  order column.
- **2NF (second).** 1NF, and when the key has several columns every other
  column depends on *all* of them, not on a part. Single-column keys pass
  automatically.
- **3NF (third).** 2NF, and no non-key column determines another non-key
  column. Every column depends "on the key, the whole key and nothing but
  the key".
- **BCNF.** Stricter: every determinant is a key.

## Why we use it

The data model is a contract for data files, schemas and exporters (S04,
S05). A model without redundancy cannot contradict itself, and each fact has
one place to validate. Normal forms apply to the **logical** model; the
JSON files may nest and embed owned parts (see "Model type" in
[the data model](../data-model.md)).

## Example from this code

Before AE_S03_I06, `TimelineEvent` had `track_index`, `volume` and `pan`. Volume and pan are
fixed by the track (its mix combined with the bus), so
(`song_id`, `track_index`) -> `volume`, `pan` while `track_index` is not part
of the key of the event, which is (`song_id`, `event_index`). That is a transitive dependency: not 3NF. Every event of a track
repeats the same two numbers. The fix, now in the code, is a second table,
`TimelineTrack { track_index, volume, pan }`, while events keep only
`track_index`. In the logical model both tables carry `song_id` as part of
their keys; the Rust and JSON `Timeline` leaves it out because one timeline
belongs to one song.

## Where it is in the code

The functional dependencies of every entity are in
[docs/data-model.md](../data-model.md). `tools/check_docs.py` checks that the
document keeps its diagrams and its normal-form section.
