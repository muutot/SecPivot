# Auto-Type text transforms100–102 (development, unverified)

The native one-pass T-CONV compiler adds `u`/`upper`, `l`/`lower`, `base64-dec`
and `hex-dec` to the existing Base64/Hex/URI encode and URI decode modes. All
results remain escaped terminal text. The editor's existing localized hint
describes the new modes without adding a control or settings preference.

## Semantics

Mode names are fixed source parameters and case-insensitive ASCII. The two
parameters are parsed completely before resolving standard/custom/reference
fields, so field values cannot rewrite a delimiter or mode. Existing nested
conversion/key/HOTP parameter refusal and shared1024-placeholder/256KiB input
and output budgets remain. Resolver metadata, including actual password-reference
use, passes through the existing compiler and confirmation ownership.

Upper/lower stream Rust's locale-independent Unicode character mappings into
an owned zeroizing output, checking the UTF-8 output budget before each scalar.
Multi-scalar mappings are supported. This is deterministic Unicode behavior,
not complete KeePass current-culture/.NET casing parity; locale-sensitive and
contextual cases require explicit comparison. The pinned official
SprEngine.PerformTextTransforms supports the same u/upper/l/lower mode names
but calls current-culture String.ToUpper/ToLower.

Base64 decode is a SecPivot enhancement named `base64-dec`. It uses the locked
base64 standard alphabet and canonical padding rules. Whitespace, URL-safe
alphabet, malformed padding/noncanonical trailing bits and invalid UTF-8 refuse.
An owned zeroizing Vec receives even partial decoded bytes, so decoder failure
does not move a partial value into an unguarded error buffer.

Hex decode is the `hex-dec` enhancement. It accepts an even number of ASCII
hexadecimal digits, case-insensitively, with no separators/prefix/whitespace.
Malformed digits, odd length or invalid UTF-8 refuse. Empty encoded text is
valid empty output for both decode modes. Valid decoded braces/command-looking
strings are escaped by the existing caller and never scanned for key execution.

URI decode shares the same borrowed UTF-8 conversion helper, retaining strict
percent decoding and literal plus behavior. There is no Raw mode, clipboard
access, command execution, network lookup, retry or new HOTP consumption.
Temporary source/mode/input/case and decoded buffers retain existing owned
zeroization. Errors are static categories and never contain transformed text.
This is ownership evidence, not proof of complete process-memory erasure.

## Required combined evidence

The sole verifier must exercise real native parameter parsing/entry compilation,
standard/custom/REF source resolution, password-reference flag continuity,
literal braces/commands, zero/Unicode values, all aliases and casing differences.
Cover canonical/malformed Base64, mixed/odd/invalid Hex, invalid UTF-8, size and
placeholder limits, partial decoder refusal and HOTP non-consumption on failure.
Retain existing URI/encoding/picker/replay behavior and compare official casing
with explicit culture/context differences. Decoder modes are enhancements,
not equivalent official commands.

Inspect the actual entry-editor hint in three themes, two languages and1280/320px.
Use one combined verification attempt plus only uncovered/affected continuation.
No real vault, provider, shared clipboard or system input is needed to prove the
pure transformation behavior. Native Windows/WebView/input, complete recursive
SprEngine and .NET locale/casing parity remain open; no broad TODO is checked.
