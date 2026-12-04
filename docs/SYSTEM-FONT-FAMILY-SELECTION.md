# Installed font-family selection (prepared)

The existing local-name settings accept a manually entered family for standard,
password and attachment fonts. This development adds explicit selection from
the current Windows GDI-visible installed families, complementing the inspected
official FontControlGroup's system FontDialog. It retains the existing Apply
transaction and compact settings language. Other platforms keep manual names;
installed-font enumeration on macOS/Linux/Android and full FontDialog/AceFont
parity remain separate work.

`commands/system_fonts.rs` exposes the no-argument
`list_system_font_families` command. Windows returns a complete array of family
names; unsupported platforms return null. A blank LOGFONTW with DEFAULT_CHARSET
and EnumFontFamiliesExW enumerates GDI families across scripts. Exact duplicate
names collapse; vertical aliases prefixed by @ are omitted because their normal
family is enumerated separately. The existing native local-name normalizer is
reused without changing its body or configuration behavior. No font paths, font
bytes, scripts, passwords, vault metadata or master keys enter the result.

Enumeration owns a screen DC entirely on one blocking worker, releases it on
every result and rejects concurrent enumeration. The callback and context
remain synchronous under EnumFontFamiliesExW; the context pointer is never
retained. Callback panic cannot unwind through the FFI boundary. Malformed UTF-16,
missing termination, inadmissible names and exceeded budgets reject the entire
result. Limits are 4,096 distinct admitted families and 65,536 callbacks. The
five-second limit is checked at callbacks; it does not promise interruption of
a hung operating-system API before its next callback. Failure never publishes a
partial catalog or holds presentation settings open.

The already locked windows-sys 0.59 package gains its Win32_Graphics_Gdi feature.
Its actual registry source supplies LOGFONTW/FONTENUMPROCW signatures. No package
version or lockfile changes. Portable tests compile the catalog admission code;
the GDI binding and worker are Windows-only, with unsupported results elsewhere.

`services/system-font-families.ts` owns the IPC boundary.
`getSystemFontFamiliesSupport` is a synchronous Windows Tauri desktop visibility
hint; the native null result remains authoritative if the hint is inaccurate.
`loadSystemFontFamilies` runs only on explicit selection, admits the entire
response and returns a readonly frozen sorted array. It accepts null for
unsupported, including browser/mobile without invoking native code. A malformed
or oversized result throws instead of silently dropping names. No persistent or
cross-dialog catalog cache is created; reopening queries the current system.

The complete layout commit is
`ae213c56fdf2e38c4416de3ad674b9179db4e2e5`: FontFamilySettings,
SystemFontFamilyDialog, its focused complete-script fixture and
docs/SYSTEM-FONT-FAMILY-LAYOUT.md. The custom-family
Apply row gains an installed-font chooser. Search and 48-row pages keep a bounded
DOM and complete accessible names. Choosing fills the parent draft only; the
existing Apply saves. Cancel preserves the previous draft and writes nothing.
Parent source-pair and dialog lifecycle ownership reject stale results, selected
names and close callbacks after Reset, kind/source changes, disable or disposal.
An equal family/name pair during size/style updates retains the draft and dialog.
Generic loading/empty/unsupported/failure text never reflects a native exception.
The complete sample continuation is
`1fe1f066c72d8a5d352ceb8aa06a87a146d2b098`. It uses only fixed translated text
and the existing
quoted local-family CSS helper. Its caption retains the interface font; the
sample does not load font resources or change a saved font.

The existing seven complete FontFamilySettings/parent fixture bodies retain
their original assertions. Both generated-module adapters resolve the new
system-font service through its actual module namespace, with the imported
host settings service destroyed after the file. This connects the complete
production scripts without replacing catalog behavior with a successful stub.
Execution remains assigned to the later sole-verifier composition.

Three frontend groups are prepared for whole-response validation, unsupported
platform refusal/no writes, and explicit IPC without cache/partial success or
settings changes. Native groups cover Unicode/duplicates/vertical aliases and
malformed/limit refusal; a third Windows group executes the actual names-only
enumerator. Root performs source/Git/static syntax review only. The sole verifier
accepts this later assembled batch after the already frozen size/all-style
milestone; this source is not injected into that earlier build or receipt.

Shared references, exact command registration, locale keys and native/frontend
contracts join complete English gitmoji commits, integrated to Main with
`git cherry-pick -x`. Main's original four path differences and untracked lockfile
are preserved. No broad TODO is checked from prepared fixtures or a Windows-only
implementation.
