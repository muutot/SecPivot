# Persistent detail visibility in View

View → Show detail pane now uses the existing general.showDetailOnSelect setting. The menu, toolbar eye button and General toolbar settings therefore share one saved preference. The View checkbox represents that preference even when the selected pane was temporarily collapsed. A successful menu action changes the setting once through appSettings.updateGeneral; it never marks vault content dirty or reads fields.

The unique direct View/toggle-detail leaf follows Show toolbar and precedes Detail pane position. Its bilingual static label and check/eye icons reuse ContextMenu's compact rows. It remains reachable when the toolbar button is pinned or hidden. No CSS, theme token, layout metric, new configuration field or IPC command is introduced.

The Page captures the actual source, SessionViewGuard, native session epoch and root at menu opening. Dispatch requires the same live source plus idle, reload, close, modal and disposal admission. A dedicated raw preference owner changes on every actual boolean publication, including synchronous false → true ABA. Unrelated settings publications preserve the target. One client-untracked subscription rejects late callbacks after cleanup. The complete actual builder must produce one enabled View parent and one checked terminal leaf, then the source is checked again before the settings update. Closing the menu before its captured callback runs retains a valid target.

usePanelLayout remains the visibility owner. Changing the preference re-evaluates the current selection; no selection leaves the actual pane closed, and a later real selection reopens it when enabled. Temporary Collapse/Back changes only layout.detailVisible. Right/bottom placement and independent dimensions remain saved separately. Read-only vaults can change display preferences.

## Official source and differences

The pinned local KeePass2.x-VS2022 source under .workbuddy/todo-verification/xml-official-source exposes MainForm.cs:1098 OnViewShowDetailsView, which inverts Program.Config.MainWindow.EntryView.Show. MainForm_Functions.cs:1778 ShowEntryView updates the menu check, preference and split-pane visibility. AceMainWindow.cs:524 defaults Show to true. SecPivot matches the default and persistent checked View action using its existing setting. Its empty-selection behavior, temporary Collapse/Back, compact responsive pane and source-bound command admission are explicit product differences; this does not claim full WinForms layout equivalence.

## Prepared verification and ownership

Five complete actual-builder/AST groups cover locale/default/checked/icon/capability matrices, exact hierarchy, pinning and canonical overflow groups (the earlier overflow order was superseded by `docs/SETTINGS-TOOLBAR-GROUPING.md`). Six helper/real-client/full-Page groups cover terminal admission, one persisted update, remount, selected/empty/transient state, full source retirement, preference ABA, unrelated publications, one subscription, late disposal and menu-close timing. The real settings service receives only synthetic set_config acknowledgements; the entire usePanelLayout module and actual Page capture/open/dispatch bodies run in the fixture. One native group uses real TempDir ConfigStore old-file load, false/true set/ACK/camelCase disk/fresh reload and full configuration equality with bottom placement and height235.

These eleven frontend and one native groups are preparation counts. Root performed source and static parse review only. The sole verifier owns one later assembled formatter/check/build/frontend/native and actual menu/toolbar/settings/selection acceptance, after the separately frozen Columns/Sorting batch. Existing menu-items tests now check the nested static checkbox. No broad TODO is checked on preparation evidence.

Layout source b444014f21d2da80e744744c158ee8333289bc28 supplies the builder and five groups through cherry-pick -x. Root owns the Page, helper, native fixture, existing assertions and shared reference currency. The protected user files and pnpm lock are preserved during Main integration.
