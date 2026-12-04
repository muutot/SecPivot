# Template and batch icon frontend fixture repair (prepared)

The composed template/batch/layout freeze
`6dd34b144e61cac173b5a64ff90312afb2e3e938` passed its first seven verification
scopes and its unique build. The frontend invocation completed 1683 groups with
1678 passing and five failing groups in the two icon fixtures. The original
`verify.log` remains under
`.workbuddy/todo-verification/entry-template-batch-layout-gate-20261204-v1`,
SHA-256 `94999c44cc0059925e9b302da3b3a657612ab477ba7b67a7551ef121b1298a18`.
These counts describe that original invocation, not acceptance of this repair.

Three failures arose because the complete-editor fixture supplied a nonnull
single entry in `edit-multi` mode. The real `useEntryEditor.openEdit` branch
requires at least two targets, sets `editEntry` to null and retains them in
`editEntries`; Page passes those values directly to EntryEditorDialog. The
dialog initializes protected-field readiness from `!initialEntry` and its
protected-value load effect deliberately skips multi mode. The fixture's
nonnull single entry therefore kept readiness false, and the complete actual
icon source guard correctly refused the picker. No readiness guard is removed
or bypassed by this repair.

The fixture now passes a null single entry and two distinct selected entries
present in the same synthetic vault tree, one custom and one builtin. Ordinary
edit and create seeds retain their existing single-entry behavior. The complete
production script, source capture, effects, handlers, template operations,
submission and save paths still compile unchanged. All fourteen original test
bodies and assertions remain. An added prepared group verifies the real initial
shape, selected-target membership, readiness without hidden reads, immutable
captured target IDs and refusal after target replacement.

Two service failures compared VM-owned DTOs directly to host-owned objects.
The complete `deepClone` and browser mutation bodies execute in the existing
VM context; after a successful edit, the internal browser state can have VM
object prototypes. `structuredClone` creates the saved expectation in the host
realm. Likewise, the native method's argument envelope is a VM object while
the asserted payload literal is a host object. Their complete field values
matched in the original failure; strict prototype comparison did not.

Only these two comparison sites now clone the actual DTO into the host realm
before the same strict complete-content comparison. This preserves own
undefined properties and array slots instead of dropping them through JSON.
Native patch identity is also asserted directly, so normalization does not
replace original forwarding-reference coverage. All ten original service test
bodies, validation refusals, publication counts, commands, inputs and payload
expectations remain. One added prepared seam group proves the host comparison
preserves undefined properties and array positions across a VM boundary.

The currency gate records no product, theme, layout, command, data contract,
security-policy or TODO change. Root owns shared references and links this
focused repair during whole-commit cherry-pick -x integration. This agent did
source/Git/diff review only, with no parser/compiler/test/formatter/build/native
or UI execution. The sole verifier retains all original RED evidence and
continues only the two affected files; already passing scopes are not repeated.
