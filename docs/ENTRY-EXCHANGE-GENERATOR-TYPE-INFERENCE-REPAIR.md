# Entry-exchange generator type inference repair

Prepared on 2026-12-05 from the complete formatted exchange freeze
`dbaa32503d40fd9d58b04d20fe09c49e0b7c25f0`, tree
`d4680fdb466c3b5d87d50c63dbc27320c1f07103`.

The full native dependency graph reported E0283 for the generator text's
`.as_ref()` call. Its diagnostic lists multiple `[u8]: AsRef<_>` implementations
from `core`, `typed_path` and `winnow`. The earlier byte-literal correction
preserved the intended marker but did not uniquely constrain that generic call
in the complete application graph.

The locked direct dependency and Cargo patch both select QuickXML 0.41.0.
Its actual slice reader, in
`src-tauri/vendor/quick-xml-0.41.0/src/reader/slice_reader.rs`, returns
`BytesText<'a>` from `read_text`. The event type's actual `Deref` implementation
in `src/events/mod.rs` has target `[u8]` and returns `&self.content`.
The returned object is not directly a byte slice; the ambiguous method was
resolved after automatic dereferencing.

The repair replaces that generic method selection with the direct `&*` borrowed
view of the same returned text. The comparison therefore uses the existing raw
`&[u8]` data and `b"SecPivot"` marker without selecting an `AsRef` target. It
adds no import, decoding, unescaping, allocation, copying, case folding or
normalization.
The existing `!empty &&` short circuit still avoids reading an empty Generator.
Error propagation, modern History/Binary/ProtectInMemory refusal, path/resource
bounds and the complete modern/legacy branches remain unchanged.

Removing the new `&*` and restoring exactly the removed `.as_ref()` line
reproduces the complete original source file. All existing fixtures, test bodies
and assertions remain intact. This fixes type selection within the existing
admission contract; no DTO, schema, default, serialization, security policy or
module ownership changes. Shared references and TODO remain with the integration
owner. Later 1PIF, icon and 1PUX development is outside this repair.

## Original evidence and delegated verification

The immutable failure log is:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-exchange-verification-gate-20261205-v1/verify-continuation-v4.log`

SHA-256:
`ef0e8cccbd18e37876edff799619128f7014ac96ea1411b5bf828b7f54a66f3e`.
The complete E0283 diagnostic starts at log line 1003 and occupies lines
1003–1023. This repair agent independently checked the hash and read the original
diagnostic. The adjacent `verify-continuation-v4-receipt.json` records the attempt
from `2026-12-04T23:11:56.651Z` to `2026-12-04T23:18:16.139Z`, exit code 101,
with frozen source unchanged and all original failures retained.

The sole verifier reported 27 preceding canonical stages passed; stage 28
failed during compilation before any native library runtime tests, and stage 29
remained unexecuted. The prior unique frontend build and five official
interoperability stages remain retained; no frontend source changed here.

This repair agent performed source/Git/static inverse and hash comparisons only.
It ran no checks, tests, formatter, compiler, build or UI. After integration by
`git cherry-pick -x`, the sole verifier owns the affected complete native compile,
native library runtime and previously unexecuted final stage. The original RED
remains immutable; this repair does not claim a passing native execution.
