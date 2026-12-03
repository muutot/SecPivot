# Auto-Type modifier catalog229 (development, unverified)

The fixed sequence catalog adds a characters category with26 lowercase ASCII
letters and10 digits. They produce explicit single-character commands (`{a}`,
`{a 3}`), sharing the existing0–4096 repetition range with named keys. Category
ordering is13 entries; no entry field or resolved secret populates the catalog.

AUTO_TYPE_SEQUENCE_MODIFIERS exports Ctrl2, Alt4 and Shift1 with fixed bilingual
labels. buildAutoTypeSequenceInsertion accepts an optional third modifier mask,
default0. Only safe integers0–7 are accepted, without coercion. Repetition
tokens accept the mask and emit the canonical Ctrl/Alt/Shift prefix order `^%+`.
Value and timing tokens require mask0; their existing parameter rules remain.
Zero repetitions produce an explicit count0 token, which native planning omits
without pressing its modifiers. Existing callers remain valid with two arguments.

This utility only constructs literal configuration text. It reads no values,
resolves no fields, sends no input and changes no persisted schema/IPC contract.
The shared sequence guide uses its exact output for readonly preview and explicit
selection insertion. See AUTO-TYPE-SEQUENCE-MODIFIER-LAYOUT.md and native
AUTO-TYPE-MODIFIERS.md for ownership, scope and platform behavior.

Root performed static source review only; delegated combined checks still need
to cover the complete fixed catalog, all masks, strict invalid values, defaults,
repeat bounds, none/timing rejection and real dialog interactions. No broad TODO
is checked and native/WebView/platform acceptance remains separate.
