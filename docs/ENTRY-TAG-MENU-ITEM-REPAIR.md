# Entry tag menu item repair (verification pending)

Source baseline: `f79b462bf7f801dc9cdf02a49e51fb43ff522240`.

The add/remove tag fallback rows introduced in174 omitted the required
`ContextMenuItem.icon` field. `disabled: true` does not exempt a row from the
`id: string`, `label: string` and `icon: IconName` contract declared in
`src/lib/components/ContextMenu.svelte`.

Both `entry-tags-unavailable` and `entry-tags-empty` now use the existing
`filter` icon, matching the tag parents, dynamic tag leaves and toolbar tag
placeholder. Literal assertions keep the icon inside `IconName` when the
conditional fallback array is inferred through a spread.

Static review of the batch additions in `menu-items.ts` found the required
fields present in every remaining parent, leaf and conditional fallback:

| Rows                                                             | Icon              |
| ---------------------------------------------------------------- | ----------------- |
| Entry tag parents and dynamic add/remove leaves                  | `filter`          |
| New Tag leaf                                                     | `plus`            |
| Both repaired entry tag placeholders                             | `filter`          |
| Quick Edit and background-color parents                          | `edit`, `palette` |
| Standard, four preset and custom background-color leaves         | `palette`         |
| Expire Now and Never Expire leaves                               | `clock`           |
| Find by Tag parent, dynamic leaves and empty/refusal placeholder | `filter`          |
| Old-history maintenance leaf                                     | `clock`           |
| Tag-storage repair maintenance leaf                              | `edit`            |

The icon names are declared and rendered by the existing `AppIcon.svelte`.
The theme gate reuses shared MenuItem/AppIcon rendering and adds no CSS, token,
font, dimension or menu surface.

Documentation currency gate: no skill/reference update is needed. The repair
fills an existing required field without changing types, module ownership or
the documented tag-menu pattern. This note records the exact narrow repair.

Only static source review was performed by the repair agent. Tests, type/build
checks, formatting and actual-component evidence are delegated to the sole
batch verifier. No TODO is marked complete by this repair.
