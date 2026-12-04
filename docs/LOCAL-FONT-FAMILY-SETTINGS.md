# Local font family settings

Standard, password and text-attachment fonts now accept a named local family in
addition to the existing four presets. The shared settings control provides a
local draft and explicit Apply. Selecting a preset preserves the named choice;
reset clears that font's name independently. The existing compact size limits,
weight, italic, disabled-override and word-wrap behavior continue to apply.

## Settings and rendering

`DataEditorFont` and `DisplayFont` add `family: "custom"` and
`customFamily: string`, defaulting to an empty name. Both Rust structs have
container defaults, so old configuration files retain their existing choices.
The ordinary settings persistence and document subscription carry the new field;
there is no new command, credential field or font download.

`utils/local-font-family.ts` bounds raw names to 128 UTF-16 code units, rejects
C0/C1 controls, line/paragraph separators and unpaired surrogate code units, and
trims ECMAScript whitespace. Blank names are a valid saved state, but Apply
requires a nonblank name. Rust uses the same UTF-16 limit, rejection rules and
trim set; Rust strings cannot contain unpaired surrogates. Invalid frontend
updates retain a normalized caller fallback; native invalid string contents
reset to an empty name. Wrong JSON types remain serde errors.

Rendering escapes backslashes and quotes, then places the entire name inside one
CSS quoted family followed by `system-ui, sans-serif`. Commas, semicolons and
URL-shaped names remain part of that single family name. Font family settings
cannot introduce CSS declarations or load a URL. Missing installed families use
the system fallback. Empty or disabled overrides remove the named-family token.
Attachment preview passes both family and name to the same resolver and leaves
the preview text, attachment bytes and external editor contract intact.

## Prepared evidence

The original display-font test groups retain their full behavior assertions;
their expected default/fixture objects include the new empty-name field. An
additional group exercises actual saved settings reload, document bootstrap,
independent named families and reset. Four complete helper/application groups
cover Unicode/UTF-16 boundaries, malformed input, quoted CSS values, normalized
fallbacks and stale-token removal. Three native groups cover old configuration,
strict serde types, the matching Unicode corpus and actual ConfigStore save/load,
disable/reset and neighboring settings preservation.

The independent layout agent also prepares five complete shared-control script
groups for draft/apply/invalid/replacement/disposal behavior. Explicit parent
Reset and kind keys, real mounted lifecycle and rendered layout still need
combined acceptance. See `LOCAL-FONT-FAMILY-LAYOUT.md`.

Root prepared these fixtures and reviewed source/Git changes without running
product checks. The sole verifier will execute them in a later combined batch,
including actual shared controls, three themes, both languages and narrow
windows. This feature is outside the frozen template and history batches.
Installed-font enumeration, point/unit/DPI conversion, underline/strikeout,
full AceFont serialization and real native WebView/mobile glyph availability
remain separate work. No broad TODO is checked.
