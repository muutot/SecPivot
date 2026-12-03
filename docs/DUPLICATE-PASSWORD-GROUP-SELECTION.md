# Duplicate-password group selection

Batch 291 adds a read-only selection enhancement to the grouped duplicate report. Right-clicking an entry offers selecting all entries in its duplicate-password group. It uses existing entry menus, selection state and result rows.

`duplicatePasswordGroupIds` copies the sole group containing the entry, refusing ambiguity, duplicate/foreign members and limits beyond 50,000 groups or 100,000 members. It reads only the already admitted private report IDs. The entry menu captures copied group IDs inside a function closure so its Svelte proxy cannot replace raw report identity checks. That closure admits only the same final report owner/body and current source, view, epoch and revision; pending/error and report replacement retire it.

The Page repeats its captured primary, selection Set/version, raw publication/root and busy/reload/close checks. Every group member must remain visible; a missing member refuses the entire selection. After menu close, the dispatcher rebuilds and authorizes the sole enabled direct `select-duplicate-password-group` leaf. It selects the full group in native order, retains the right-clicked primary and clears the range anchor. Selecting alone supports read-only databases, performs no IPC/write and does not open an editor.

Integrated layout batch 292 provides `duplicatePasswordGroupCount` and its bounded optional leaf with a bilingual count label. Ordinary, metadata, browser, pending and stale report menus receive no group plan. Existing entry table/group header/CSS metrics remain unchanged.

Root performed static source and ownership review only. Actual menu/selection/group isolation, stale-report and selection/source ABA, virtual/keyboard/narrow/theme behavior and product/formatter checks belong to the next consolidated batch after frozen274–286. No TODO or acceptance claim changes.
