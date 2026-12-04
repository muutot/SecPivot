# History icon preview layout

`HistoryIconPreview.svelte` accepts optional built-in `index`, `imageUrl` and
`size?: 12 | 16` props. Size defaults to 12, so existing history version rows
retain the existing `keepassIconName(index)` mapping rendered by `AppIcon` at
12px. A supplied image occupies the same fixed square slot with
`object-fit: contain`, empty alt and disabled dragging. The decorative slot
cannot shrink alongside a long history label.

History event rows pass `size={16}` through the shared component; both the
image and built-in fallback fill the existing 16-by-16 event column. See
`HISTORY-EVENT-ICON-PREVIEW.md` for this subsequent integration unit.

The image is keyed by URL. An error records that failed URL only when both
the captured URL and exact image element are still current. The built-in
fallback remains in the same slot. A different URL can display normally;
late errors from a replaced URL or replaced same-URL image cannot hide the
current preview. There is no retry loop, persistence, command or image logging.

The component introduces no color, theme variable, token spelling, margin,
gap, control or row-height rule. It inherits the surrounding foreground color
through the existing AppIcon. Parent history `read-value` rows retain their
6px gap and 30px minimum control density. Root owns metadata, labels, source
catalog lookup and history version wiring, together with the shared reference
updates. The subsequent event integration only replaces the event icon child
and removes its unused raw-image rule; event row geometry remains unchanged.

The sole verifier should exercise the complete assembled history component:

| Scene                             | Expected observation                                                                                                                                           |
| --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Built-in / absent image           | Indices 0, 48, 68 and undefined use the existing glyph mapping at 12px.                                                                                        |
| Current / historical custom image | Switching values displays the URL resolved from the appropriate captured source map in the same slot.                                                          |
| 320px / long labels               | Both locales, long custom UUID labels and change badges retain a nonshrinking 12px slot; surrounding text and swap controls remain reachable.                  |
| Short window                      | At 320px by 240px, preview/fallback switches preserve row height, and existing modal scrolling keeps footer actions reachable.                                 |
| Themes                            | Dark, light and custom retain current foreground/icon contrast, spacing and full labels.                                                                       |
| Broken image                      | A corrupt image falls back to its built-in index without a browser broken-image placeholder or row shift.                                                      |
| Recovery / late failure           | After failed URL A, valid URL B displays; delayed A errors cannot hide B. In A/B/A replacement, an error from the old A element cannot hide the new A element. |

The original 12px preview unit started at Main
`252c16501a8e596aa243ed74d03da2aa90f4d76f`. The event-size extension starts at
Main `76a389090fc22045b86fb39f6ea75f5b11d70717`. Source/Git and whitespace
review are the only checks performed in these independent units. Product tests,
compiler/parser, formatter, build and rendered UI checks remain in the next
latest-Main combination batch. The extension preserves all six original event
fixture groups and only updates their icon wiring assertion. Utilities, locale
and TODO remain unchanged.
