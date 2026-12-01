# Auto-Type regex replacement145–146 (bounded composite verified)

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
The bounded syntax is exercised by native tests and40 pinned official vectors.
The entry editor's existing localized conversion hint now also describes the
two/three-parameter replacement, capture syntax and Rust regex limitation. It
adds no control, CSS, theme token or settings preference. Actual long-hint
rendering passes across five themes/two locales/1280-320px in40 mounted scenes.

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

## Bounded combined verification

Three native value groups and two disposable actual-KDBX groups cover optional
replacement, named/numbered ordering, unknown/unmatched groups, dollar tokens,
Unicode/zero-width, quantifiers/properties, injection/terminal escaping,
protected standard/custom/REF metadata, HOTP refusal and shared admission limits.
The corrected replay group compiles key-looking output to terminal text and
executes actual replay with synthetic input seams. Scalar cancellation emits
only the initial emoji, with no key/post calls; replay30/30 passes.

The independent oracle uses complete pinned parameter-parser/PerformTextTransforms
bodies and real .NET Regex.Replace. CompileInternal/TransformContent are literal
identity seams, not full SprEngine. Forty vectors retain35 agreements/five
explicit differences: overflowing numbered token, unterminated braced token,
lookahead, backreference and invalid regex. Official overflow/invalid exceptions
are caught as empty output; native keeps overflow literal or refuses invalid
patterns. Highest translated-number capture, unmatched highest group and
unnamed-before-named ordering verify $+ semantics. Full supplementary Unicode
zero-width and recursive .NET/SprEngine remain open.

Dynamic JavaScript module/fixture/control insertion uses function replacers to
preserve Rust dollar literals. Earlier injection and mistaken sample oracles are
retained. See SEARCH-MENU-REGEX-VERIFICATION.md. Real Windows/WebView/input and
complete process-memory erasure remain open; no broad TODO is checked.
