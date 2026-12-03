# Auto-Type 231-239 frontend fixture repair

The sole original full gate retained 1,249 passing frontend cases and 16 failing
cases. The first seven canonical stages and the one build passed. The original
`verify.log` SHA-256 is
`1a56289191297008ca5981892e3144d110391d4fba91919838f50e53b4b84586`;
the log remains under
`.workbuddy/todo-verification/group-autotype-231-239-gate-20261203-v1` in the
primary repository. The three direct test files are copied byte for byte from
that frozen source into a separate preparation parent before repair.

Seven sequence-editor cases lacked the current `insertionCatalog` or
`visibleCustomFields` VM seam. The legacy fixture has no custom fields, so it
uses the actual fixed catalog and empty custom metadata. Its preview now calls
the complete extracted production `insertionLiteral` helper. Source functions,
caret, parameter, stale-owner, asynchronous and publication assertions remain.
The separately passing custom-catalog/editor cases are untouched.

The literal-catalog case retains the exact eight value groups and their 43
fixed value literals. It now asserts the current 15-category order, all 54
parameter-free fixed items and the exact 11 additional selection, clear-field
and literal IDs. Unique IDs, individual values, parameters and refusal controls
remain checked; the former value-only count is not dropped.

All eight Select navigation cases lacked `pos`, the current component's initial
position state. The fixture supplies the exact zeroed state while retaining
complete extracted positioning/navigation functions. The first opening also
asserts exact viewport coordinates from its synthetic trigger. All existing
focus, prefix, deadline, ownership and stale-publication controls remain.

Only test harnesses and this explanation change. Production source, original
failure logs, frozen source and other tests remain untouched. The repair checkout
runs no product checks, builds, Cargo commands or formatters. The sole verifier
continues only affected tests and necessary checks; this repair is not itself
a passing gate claim. Shared-reference currency and TODO decisions remain with
the primary integrator.
