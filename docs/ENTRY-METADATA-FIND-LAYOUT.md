# Entry metadata Find menu layout

The toolbar's existing Search submenu contains two new fixed direct leaves,
immediately after `search-expiry` and before `search-tags`:

- `find-last-modified` uses `entryReportFind.lastModified` and the existing
  `clock` icon.
- `find-large-entries` uses `entryReportFind.large` and the existing `database`
  icon.

The existing expiry and tag separators retain their positions. Other search
actions, profiles, toolbar order and overflow filtering remain unchanged. This
adds two child rows to Search and no top-level row or setting. ContextMenu's
existing cascade, focus, scrolling, spacing and theme tokens are reused without
CSS or markup changes.

## Builder inputs and admission

`ToolbarMenuInput` adds three optional inputs:

- `canFindLastModified`, default `false`.
- `canFindLargeEntries`, default `false`.
- `selectedEntryReport`, default `null`, with the union
  `"lastModified" | "large" | null`.

The first leaf is disabled by `!canSearch || busy || !canFindLastModified`; the
second by `!canSearch || busy || !canFindLargeEntries`. Their checkmarks follow
only their corresponding `selectedEntryReport` kind. Neither capability
defaults to desktop availability or implies a writable database.

The primary agent supplies the metadata-only snapshot sorting helper, captured
Page sources, mutually exclusive filters, temporary modification/size columns,
bilingual labels and shared references. Page authorizes the exact enabled
Search parent and direct terminal leaf before activating the selected report.
The menu builder performs no metadata read, sort, persistence or IPC.

## Integration and verification boundary

The layout commit owns only `src/lib/utils/menu-items.ts` and this document.
Both icons already exist in the baseline AppIcon `IconName` union. The primary
agent selected `clock` for modification time and will temporarily expose the
existing modification/size columns in its metadata view. Shared references and
labels are updated in that assembled commit.

On 2026-12-04, the change received static source and staged-diff review plus Git
whitespace checks. No product test, check, build, formatter or renderer ran on
the layout agent. The sole verifier owns combined type, behavior, keyboard,
theme and narrow-window acceptance after integration. Original 257–273 failed
gate evidence and its affected fixture continuations remain separate; this
layout does not request a replacement build or full verify and closes no TODO.
