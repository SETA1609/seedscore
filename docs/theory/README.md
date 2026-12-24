# Theory

_Last updated: 2026-12-24T03:04:22Z_

Short explainers of the ideas this codebase relies on, written for
contributors who are new to them. Each page says what the idea is, why we use
it and where to find it in the code.

- [Ticks and PPQ](ticks-and-ppq.md): how musical time is counted with integers.
- [MIDI basics](midi-basics.md): pitch and velocity numbers.
- [Determinism](determinism.md): same input, same output, every time.
- [Golden-vector tests](golden-vector-tests.md): locking down output byte for byte.
- [Serialization with serde](serialization-with-serde.md): Rust data to JSON and back.
- [State machines](state-machines.md): replacing tangled `if` chains.
- [Normal forms](normal-forms.md): keeping every fact in one place in the data model.
- [Roadmap, stories and issues](roadmap-stories-issues.md): how work is planned and named.
- [Red-green commit workflow](red-green-workflow.md): why AI-assisted changes use four commits.
- [Deserializing songs](deserialization.md) explains how a decoder locates a bad field.
- [Song schema](song-schema.md) explains required keys, nulls and local references.
- [Pack references](pack-references.md) explains sharing and cycles.
