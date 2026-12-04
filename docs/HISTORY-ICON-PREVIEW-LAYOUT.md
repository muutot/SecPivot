# History icon preview layout

`HistoryIconPreview.svelte` accepts only optional built-in `index` and
`imageUrl` props. Its default preview is the existing `keepassIconName(index)`
mapping rendered by `AppIcon` at 12px. A supplied image occupies the same fixed
12-by-12 slot with `object-fit: contain`, empty alt and disabled dragging.
The decorative slot cannot shrink alongside a long history label.

The image is keyed by URL. An error records that failed URL only when both
the captured URL and exact image element are still current. The built-in
fallback remains in the same slot. A different URL can display normally;
late errors from a replaced URL or replaced same-URL image cannot hide the
current preview. There is no retry loop, persistence, command or image logging.

The component introduces no color, theme variable, token spelling, margin,
gap, control or row-height rule. It inherits the surrounding foreground color
through the existing AppIcon. Parent history `read-value` rows retain their
6px gap and 30px minimum control density. Root owns metadata, labels, source
catalog lookup and parent wiring, together with the shared reference updates.
This unit changes only the new component and this document.

The sole verifier should exercise the complete assembled history component:

| Scene | Expected observation |
| --- | --- |
| Built-in / absent image | Indices 0, 48, 68 and undefined use the existing glyph mapping at 12px. |
| Current / historical custom image | Switching values displays the URL resolved from the appropriate captured source map in the same slot. |
| 320px / long labels | Both locales, long custom UUID labels and change badges retain a nonshrinking 12px slot; surrounding text and swap controls remain reachable. |
| Short window | At 320px by 240px, preview/fallback switches preserve row height, and existing modal scrolling keeps footer actions reachable. |
| Themes | Dark, light and custom retain current foreground/icon contrast, spacing and full labels. |
| Broken image | A corrupt image falls back to its built-in index without a browser broken-image placeholder or row shift. |
| Recovery / late failure | After failed URL A, valid URL B displays; delayed A errors cannot hide B. In A/B/A replacement, an error from the old A element cannot hide the new A element. |

The independent worktree starts at Main
`252c16501a8e596aa243ed74d03da2aa90f4d76f`. Source/Git and whitespace review
are the only checks performed here. Product tests, compiler/parser, formatter,
build and rendered UI checks remain in the next latest-Main combination batch.
No existing parent, utility, locale, test body/oracle or TODO is changed.
