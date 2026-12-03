# Auto-Type literal symbols234 (development, unverified)

The fixed insertion catalog adds eight literal symbols: braces, Ctrl/Shift/Alt
syntax characters, Enter's shorthand and group parentheses. Each is represented
by its native supported single-character escape: `{{}`, `{}}`, `{^}`, `{+}`,
`{%}`, `{~}`, `{(}` and `{)}`. They type the corresponding literal symbol rather
than introducing a placeholder, modifier, Enter key or group. Native support
comes from227–228; this unit adds access through the existing guide.

The literal-symbol category follows characters and precedes timing in the fixed
exported order. There are now14 fixed categories; a safe custom-field catalog
adds its conditional category after fields. Literal items declare parameterKind
none, so the strict builder refuses numeric parameters/nonzero modifier masks.
The dialog's existing none branch hides parameter/modifier controls and reuses
the full-row readonly literal preview. Previously selected modifier choices stay
dormant for the next repeatable token. No new UI controls, CSS or metrics appear.

Preview and explicit insertion use the same fixed item and preserve the real
textarea selection/UTF-8/surrogate bounds. The utility only constructs config
text; it reads no fields and executes no input. Existing value/key/timing and
custom-field categories keep their respective contracts.

Root performed static source/Git review only; delegated combined checks belong
to the next batch after210–230. They must cover all eight literals end-to-end
through native expansion/parse, sequence adjacency/brace boundaries, source
modifier/group escapes, numeric/mask rejection, preview/selection equality and
repeat/literal/custom switching in both locales/themes/narrow windows. No broad
TODO is checked and real platform/input/WebView acceptance remains open.
