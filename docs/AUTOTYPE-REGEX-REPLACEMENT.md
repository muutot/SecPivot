# Auto-Type regex replacement145–146 (development, unverified)

The native one-pass value compiler recognizes T-REPLACE-RX before ordinary
placeholder scanning. Two source parameters delete every match; a third source
parameter supplies a replacement template. Examples:

```text
{T-REPLACE-RX:/{USERNAME}/@.*$/}
{T-REPLACE-RX:/{USERNAME}/^(.+)@(.+)$/User: $1/}
{T-REPLACE-RX:/abc123/([a-z]+)([0-9]{3})/${2}-${1}/}
```

The first example removes the domain suffix, the second keeps the captured
username, and the third demonstrates repetition braces and braced groups.
These are implementation examples awaiting the designated batch verifier.
The entry editor's existing localized conversion hint now also describes the
two/three-parameter replacement, capture syntax and Rust regex limitation. It
adds no control, CSS, theme token or settings preference. Actual long-hint
rendering across themes, locales and narrow widths remains a batch check.

## Compilation and replacement

Use a safe nonalphanumeric, nonwhitespace delimiter other than braces, and
terminate each parameter with that delimiter. Source syntax is fully consumed
before resolving any fields; values containing delimiters cannot add parameters.
Exactly two or three parameters are accepted. Standard/custom/REF and existing
read-only placeholders resolve once in each parameter. Missing fields, HOTP,
key tokens and nested transforms refuse without returning partial output.

Regex repetition braces and Unicode property braces remain pattern syntax.
Braced replacement groups remain template syntax: `${name}` does not read a
vault field, even when its name resembles a standard placeholder. Use ordinary
`{USERNAME}`, `{S:field}` or REF to read a field. Other literal braces use the
existing doubled-brace notation. This braced-group disambiguation is an explicit
one-pass policy; it is not complete recursive SprEngine behavior.

The template supports numbered `$0`/`$1` etc., `${number}`, `${name}`, `$$`, `$&`,
prefix `$` followed by a backtick, suffix `$'`, whole input `$_` and last
numbered group `$+`. Numbering translates Rust's lexical indexes to unnamed
groups followed by named groups. Known unmatched groups produce empty text;
unknown or overflowing group references stay literal. Inserted group/input text
is never scanned again for replacement tokens or key execution. The completed
text enters the existing terminal brace-escaping path, including command-looking
field values and decoded braces. No new IPC, setting or execution route is added.

The pattern uses the existing locked Rust regex engine. Lookaround,
backreferences, balancing/duplicate/explicitly numbered groups and complete
.NET culture/Unicode/options semantics are outside this implementation. Invalid
or unsupported patterns produce a fixed transform error, rather than the
official SprEngine behavior of swallowing Regex.Replace exceptions.

## Finite admission and ownership

Existing256KiB input/output and1024-placeholder limits remain. Pattern text is
at most4096 UTF-8 bytes, compiled regex size256KiB, DFA cache64KiB, nesting32 and
capture groups64. All replacement commands in one compilation share1024 matched
replacements and16Mi units of conservative work admission: remaining input bytes
plus one, multiplied by pattern bytes (minimum one), before each search, plus
template bytes before each substitution. Output is checked before each append.
Budget refusal aborts the entire compilation, including any earlier output.

These counters may refuse otherwise valid large transformations. They establish
finite admission, not an exact CPU deadline or a total heap guarantee. Source,
resolved parameters and output use owned Zeroizing strings; matches borrow the
input. Regex/framework/parser allocations and complete process-memory erasure
are not claimed. The existing compiler defers HOTP until all tokens validate.

## Pending combined verification

The designated verifier must exercise actual native expansion and entry
compilation, optional replacement, named/numbered ordering, unknown/unmatched
groups, every dollar token, Unicode/zero-width matches, quantifiers/properties,
parameter injection, terminal escaping, REF/confirmation metadata, HOTP refusal
and shared work/output/match ceilings. Compare the bounded subset with the
pinned official PerformTextTransforms/parameter-parser bodies and retain explicit
differences. Replay fixtures must include the complete new child module without
rewriting its production body. Root runs no product tests, build or formatter.
Real Windows/WebView/input and full SprEngine/.NET compatibility remain open;
no broad TODO is checked from this development commit.
