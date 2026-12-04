# View language selection (prepared)

More → View → Change language is the first View branch, with fixed 中文 and English choices. It uses existing general.language and the existing settings update queue/native ConfigStore; supported strings/defaults remain en / zh-CN / zh-CN. The current language is checked and selecting it performs no write. Selecting the other language publishes immediately and is preserved by normal settings persistence. Read-only vaults may change this display preference.

Page captures current source/session/epoch/root plus an independent raw language-preference owner when opening More. A client-untracked store subscription retires that owner for each actual language change, including synchronous zh-CN → en → zh-CN ABA, retains it on unrelated publications and refuses callbacks after disposal. The complete actual ContextMenu callback closes the menu then forwards the capture as the eighth dispatcher argument. Capture and dispatch refuse stale source, busy, reload, close, modal and disposal. Dispatch builds the current complete menu, admits one enabled View / Change language branch and the exact two terminal checked choices, then rechecks its capture before one updateGeneral language write.

No new settings schema, command, native language pack or persistence channel is added. No vault contents, credentials or field values enter configuration. The source layout reuses existing ContextMenu cascade, globe/check icons and compact theme metrics; no CSS changes are introduced.

## Official evidence and scope

The pinned KeePass archive's MainForm.Designer.cs places m_menuChangeLanguage first in View. Its complete MainForm.cs OnMenuChangeLanguage handler opens LanguageForm and offers a restart after selection. Source identities and the exact layout ownership are recorded in docs/VIEW-LANGUAGE-MENU-LAYOUT.md. SecPivot's existing immediate bilingual dictionaries are an explicit enhancement. Arbitrary external translation packs and the official restart flow are outside this unit.

## Prepared checks

Three real-builder/AST layout groups and five helper/settings/actual-client/complete-Page/callback groups are prepared. They exercise exact ancestry, strict check state, default capability/busy, toolbar pin/fold/order, current-language no-op, full settings equality, immediate write/remount, read-only display, every captured source retirement, string ABA, unrelated publication, one subscription and late disposal, and menu-construction retirement. Complete production Page functions/effect and the actual callback remain extracted, with synthetic vault/IPC seams.

Two native groups cover existing exact string/default normalization, missing language in old files and real ConfigStore set/ACK/camelCase disk/fresh reload equality. They use disposable synthetic configuration only. These counts are prepared coverage, not execution evidence. Root has only performed static source/AST/Git review; the designated sole verifier owns the assembled latest-Main formatter/check/build/frontend/native and actual menu keyboard/touch/theme/narrow/focus acceptance with persistent details and toolbar visibility. No broad TODO is checked.
