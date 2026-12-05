# LastPass CSV character-choice dialog

Development source, 2026-12-05; assembled product and visual verification is
pending. This source unit is separate from the frozen import/icons/layout v2
and the original queued three-feature LastPass preservation candidate. Root
integration joins the later complete four-feature composition documented in
`LASTPASS-XML-ENTITIES.md`.

LastPassCsvSettingsDialog uses the shared small scrollable ModalShell, Select,
AppIcon and Button. Its only properties are
`onconfirm: (decodeXmlEntities: boolean) => void` and `onclose: () => void`.
The caller owns detection, source/session lifetime, cancellation, repeated
submission admission and actual CSV transformation. The dialog receives no
filename, row, header, credential or chosen-file text.

Each keyed component mount starts with the literal option. The second option
explicitly selects older LastPass Chrome-export decoding; confirmation returns
true only for that option. Cancel, header close and unconsumed Escape call the
same onclose callback. No application preference or source data is persisted.
The seven new English and Chinese keys explain the detected entity spelling,
literal default, exact `&lt;`, `&gt;`, `&amp;` conversion scope and Import action.
All other entity spellings are described as literal; this is not general HTML
or numeric-entity decoding.

The theme-token gate reuses the existing ModalShell surface/size/scroll/focus
ownership and Select/Button chrome. Local styles supply only a stacked control,
10px/6px spacing, zero minimum width, an explicit full-width Select through its
className API, and wrapping metadata. Existing `--font-size-secondary`,
`--text-secondary` and `--text-muted` variables match the semantic reference;
there are no color literals, new variables, font stacks or child-control chrome
rules. The shared footer already wraps whole buttons. The modal body and outer
short-window fallback remain authoritative; the Select's viewport portal,
keyboard handling and parent-scroll retirement are unchanged.

All shared component, Page, parser, service, settings/schema, reference and TODO
files remain outside this agent's source ownership. The original locale files
are recovered byte-for-byte by removing only the seven added key/value entries;
no existing translation is replaced. The focused document records the new
component boundary; Root updates shared theme/structure currency while
integrating the complete source commit with `git cherry-pick -x`.

No CSS-mirroring tests were added. Source and builtin byte comparisons were
reviewed without tests, compiler, formatter, npm/Cargo command, build, native UI
or browser execution. The sole verification agent accepts the combined later
implementation. Its actual component/parent checks should cover both locales,
light/dark/custom/liquid themes, 320px narrow and very short windows, configured
large fonts, default/changed choice, Cancel/header-close/Escape, Select keyboard
and focus return, keyed reopening, and parent source/session retirement. This
source-only review does not claim those interactions have executed or close a
broad TODO.
