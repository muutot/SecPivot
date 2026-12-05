# Entry detail compact containment

This CSS unit starts at
`e35bff0a9a2a0d1d9b06fa12821f2f66d5ef2717`. It changes only the scoped style
block in `src/lib/components/EntryDetail.svelte`. Source inspection identifies
four containment gaps; rendered acceptance belongs to the next assembled batch.

| Source gap                                                                                                                                                                                                          | Scoped change                                                                                                                                                                                                                                                          |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `usePanelLayout.detailBounds()` can fit the displayed right pane below the remembered 260px minimum. The header previously kept the title and up to five 26px actions on one nonwrapping line.                      | The header and bounded action group wrap. The title uses a 40px flex basis matching the existing 30px icon plus 10px gap. Actions stay right aligned and keep their 26px nonshrinking controls.                                                                        |
| Arbitrary custom-field names and hints had no break opportunity for long unbroken text. Centered empty-state paragraphs could size beyond their parent.                                                             | Labels and hints allow `overflow-wrap: anywhere`; empty-state paragraphs also have a 100% maximum width. Existing field values, filenames, entry titles and paths retain single-line ellipsis.                                                                         |
| The inline input's fixed 24px height could not adapt to the independently configured password font's metrics.                                                                                                       | The input uses automatic height with the existing 24px minimum. The containing field already has natural height and a 28px minimum.                                                                                                                                    |
| Attachment/history rows had fixed 32px/36px heights and nonwrapping trailing actions. Localized history dates can wrap inside the shrinkable main column, and font metrics or narrow widths can require more space. | Rows retain 32px/36px minimum heights and existing zero vertical padding, 8px gaps, borders and backgrounds. Actions can wrap; text columns use a bounded, font-relative 4em flex basis. History dates and bounded attachment-size text may break inside their column. |

The 4em basis determines where a row may wrap. The text columns still have
`min-width: 0` and `max-width: 100%`. Preview, save,
view, restore and delete controls retain their existing 24px size and source
order. The attachment dropzone and both lists admit shrinkable content. No new
palette literal, semantic token name, font override, control primitive, observer,
setting or viewport breakpoint is introduced. The theme gate reuses the existing
surfaces, borders, radii, typography and focus rules, consistent with the sibling
Clipboard detail/card containment patterns.

The existing complete-pane scroll repair remains intact. `.detail` owns bounded
vertical scrolling, its thin scrollbar and 8px scroll padding. Header and tabs
keep nonshrinking natural height; all four tab controls still wrap. The body and
field list keep natural height and visible overflow. The notes surface retains
its 140px minimum, read/edit behavior, edge margins and internal long-text
scrolling. No competing body/list scroller is added.

Pure byte comparison with `git show` confirms the entire script and markup
before the unique `<style>` marker are unchanged: 55,595 bytes with SHA-256
`65d8ecc00bd5360e84842b967ae29b530335df4f2f381487662b13e29a75c6fb`.
Raw and LF-normalized comparisons both match. Pure string comparison also
confirms the existing semantic-token sequence and 15 complete scroll, notes,
field, URL, copy-button and history-title rules are unchanged. This is source preservation
evidence, not handler, font, geometry or scrolling acceptance. No password,
vault master key, user database, provider or OS clipboard is accessed.

The development agent performs source/Git inspection, the byte comparison and
`git diff --check` only. No formatter, compiler, parser, test, build, preview or
native product command is run. Existing content-scroll, font and component fixtures stay
under Root's ownership. Root integrates this complete commit with
`cherry-pick -x`, updates the shared maintenance/theme references, and assigns
the final combined source to the sole verifier. No broad TODO is checked.

The combined visual continuation should inspect actual right/bottom/mobile
panes at ordinary, fitted narrow and short sizes, including 1280x550, 721x550,
1280x220 and 320x180. Cover all five header actions, all four tabs, long custom
labels and filenames, localized history dates, empty/loading/hint text, default
and largest supported standard/password fonts with differing local metrics,
EN/ZH and dark/light/custom/liquid surfaces. Inspect visible keyboard focus and
the first/last row actions after wrapping, field read/edit transitions, notes
read/edit scrolling and nested attachment/history dialogs. Preserve existing
failure receipts and distinguish synthetic browser acceptance from native
WebView/platform evidence. Run affected fixtures and formatting with the other
integrated features, then build the final combined product once.
