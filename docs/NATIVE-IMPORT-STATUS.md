# Native import status

Development on 2026-12-04 connects the existing default-off
`general.showImportStatusDialog` preference to real native file-import phases.
Product acceptance is pending in the batch after frozen 287–307; no broad TODO
is checked from this implementation.

## Execution and transport

`import_bitwarden_file`, `import_keepass_xml_file` and `import_1pux_file`
accept the optional IPC `progress` channel ID. Repository-owned
`ImportProgress: CommandArg` maps omitted/null values to no observer and valid
IDs to `Channel<NativeImportPhase>` on the invoking WebView; see
`docs/NATIVE-IMPORT-PROGRESS-ARGUMENT.md`. Existing callers may omit it. `commands/import_progress.rs` permits only three serialized strings:

- `reading`: after extension/provider-name validation, immediately before the
  bounded native file read.
- `parsing`: after a successful read, immediately before the native preparation
  parser, including ZIP/JSON/XML preparation.
- `applying`: after successful worker preparation, immediately before the
  existing complete candidate application and masked-state publication path.

These observations mean the phase has started, not that it succeeded. Reading
or parsing refusal emits no later phase. Admission refusal emits none. Status
send failure is ignored without changing the transaction. No completion event,
percentage, counts, path, names, field values or credentials enter this channel.
It belongs to the invoking renderer callback; no global event is broadcast.

Existing worker permits, session/target/lifetime gates, zeroizing file buffers,
plan preparation, final publication and rollback remain the execution owners.
The prior test helper names are test-only adapters into the same complete
production bodies with `ImportProgress::default()`; original tests are retained.

## View ownership

`utils/native-import-progress.ts` creates a channel only when a status callback
is supplied and its source is current at creation. Bitwarden URI settings are
copied and validated before creating the channel, so local validation refusal
registers no callback. It accepts exactly the fixed strings in increasing phase order,
ignores duplicates/regression/unknown payloads, and permanently retires when its
current-source predicate fails. Callback failure cannot alter import behavior.
Closing replaces the handler to release its captured view callback. Native
Channel lifetime owns transport callback cleanup; framework cleanup timing is
not a whole-process memory-erasure claim.

The three `vault.ts` methods capture raw source publication/revision, native
session epoch, active session and topology revision before invoking. Observed
phases must retain all of them. Each method closes its channel in `finally`,
including invocation, validation and publication failure. Existing parked-origin
mutation completion remains independent from display status.

`io.ts` supplies its captured Symbol/view/operation/epoch status owner only when
the preference was enabled at activity admission. Picker and Bitwarden source
approval stay before status. Initial `processing` covers native dispatch/queue;
the worker then supplies actual phases. `finish()` retires the activity before
clearing its own status, so late callbacks cannot recreate a finished modal or
clear a newer operation. The existing Page setter remains the final UI gate.

The status window and localized phase strings are reused. There are no new
settings, controls, fake cancel actions or layout changes in this unit.

## Delegated acceptance

Root performed source and Git review only. The sole verification agent will
cover fixed serialization, omitted/disabled channels, read/parse/admission
refusals, real synthetic worker phases, detached-send behavior, final cleanup,
strict payload/order checks, source/epoch/topology/view/operation ABA, and the
three complete service/UI paths. Existing import masking, rollback, KDBX and
worker regressions, formatter and the final assembled gate remain required.
Actual native WebView/provider, screen reader and full-client execution remain
separate from synthetic evidence. This work does not expand the current fixed
287–307 build or reuse it as proof for later sources.
