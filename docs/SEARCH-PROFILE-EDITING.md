# Search profile editing136 (bounded composite verified)

Saving a draft with the exact existing trimmed name now replaces that profile
instead of adding an automatically suffixed duplicate. Loading fills the name
input; the button explicitly says Update saved search when that name exists.
Different case remains a different identity, matching the pinned local official
`SearchForm.OnBtnProfileAdd` / `AceSearch.FindProfileIndex` behavior.

`utils/search-profiles.ts` snapshots the complete supported query through the
finite options normalizer and copies field arrays. The dialog rejects blank,
over128-UTF-16-unit or NUL names and invalid keyword/tag/term/regex input before
writing. Unsupported browser native profiles cannot be saved by this dialog.
An existing invalid loaded profile may still be deleted or corrected.

The explicit save note explains that named profiles persist keywords and tags
in app settings. Apply's automatic last-used options still omit those strings.
Save does not apply a filter, and Cancel does not undo an explicit profile save.
Legacy/config duplicate normalization preserves every query with unique suffixes;
only the deliberate dialog save action replaces an existing exact identity.

This adds no settings schema, IPC, vault reads, CSS or theme token. The existing
TextField, compact buttons and settings-note/warn presentation are reused.
Actual dialog save/load/update/delete, invalid/browser refusal, array isolation
and saved-query reload pass in the130–138 composite. Earlier103–129 repeated-name
UI assertions retain their original evidence; deliberate exact-name replacement
is exercised against final source. See NATIVE-ADVANCED-SEARCH-VERIFICATION.md for
counts, original failures and native WebView/full-client limits. No broad TODO
is checked.
