# Font-family draft prop ownership repair (prepared)

The named-family batch is frozen at formatter commit
`122310f8e961e9f8beb3ad16c22d37c0c1bab095`, tree
`1f30e83912aede907f5000fec78755a25f4a591f`. Its 1451-blob freeze receipt has
SHA-256 `d8c058de6aeb2689326e286606529427b00e1caabb726f460b1ff2675f513930`.
The five original complete-script FontFamilySettings groups passed the original
frontend verification, but the actual SettingsDialog/Appearance/layout path
exposed a real product failure after a pending standard-font name was typed.

The original UI receipt remains
`.workbuddy/todo-verification/local-font-families-gate-20261205-v1/local-font-ui-results-v2/receipt.json`,
SHA-256 `371af39a14ba72e81832f98a5bf75ff526c8b6260fa1cb4fd024150d6afc77a3`.
Its failure stack points to `local-font-ui-v2.mjs:26:1396`: size, bold and italic
controls replaced the pending name with saved Arial. The independent actual
parent diagnostic remains in `local-font-diagnostic-results-v1/receipt.json`
under the same gate, SHA-256
`84130cc39f3211d7fe1e5a27ebf20a188698269fc04a51f34835f2ccc75cef13`.
It observes the same live control, no disposal, unchanged family/customFamily
and draft/touched reset after each independent control operation. Original RED,
diagnostic receipts, scripts and images remain immutable.

The child effect previously reset its draft whenever its prop dependencies
invalidated. Real parent font-object replacements invalidate both prop getters
even when their scalar family/name values stay equal. The old module fixture
instead used two independent primitive states; assigning the same values did
not exercise that coarse parent dependency. This was a missed product path,
not an incorrect UI expectation.
The locked Svelte client prop implementation returns the actual getter for a
readonly runes prop; it does not insert an equal-value derived boundary there.

FontFamilySettings now records the last actual saved family/name pair. Its
effect still reads both actual props, but it compares their values in an
untracked block before replacing the local draft and touched state. Size,
bold, italic and equal-value object replacement preserve the complete pending
draft and its validity/touched state. A changed family or saved name still
replaces the draft. Explicit family selection and Apply retain their existing
behavior; Apply normalizes and publishes only the actual current draft.

Only the shared child script changes. Its Props interface, callback signature,
family/name fields, imports, markup, theme tokens and controls remain intact.
Both parents, types, persistence, render helpers and later size-unit work are
outside this repair. Existing keyed Reset/kind replacement and component
destruction continue to retire the old instance and callbacks; no new source
identity API is added.

All five original complete-script test bodies and assertions remain unchanged.
Two added prepared groups use a second compilation of the complete actual
script through the real Svelte component `$props` boundary. Both real prop
getters read one replaceable parent font source. Only the existing language and
generated-ID seams are replaced; export instrumentation exposes the actual
original handlers/effect state without replacing those bodies. No product
effect or handler is stubbed or reconstructed.

The new coarse-parent group retains both a long valid pending name and an
invalid name across three independent size/bold/italic object replacements,
checks full child state and zero writes after every step, then exercises actual
Apply acceptance/refusal. The other group checks actual saved-name/family
replacement, invalid-state retirement, return to custom mode and refusal by
disposed original callbacks. Full SettingsDialog, data-editor, attachment and
kind/Reset behavior remain the sole verifier's affected actual-UI continuation.

The documentation currency gate identifies the prior claim in
`LOCAL-FONT-FAMILY-LAYOUT.md` and shared settings/maintenance references that
same-value parent updates preserve drafts as preparation, contradicted by the
retained actual UI evidence. Root owns those shared references and links this
repair plus its eventual execution result during whole-commit
`git cherry-pick -x` integration. This focused document records the corrected
child ownership contract without modifying parallel shared files. No broad
TODO is checked and no schema, security or visual contract changes.

This repair agent performed source/Git/static review only and ran no tests,
parser/compiler/transpiler, formatter, build, UI or native commands. The two
new groups and product fix are prepared, not execution-accepted. The sole
verifier retains the original RED and runs only affected FontFamilySettings
tests and actual-font UI continuation; passing scopes and the unique build
are not repeated.
