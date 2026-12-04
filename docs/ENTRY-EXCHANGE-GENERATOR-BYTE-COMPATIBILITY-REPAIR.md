# Entry-exchange generator byte compatibility repair

Prepared on 2026-12-05 from formatted Main
`7750dfe0794f089e46a1d75d586e4636c53ec0e0`. Its exchange admission module
matches the frozen formatter source
`a9a9d9d21ba82cbcd679518a07b6a7158786c7c1`.

The sole verifier's actual native interoperability compile reported E0277 at
`src-tauri/src/vault/exchange_plain_xml.rs:36`: the generator comparison used
`BytesText::as_ref()` against a string literal. The locked QuickXML 0.41.0
slice reader's `read_text` returns `BytesText`; its dereference target is `[u8]`
and its raw `as_ref()` view is `&[u8]`. The exact ASCII generator marker therefore
requires the byte literal `b"SecPivot"`.

The repair adds only that one `b` prefix. It preserves the full reader body,
short-circuit handling of empty Generator elements, exact raw marker comparison,
modern History/Binary/ProtectInMemory refusal, error propagation, path bounds,
complete modern import and legacy reader branches. It introduces no decoding,
unescaping, case folding or whitespace normalization. All existing fixture
bodies and oracles remain unchanged; no redundant implementation-mirroring test
is added for this single-literal type correction.

The existing PlainXml admission contract remains current. This changes no module
ownership, DTO, schema, default, serialization or security policy. Shared
references and TODO remain with the integration owner.

## Original evidence and validation handoff

The original native compile log is retained at:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-exchange-verification-gate-20261205-v1/official-interop-v1/native-compile-v1.log`

SHA-256:
`85fe9e9b03563cda3b602d222c0618b2e52583562929b54fe526af1870949971`.

The actual product E0277 diagnostic occupies log lines 56–69. The adjacent
`native-compile-v1.json` has SHA-256
`4e1ec6dd48ff1d3eb5e040e6827e8a8fde9746afda8b5b3af3c8f702c8e50b06`.
Both hashes were independently verified by this repair agent. Three other E0716
diagnostics in the original run belong to the external interoperability harness
and remain the sole verifier's separate harness repair responsibility.

Static inverse reconstruction confirms that removing precisely this byte-literal
prefix reproduces the complete formatted source file. This repair agent ran no
tests, checks, formatter, compiler, build or UI. After integration with
`git cherry-pick -x`, the sole verifier owns the affected native compile and all
previously unexecuted interoperability/regression stages. The original failure
remains immutable; this preparation does not claim a native validation pass.
