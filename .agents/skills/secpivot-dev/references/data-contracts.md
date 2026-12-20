G4 URL acceptance is sealed in docs/AUTOTYPE-URL-VERIFICATION-20261207.md.
Root independently audits all114 new artifacts, exact G3 root references and
1556 frozen Git blobs before complete report cherry-pick -x. Native1692
composed passes/four ignored and399 comparisons retain original failures and
explicit compatibility refusals; no successful scope or build is repeated.
The next assembled Main includes four URL units14 prepared groups and compact
Auto-Type settings layout. The sole verifier owns their unified official/native/
frontend/actual-layout/format acceptance and one new build. Independent repair
owns actual failures; Root develops/reviews/integrates and no broad TODO is closed.

Final import/custom-icon acceptance is sealed in
docs/ATOMIC-IMPORT-ICONS-VERIFICATION-20261207.md. All29 canonical stages
have composed passing evidence:1830 distinct frontend groups, actual full
Rust1680PASS/four ignored plus ACL2,110 canonical browser PNGs and one
final86-output frontend build. Original REDs and affected continuations remain.
Root independently audited all628 ledger artifacts,65 dependency manifests,
227 unchanged closure inputs and the complete source/archive/output hashes
before complete report24cfa015 integration through cherry-pick -x.
Later literal/FTP/file URL units are outside that freeze and require the sole
verifier next composed acceptance. No broad TODO is checked.

Native Page imports now use optional IoHost.importGroupPaths and GroupPathImportInput{groupParts,entry} with main-only import_entries_with_group_paths({sessionId,inputs,expectedRevision,token})->VaultState. Explicit source paths preserve exact names; the LastPass CSV mapper splits backslashes and omits only empty segments without trimming source names. Generic paths retain normalization. One shared candidate publishes groups/entries together with bounded admission and full snapshot rollback; legacy/browser host fallback retains its resolver and name trimming. See docs/GROUP-PATH-ATOMIC-IMPORT.md; later combined acceptance is pending.

Common WMF admission adds the complete18-byte META_ROUNDRECT with signed parameter order, positive bounded corner/rectangle dimensions and32 work units. Ordinary frame observation treats it as a drawing primitive before native decode. Renderer/IPC/import-preview-export contracts remain unchanged. See docs/CUSTOM-ICON-WMF-ROUNDRECT.md; later combined acceptance is pending.

Common WMF admission now accepts `META_CREATEPATTERNBRUSH` using the Windows GDI/GDI+ pattern offset42 layout with1-plane/1-bit DDB fields, aligned even row bytes, exact WidthBytes*Height payload, bounded tile pixels and existing object/work limits. Its1/0 pattern bits use current background/text colors without palette isolation. The exact empty `META_SETRELABS` record is also admitted as a no-op. Renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-CREATEPATTERNBRUSH.md; prepared tests await the sole verifier.

Common WMF admission now accepts exact no-bitmap `META_BITBLT` and `META_STRETCHBLT` layouts only for `BLACKNESS` and `WHITENESS`, with positive bounded destination dimensions, signed 16-bit positions and four primitive-work units per rectangle. Embedded bitmap forms, other ROPS and encoded high-byte variants refuse. Both participate in stable ordinary-WMF frame observation; renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-CONSTANT-BLT.md; prepared tests await the sole verifier.

Common WMF admission now accepts exact 24-byte no-DIB `META_DIBBITBLT` and 28-byte no-DIB `META_DIBSTRETCHBLT` layouts only for `BLACKNESS` and `WHITENESS`, with signed 16-bit positions, positive bounded destination dimensions and four primitive-work units per rectangle. Embedded DIB forms keep their existing bounded SRCCOPY admission; other ROPS, extended constant-ROP forms and encoded high-byte variants refuse. Both participate in stable ordinary-WMF frame observation; renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-CONSTANT-DIB-BLT.md; prepared tests await the sole verifier.

Common WMF embedded-DIB SRCCOPY transfers now also accept 4-bit and 8-bit BI_RGB indexed DIBs with complete 16/256-entry inline palettes on `META_DIBBITBLT`, `META_STRETCHDIB`, `META_DIBSTRETCHBLT` and `META_SETDIBTODEV`. Palette entries must be `0x00RRGGBB`, `biClrUsed` is zero or the exact entry count, and the record retains its existing orientation, frame and full-DIB pixel-work rules; `META_SETDIBTODEV` also uses the bounded source regions below. The 1-bit form is admitted only for `META_SETDIBTODEV`, where GDI and GDI+ private-memory pixels match; 1-bit raster transfers on the other three records stay refused because GDI+ interpolates boundary colors. Renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-INDEXED-DIB.md; prepared tests await the sole verifier.

`META_SETDIBTODEV` now also accepts 16-bit and 32-bit BI_RGB DIBs and top-down rows at every admitted depth. Direct-color headers require zero `biClrUsed`, exact four-byte-aligned rows, zero or exact `biSizeImage`, planes one, BI_RGB compression and no trailing bytes; 16-bit rows use 5-5-5 colors and 32-bit reserved octets are ignored as alpha on both GDI and GDI+ playback. The other three WMF DIB transfers retain their narrower depth gates because GDI+ skipped 16/32-bit sources. Renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-DIRECT-COLOR-DIB.md; prepared tests await the sole verifier.

`META_SETDIBTODEV` now admits bounded scan bands and horizontal source crops across 1/4/8/16/24/32-bit DIBs: `ColorUsage`, `StartScan` and `yDib` stay zero; `ScanCount` equals `Height` in `1..=abs(DIB height)`; and a positive `Width` stays within the DIB from nonnegative `xDib`. Bottom-up DIBs select their bottommost logical rows while top-down DIBs select their topmost rows, both drawn top-to-bottom from `yDest`; selected columns start at `xDest`. Destination coordinates retain the full signed 16-bit range and work still charges every pixel in the full DIB. Live GDI/GDI+ private-memory probes matched exactly across all six depths and both orientations, including one-to-four-row bands, full-height horizontal crops and right-edge crops; nonzero scan origin/row, zero or out-of-bounds regions and mismatched `ScanCount`/`Height` refuse. Renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-SETDIBTODEV.md; prepared tests await the sole verifier.

Common WMF `META_EXTTEXTOUT` now also accepts its optional `Dx` advance array: after the exact string and optional alignment byte, the record either ends immediately or contains exactly `StringLength` signed 16-bit advances. Every signed 16-bit value is valid, while incomplete, extra or trailing arrays refuse; rectangle/options/text rules and ordinary-WMF frame observation remain unchanged. The existing eight-plus-four-per-character work charge covers the per-character advance and does not change aggregate or joint limits. Live GDI and GDI+ private-memory probes matched exactly for odd/even/single-character strings, positive/negative/endpoint advances and opaque/clipped rectangle options. Renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-TEXT-DX.md; prepared tests await the sole verifier.

Common WMF admission now also accepts `META_ANIMATEPALETTE` (`0x0436`) using the same exact `10 + 4n` Palette Object layout as `META_SETPALENTRIES`: a selected custom palette is required, the count is `1..=1024`, `Start + count` must fit the current palette extent and each updated entry costs one primitive-work unit. Entry bytes, including flag bytes, stay opaque; the currently admitted drawing records do not observe palette entries and decoded pixels remain unchanged. Placeable and recorded-frame WMF share the check; renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-PALETTE-STATE.md; prepared tests await the sole verifier.

Common WMF admission now accepts a closed `META_ESCAPE` (`0x0626`) allowlist with the exact `10 + ByteCount` layout: `MFCOMMENT` (15) with opaque even byte payloads, `GETSCALINGFACTOR` (14) with an empty payload and fixed two-byte `QUERYESCSUPPORT` (8), `SETCOPYCOUNT` (17), `SETLINECAP` (21), `SETLINEJOIN` (22), `SETMITERLIMIT` (23), `SETDIBSCALING` (32), `EPSPRINTING` (33), `POSTSCRIPT_IGNORE` (38) and `MOUSETRAILS` (39). Live GDI and GDI+ private-memory playback are byte-identical with these records and they charge no primitive work; drawing, device, path, banding and unknown escapes still refuse. Placeable and recorded-frame WMF share the check; renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-WMF-ESCAPE.md; prepared tests await the sole verifier.

Standard 1PIF openContents.faveIndex now maps numeric zero/nonzero into the existing optional favorite; absent/null stays absent and explicit malformed standard flags refuse all rows. OpVault overview records do not infer this metadata. Native plan/legacy wire/publisher contracts stay unchanged; protected Source Item remains exact. See docs/ONEPIF-FAVORITE-METADATA.md; assembled acceptance is pending.

Custom-icon content recognition now includes ordinary WMF type1/2/header9/version0100 or0300, followed by explicit anisotropic mode/origin/positive extent and stable drawing-frame admission. The complete original WMF standard-header/record/object/EOF/work gates are shared. Windows uses one logical unit per 96-DPI pixel in the private decoded canvas, preserving existing import/preview/export policies; no physical-size inference, IPC/schema/persistence or picker change. See docs/CUSTOM-ICON-ORDINARY-WMF.md; later combined acceptance is pending.

`EMR_SETDIBITSTODEVICE` now admits bounded initial scan bands and horizontal source crops for its 1/4/8/16/24/32-bit BI_RGB DIBs: `ySrc` and `iStartScan` remain zero, `xSrc` is nonnegative, `cxSrc`/`cySrc` are positive, `xSrc + cxSrc` fits the DIB width, `cySrc` fits its absolute height, and `cScans` equals `cySrc`. Bottom-up DIBs select their bottommost logical rows while top-down DIBs select their topmost rows, both drawn top-to-bottom from `yDest`; selected columns map 1:1 from `xSrc` to `xDest`. Destination coordinates retain the bounded EMF range, work charges the full DIB, and zero, out-of-bounds or mismatched regions plus nonzero row/scan origins refuse. Windows GDI and GDI+ private-memory probes matched for admitted bands and crops, while mismatched `cScans` exposed a top-down difference. Renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-EMF-SETDIBITSTODEVICE.md; prepared tests await the sole verifier.

`EMR_SETDIBITSTODEVICE` depth and palette contract: `offBmiSrc == 76`, `cbBmiSrc >= 40`, `offBitsSrc == 76 + cbBmiSrc`, `UsageSrc == 0`, and the 40-byte `BitmapInfoHeader` has one plane, `BI_RGB`, zero `biClrImportant`, positive width, nonzero signed height, and `ImageSize` zero or the exact padded byte count. Indexed 1/4/8-bit forms require the complete inline 2/16/256-entry palette with `cbBmiSrc == 40 + 4 * entries`, `biClrUsed` zero or the full entry count, and every entry 0x00RRGGBB. Direct 16/24/32-bit forms require `biClrUsed == 0`, `cbBmiSrc == 40` and no color table; 16-bit is 5-5-5, 24-bit is packed with four-byte padding, and 32-bit reserved source bytes are ignored so pixels stay opaque. `cbBitsSrc` equals the full padded pixel byte count and the record ends exactly at `offBitsSrc + cbBitsSrc`. A 45-case Windows GDI/GDI+ probe covering all six depths, both orientations, full images, two-row bands, 2x2 crops, zero/full `biClrUsed`, zero/exact `ImageSize` and 32-bit reserved bytes 0x00/0x40/0x80 matched with zero differing pixels and maximum channel delta. Compressed/bitfield DIBs, non-40-byte headers, other depths, partial/noncanonical palettes, missing bytes and trailing data refuse. See docs/CUSTOM-ICON-EMF-SETDIBITSTODEVICE.md; prepared tests await the sole verifier.

`EMR_STRETCHBLT` and `EMR_STRETCHDIBITS` source-row parity is now explicit: two 72-case Windows GDI/GDI+ probes on 4x8 24-bit DIBs showed all 36 bottom-up bands match, while top-down bands agree only when vertically centered for `EMR_STRETCHBLT` (`2 * ySrc + cySrc == DIB height`) and only when `ySrc > 0` or the band covers the full height for `EMR_STRETCHDIBITS`. Asymmetric top-down `EMR_STRETCHBLT` bands and `ySrc == 0` partial `EMR_STRETCHDIBITS` bands now refuse; full-height and centered sources, bottom-up bands, work/limits and renderer contracts remain unchanged. See docs/CUSTOM-ICON-EMF-STRETCHBLT.md and docs/CUSTOM-ICON-EMF-STRETCHDIBITS.md; prepared tests await the sole verifier.

`EMR_STRETCHDIBITS` now admits 4/8-bit indexed and 24/32-bit BI_RGB sources: `offBmiSrc == 80`, `cbBmiSrc >= 40`, `offBitsSrc == 80 + cbBmiSrc`, `UsageSrc == 0`, `BitBltRasterOperation == SRCCOPY`, and the 40-byte `BitmapInfoHeader` has one plane, `BI_RGB`, zero `biClrImportant`, positive width, nonzero signed height and `ImageSize` zero or exact padded bytes. Indexed forms require the complete inline 16/256-entry palette with `cbBmiSrc == 40 + 4 * entries`, `biClrUsed` zero or the full entry count, and every entry `0x00RRGGBB`. Direct 24/32-bit forms require `biClrUsed == 0`, `cbBmiSrc == 40` and no palette; 32-bit reserved octets are ignored so pixels stay opaque. `cbBitsSrc` equals the padded pixel bytes and the record ends exactly at `offBitsSrc + cbBitsSrc`; 1-bit and 16-bit sources refuse because Windows GDI and GDI+ pixels differ. The existing top-down rule (`ySrc > 0` or full height), 1:1 source-rectangle bound and full-DIB work charge remain. A 282-case Windows probe over all four depths, both orientations, every admitted 4x8 `ySrc`/`cySrc` pair with alternating full/cropped horizontal bands, zero/full `biClrUsed`, zero/exact `ImageSize`, and 32-bit reserved 0x00/0x40/0x80 matched every pixel with zero channel delta; a separate 57-case probe exposed the 1/16-bit mismatches. See docs/CUSTOM-ICON-EMF-STRETCHDIBITS.md; prepared tests await the sole verifier.

`EMR_BITBLT` and `EMR_STRETCHBLT` use the same 4/8/24/32-bit DIB contract as `EMR_STRETCHDIBITS`: one-plane `BI_RGB`, positive width, nonzero signed height, zero `biClrImportant`, `ImageSize` zero or exact padded bytes, complete inline 16/256-entry `0x00RRGGBB` palettes with `biClrUsed` zero/full for 4/8-bit, and no palette with `biClrUsed == 0` for 24/32-bit. 32-bit reserved octets stay opaque; 1-bit and 16-bit sources refuse. Headers begin at fixed offsets 100 (EMR_BITBLT) and 108 (EMR_STRETCHBLT), with `cbBmiSrc == 40 + 4 * entries`, `offBitsSrc == header + cbBmiSrc`, `cbBitsSrc == padded pixel bytes` and an exact record end. Existing identity-transform, SRCCOPY, background-color, `UsageSrc == 0` and orientation/crop rules remain: EMR_BITBLT allows only full-height horizontal crops; EMR_STRETCHBLT permits 1:1 rectangles whose top-down bands are vertically centered; both charge the full DIB pixel count. An 80-case Windows GDI/GDI+ probe covering both records, all four depths, both orientations, full/horizontal/centered crops, zero/full `biClrUsed`, zero/exact `ImageSize`, and 32-bit reserved 0x00/0x40/0x80 matched every pixel with zero channel delta. See docs/CUSTOM-ICON-EMF-BITBLT.md and docs/CUSTOM-ICON-EMF-STRETCHBLT.md; prepared tests await the sole verifier.

Common EMF admission now accepts a closed playback-neutral escape allowlist on `EMR_DRAWESCAPE` (105), `EMR_EXTESCAPE` (106) and `EMR_NAMEDESCAPE` (110): function ids `QUERYESCSUPPORT` (8), `GETSCALINGFACTOR` (14), `MFCOMMENT` (15), `SETCOPYCOUNT` (17), `SETLINECAP` (21), `SETLINEJOIN` (22), `SETMITERLIMIT` (23), `SETDIBSCALING` (32), `EPSPRINTING` (33), `POSTSCRIPT_IGNORE` (38) and `MOUSETRAILS` (39), with opaque payloads up to 65,535 bytes and four-byte alignment padding ignored. Named escapes require an even non-empty NUL-terminated UTF-16LE driver name of 4..=65,535 bytes without control characters or unpaired surrogates; unknown functions, truncated or mismatched records and open path brackets refuse. `EMR_COLORCORRECTPALETTE` (111) requires the exact 24-byte record, an existing logical palette object and an in-range `nFirstEntry + nPalEntries` inside its current entry count (zero entries allowed, reserved field ignored); it charges one primitive-work unit per corrected entry and shares the existing monochrome-pattern-brush isolation. Live GDI+ private-memory playback and GDI `PlayEnhMetaFile` probes produced control-identical pixels for draw/ext escapes and named escapes with WINSPOOL, PSCRIPT5.DLL and NO_SUCH_DRIVER drivers, and GDI+ ignored admitted palette corrections; `EMR_MASKBLT` remains refused after a GDI/GDI+ pixel mismatch. Renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-EMF-ESCAPES.md and docs/CUSTOM-ICON-EMF-COLOR-CORRECT-PALETTE.md; prepared tests await the sole verifier.

Bounded EMF text payload placement now admits arbitrary disjoint string and advance arrays in `EMR_EXTTEXTOUTA/W` and `EMR_POLYTEXTOUTA/W`: each `offString`/`offDx` must start at or after the fixed 76-byte prefix or complete `40 + 40n` `EmrText` table, satisfy existing alignment, remain inside the record and define nonempty pairwise-disjoint regions; unconstrained UndefinedSpace gaps and trailing bytes are ignored. Existing string, advance, count, option, rectangle and work rules remain unchanged. A Windows private-memory test reorders and gaps both records with trailing bytes and requires canonical pixel equality. Renderer, IPC, picker and persistence contracts remain unchanged. See docs/CUSTOM-ICON-EMF-TEXT-PLACEMENT.md; prepared tests await the sole verifier.

CsvImportOptions.lastPassXmlEntities is a source-local strict boolean choice with literal default. Chosen isolated LastPass cells use exact ordered lt/gt/amp replacement; changed mapped-only rows also retain protected pre-conversion {columns,cells}, and Source Note remains original. io.csvToImportEntries accepts optional options; chooseLastPassCsvDecoding sends only view/current callback to optional IoHost.requestLastPassCsvSettings. importTextFile has an optional async prepare stage with progress suspension, cancellation and repeated activity guards. Native bulk/schema/config contracts stay unchanged. See docs/LASTPASS-XML-ENTITIES.md; fifteen complete prepared groups await the sole verifier.

The isolated complete LastPass dialect preserves every unselected column as protected customFields and adds decoded {columns,cells} in protected LastPass Source Row only when needed. Actual selected mapper indices retain canonical precedence; duplicate/unnamed/trailing/missing values and secure-note collisions retain identity. Header/cells and total custom fields are bounded to4096, archived raw text to1048576 UTF-16 units and added source-column names/values to8388608 across the document. Existing bulk IPC is unchanged. See docs/LASTPASS-SOURCE-COLUMNS.md; six prepared groups await later combined acceptance.

Historical LastPass group-path stage, superseded for the native Page host by the atomic import contract above: optional groupParts splits backslashes while retaining literal slashes within names. io snapshots source strings/segment arrays and typed JSON cache identities before async creates; the legacy/browser resolver accepts copied explicit parts or the original legacy path and retains trim/empty omission with group-then-entry publication. groupParts does not enter legacy import_entries IPC; it now enters native import_entries_with_group_paths with exact mapper names. See docs/LASTPASS-GROUP-PATHS.md and docs/GROUP-PATH-ATOMIC-IMPORT.md; later combined validation remains pending.

LastPass secure-note CSV rows now prepare optional protected customFields in csv.ts and retain them in io.csvToImportEntries. Exact source-header/sentinel gates isolate the dialect; complete Source Note and duplicate-safe parsed blocks are protected, Password uses the first exact alias only when the outer value is empty, and resource failures translate through content-free CsvParseError. The shared synthetic wire binds frontend IPC and two native KDBX/invalid-batch groups. See docs/LASTPASS-SECURE-NOTES.md; later composed verification is pending.

LastPass CSV adds fav→favorite to the existing csv.ts HEADER_ALIASES. Named flags use the existing strict1/true,0/false,empty-absent contract and canonical Favorite retains priority. csvToImportEntries and the unchanged native bulk publisher carry the metadata; two mapper/one complete wire groups are prepared with all original bodies intact. See docs/LASTPASS-CSV-FAVORITE.md; later combined sole-verifier acceptance remains pending.

Native 1PIF file import now sends only {sessionId,path,fileName,targetGroupUuid,progress?} to import_1pif_file and returns {state,counts:{items}}. A single bounded native reader/parser captures target/native lifetime before I/O and resolves the originating session at completion; parked origins are updated, closed/reopened/replaced ones reject old plans. The existing complete parser feeds owned native inputs with preserved protection/raw source fields, then the atomic entry publisher inserts flat into the captured group without group IPC or automatic save. Zeroizing read bytes, original row Drop and native plan Drop own local text cleanup. UTF-8/8MiB/8192records/262144tokens/depth<64 plus4096fields per item/65536aggregate/64MiB mapped text bound admission. Legacy parse_1pif remains a compatibility command. See docs/ONEPIF-NATIVE-IMPORT.md; prepared complete fixtures await the later sole-verifier composition.

Native 1PUX website mapping preserves existing protected URL/Label/primary behavior and adds protected Source/Metadata per overview.urls occurrence. Source records complete account/vault/item/website array positions; Metadata uses the existing Zeroizing protected JSON serializer. At most128 occurrences per entry precede expansion, plus existing aggregate budgets. Complete native archives/publication and IPC remain unchanged; no absent or unknown matching policy is inferred. See docs/ONEPUX-WEBSITE-METADATA.md; three prepared native groups await later assembled acceptance.

custom_icon_metafile_supported() -> bool reports the compiled Windows GDI+ branch without vault access; io.ts admits only exact true before adding emf/wmf picker filters, with raster fallback on capability failure and unchanged Android SAF. custom_icon_images routes content-identified bounded classic EMF/placeable WMF through native private ARGB storage, then existing PNG import/preview/export geometry. Header/EOF/record/object/point/DC/dimension gates precede native decode; unsupported records and other platforms refuse. No persisted setting or vault DTO changes. See docs/CUSTOM-ICON-METAFILES.md; later composed verification is pending. The later EMF extension admits cubic 32/16-bit point records and rounded rectangles with conservative weighted joint limits; three portable and one Windows groups are prepared while every prior body stays intact. See docs/CUSTOM-ICON-EMF-CURVES.md; it joins the same later composed gate.

1PIF website identity is later development outside the complete entry-exchange freeze. Source occurrences retain protected URL/Label/Source/Metadata fields with exact order, duplicates, empty/raw values and a single explicit/fallback primary; bounded owned JSON decoding rejects repeated keys. Root prepares five native groups, adapts only two obsolete joined-primary assertions and retains all remaining original bodies. No source matching scope is inferred from absent metadata; password-only history remains an archive. The sole verifier accepts a later assembled composition; Root runs no compiler/tests/formatter/UI and no broad TODO is checked. See docs/ONEPIF-WEBSITE-FIELDS.md. Later complete raw Source Item archives retain unknown attributes and exact inner JSON text with collision-safe protection; three further native groups are prepared and four prior count expectations include one archive. See docs/ONEPIF-COMPLETE-SOURCE-RECORDS.md; the same sole verifier accepts the later whole composition.

Official Entry-F/Entries-F selection, same-lock preferred read and format-aware timer/exit ownership are one later development unit with complete PlainXml send/receive. Root prepares one selection/seven Win32 read/five publication groups and preserves all prior bodies; the sole verifier accepts the assembled composition once. Clipboard privacy v2 is sealed separately in docs/CLIPBOARD-PRIVACY-BATCH-VERIFICATION.md, with Root independently checking all151 ledger artifacts/report hashes without drift. Complete reports and source commits integrate with cherry-pick -x; Root runs no checks/compiler/formatter/UI and no broad TODO is checked. See docs/ENTRY-EXCHANGE-CLIPBOARD-FORMATS.md.

Production copy and paste now share complete PlainXml selection semantics. The native writer resets source metadata, preserves captured order/current/history/resources, and uses scoped native-kind/protection/nested-history extensions; the receiver validates them before one candidate publication. Clipboard format selection remains subsequent. See docs/ENTRY-EXCHANGE-PLAINXML-WRITER.md.

Production entry paste now admits complete official PlainXml through the bounded importer, with flat-selection resource filtering and fresh-ID history/reference remapping. The existing publish_entry_candidate rollback publishes one combined result. Legacy writer output and clipboard format selection remain separate. See docs/ENTRY-EXCHANGE-PLAINXML-PASTE.md.

copy_entries_exchange retains its original number result, but now completes privacy publication and native binary fingerprint/sequence/generation scheduling before replying. The renderer snapshots selection/session/epoch/topology and validates source plus shared write-queue guard after settings flush; no later scheduleExchangeWipe call participates in production. Native preparation returns Zeroizing<Vec<u8>>. Compatibility platform/domain wrappers retain their default policies. See docs/CLIPBOARD-ENTRY-OWNERSHIP.md; this changes ownership, not the exchange container format.

Windows installed-font selection is accepted within its frozen29-stage composition:1742 frontend,1611 native library+ACL2,real read-only GDI enumeration,6 actual UI scenes/43 functional scopes/48 canonical PNGs/55 geometry checks and one86-output final-product build. The unique full verify is GREEN; the original external keyboard-runner RED is retained and only five remaining UI scenes continue. Root independently reviewed all178 ledger artifacts and report/matrix/reuse/log hashes with zero drift, then integrates complete report b3dee8e39c95a97248e411580999a9661ef3fbf0 with cherry-pick -x. See docs/SYSTEM-FONT-FAMILY-BATCH-VERIFICATION.md. Later clipboard privacy remains outside that freeze; no broad TODO is checked.

Clipboard privacy adds security.clipboardNoPersist/useClipboardViewerIgnoreFormat on both TS and Rust, strict boolean with legacy/invalid true defaults. clipboard_write_text accepts text plus optional windowOrigin and returns Result<Option<{clearSeconds,windowToken}>,String>; explicit null alone permits unsupported fallback. Windows consumes saved scalar policy and native publication commits wipe ownership before receipt. Renderer flushes successfully and rejects errors/malformed receipts without browser fallback. Binary entry exchange passes explicit saved policy after source-bound settings flush. See docs/CLIPBOARD-PRIVACY-PUBLICATION.md; prepared native/TS fixtures await the next composed milestone.

The sizeUnit/f64 and four-style schema/default/normalization/persistence composition passes the source-bounded frontend1728/native1608+ACL2 gate in docs/FONT-SIZE-ALL-STYLES-BATCH-VERIFICATION.md. The legacy shared default expected JSON repair changes no product contract. Installed catalog IPC/selection is later source and remains separately queued.

list_system_font_families has no arguments and returns Result<Option<Vec<String>>,String: complete names array on Windows, null on unsupported platforms. No schema/default/settings write changes; valid selected names use the existing explicit Apply contract. Native/TS use the same existing bounded local-name admission, with strict whole-result4096-family limit; no partial result, font path/bytes or secret enters IPC. Native owns one worker/DC and65536 callback/cooperative5s budgets. See docs/SYSTEM-FONT-FAMILY-SELECTION.md; new fixtures are prepared.

Local-name configuration/normalization and native persistence are accepted within the frozen named-family29-stage batch:1601 library harness passes plus ACL2, with final1710 composed frontend groups. All native bytes/dependency locks remain unchanged by family/Select continuation. Later sizeUnit/f64 and decoration contracts need their next combined acceptance. See docs/LOCAL-FONT-FAMILIES-BATCH-VERIFICATION.md; full platform/AceFont gaps remain open.

DisplayFont now includes underline/strikeout in TS/Rust, both strict bool with false container defaults. normalizeDisplayFont owns explicit validated flags independently of attachment settings; all three fonts share only the code-owned decoration keyword projection. Actual settings save/load/bootstrap/storage events retain independent styles and each Reset. See docs/DISPLAY-FONT-STYLES.md; three frontend and two native groups are prepared for the next composed milestone.

Attachment font style extension adds DataEditorFont.underline/strikeout, strict booleans with false container defaults in TS/Rust. Shared base normalization is normalizeFontPresentation; At the initial attachment source, DisplayFont excluded decoration fields; the later display extension adds its own independently normalized flags. Existing save/reload/normalization and font Reset preserve standard/password/word-wrap settings. See docs/DATA-EDITOR-FONT-STYLES.md; two native and two frontend groups are prepared for the next combined batch.

Font size extension adds sizeUnit:"px"|"pt" (px default) to DataEditorFont/DisplayFont and changes only Rust font size to f64; FontSizes remains integer pixels. Zero inherits UI size in either unit. Pixels retain integer8–20/32; points accept finite6–15/24 including arbitrary decimals. TS invalid size updates retain a complete normalized fallback size/unit pair; native invalid sizes become0 and unknown string units becomepx. Existing JSON integer sizes load withpx, and actual settings/native save/reload preserve fractions. See docs/FONT-SIZE-UNITS.md; new fixtures are prepared, not accepted.

Bounded history-icon acceptance is sealed in docs/ENTRY-HISTORY-ICONS-BATCH-VERIFICATION.md:1695 distinct frontend groups,1598 native library harness passes plus ACL2,29 scopes,six distinct actual UI scenes/four affected visibility continuations and40 canonical PNGs. The unique86-output build retains all final production bytes; original REDs remain and only affected/unexecuted continuation closes them. Root reviewed all219 ledger artifacts without size/hash drift and integrates complete repair f13eebac46449b5d24303de2879e26829004edbd, formatter3f4ff5f731836f32f4b49aedba8aa45ec516ce60 and report353e9e911f57cb1ec50236c9627bb9ccb49ad224 with cherry-pick -x. Local-font names/size units remain later separate batches. No broad TODO is checked.

Bounded template/multi custom-icon acceptance covers real null-entry two-target editing, captured UUID/customIcon patch only, per-target raw fallback37/5 and one held create wire. Four original batch and five template/fallback native groups, native1595/ACL2 and composed frontend1685 pass; inbound EntryInput remains Deserialize-only. See docs/ENTRY-TEMPLATE-BATCH-ICON-VERIFICATION.md. Root reviewed311 ledger artifacts; later history projection/preview and named fonts are excluded.

historyEventDisplayRows admits only an own nonempty string image slot for the current entry custom UUID. Missing, inherited and malformed slots keep iconUrl undefined while preserving the raw entry builtin/custom pair, event identities, order and group metadata. No command, native DTO, schema, config or secret read changes. See docs/HISTORY-EVENT-IMAGE-CATALOG.md; three frontend groups are prepared for the later history batch.

Named-family extension: DataEditorFont and DisplayFont add customFamily:string (empty default) and family=custom. TS/Rust enforce the same raw128-UTF16 limit, C0/C1 and line-separator rejection, and ECMAScript whitespace trim; renderer also rejects unpaired surrogates. Invalid TS updates retain a normalized fallback, invalid native string content becomes empty, and wrong serde types remain errors. Old config container defaults and ordinary settings persistence carry the new field. utils/local-font-family quotes/escapes one local family; actual document bootstrap and text preview consume it without new IPC or font resources. Three native and five frontend groups are prepared; acceptance is delegated. See docs/LOCAL-FONT-FAMILY-SETTINGS.md.

get_entry_history now projects HistoryVersion.icon from historical.icon_builtin(), retaining the optional raw builtin fallback beneath customIcon. Both fields may be present; absent and explicit zero stay distinct. Existing history_diff already compares this raw pair, and builtin/default projection is unchanged. See docs/HISTORY-CUSTOM-ICON-FALLBACK-PROJECTION.md; three native groups are prepared, not accepted.

HistoryVersionDialog accepts optional readonly source customIcons image metadata from EntryDetail. Historical/current icon and customIcon remain an independent pair: a nonempty custom UUID owns classification, with an explicit builtin number displayed as fallback and absent fallback kept distinct from zero. Own nonempty string image slots supply only the decorative preview; no native DTO/schema/command/config or secret-read change. See docs/HISTORY-CUSTOM-ICON-VIEW.md.

EntryPatch.customIcon now selects a current database custom UUID, mutually exclusive with icon/clearIcon, preserving each target builtin fallback. Shared native parts admission and typed writer precede candidate editing; batch probes/history/no-op/rollback retain existing ownership. Browser validates all targets and clears custom overrides for builtin/reset. Multi editor submits one combined patch with unchanged fields omitted. See docs/ENTRY-BATCH-EDITOR-CUSTOM-ICONS.md; four native/four added frontend groups are prepared for the next composed batch.

EntryInput.customIconFallback is paired with customIcon: absent preserves the independent builtin fallback, null clears it and 0..68 sets it. Native serde preserves the tri-state and catalog resolver rejects invalid pairing/bounds before any candidate mutation. Browser save/update excludes this input-only key from VaultEntry merges. Template custom UUID/fallback goes through one complete editor save; builtin/default clears the custom override. See docs/ENTRY-TEMPLATE-CUSTOM-ICONS.md; five native/six added frontend groups are prepared for the next composed batch.

Bounded Details/Toolbar/Language acceptance is sealed in docs/DETAIL-TOOLBAR-LANGUAGE-VIEW-BATCH-VERIFICATION.md: 1648 composed frontend groups, native1570 plus ACL2,29 recorded canonical scopes and10actualUIscene/41acceptedPNG PASS. Root independently reviewed312retained artifacts with no size/hash drift. Original fullverify/frontend/harness REDs remain; the unique build excludes the final own-menu repair. The next assembled latest-Main icon/editor/menu/RPC milestone compiles that final product composition once. No broad TODO is checked; native WebView/OS/providers/full-client limits remain open. Earlier preparation notes remain historical.

RPC additional fields now use protected SecPivot.RpcOwnedFields v1 fingerprints to delete only omitted, unchanged RPC-created fields. Standard/reserved/KPRPC/SecPivot/known OTP and linked alias/source fields are never claimed; pre-existing/user-modified fields retain explicit write compatibility without later cleanup. Native custom-field/full-editor/link transactions retire changed claims, including value/protection ABA; unchanged fields retain no-op semantics. The bounded record is excluded by RESERVED_FIELDS from ordinary snapshots/custom-field edits/search, while full native exports retain their existing protected-field policy. Missing records mean no ownership; invalid/future/unprotected records remain untouched. prepare plans before creation/tracking, preserving candidate/persist/concurrent replay. Eleven native groups are prepared; sole-verifier latest-Main acceptance pending. See docs/RPC-ADDITIONAL-FIELD-OWNERSHIP.md.

Ordinary EntryEditorDialog create/edit now reuses EntryIconDialog for a local existing-database custom UUID/builtin/default draft. Untouched omits both EntryInput icon keys; custom sends only customIcon, builtin/default only icon. One complete onsaved submission carries the choice through the already integrated native/browser transaction; no immediate setEntryIcon call. Captured catalog/root plus picker owner/revision/group/template and editor/session/epoch/readiness/reload/close guards admit apply. Multi mode now additionally supports a custom UUID in its combined patch; templates preserve custom UUID/fallback through the paired input contract. Seven complete-script/markup groups are prepared, unexecuted here. See docs/ENTRY-EDITOR-CUSTOM-ICONS.md.

Full EntryInput accepts an existing database customIcon UUID, mutually exclusive with a present icon. Native resolve_entry_icon_update admits the real catalog before creation/edit, write_fields consumes its typed update and propagates errors, and edit_full_entry closures return Result. Legacy add/bulk now publish a candidate with complete group/icon prevalidation and existing rollback. Browser entry-input-icon.ts mirrors keep/custom/builtin/default on the cloned draft, preserving fallback and clearing overrides explicitly. Five native/six frontend groups are prepared; Root source/Git/static AST review only, sole-verifier acceptance queues with later editor/picker/menu sources. See docs/ENTRY-INPUT-CUSTOM-ICON.md; no broad TODO is checked.

Columns/Sorting bounded acceptance is sealed in docs/COLUMNS-SORTING-VIEW-BATCH-VERIFICATION.md: 1599 composed frontend groups, native1565 plus ACL2,29 canonical stages and final affected UI PASS. Root reviewed346 ledger artifacts with no size/hash drift. Original failures remain; the one24df product build excludes the later focus repair. The next detail/toolbar/language latest-Main batch builds that final composition once. Earlier development notes remain historical, and no broad TODO is checked.

View language selection adds optional ToolbarMenuInput.canChangeLanguage (false default), one first View/change-language branch and fixed view-language-zh-CN/en terminal choices. Existing general.language exact strings, Chinese default, TS/Rust normalization and ConfigStore remain the persistence contract. Unique enabled full-menu check state and captured source/preference owner are rechecked before one existing updateGeneral write; current value is a no-op. No new IPC/schema. See docs/VIEW-LANGUAGE-SELECTION.md; prepared latest-Main acceptance remains delegated.

general.showToolbar is a TS/Rust camelCase boolean defaulting true. Strict TS normalization retains caller fallback, native tolerant serde retains true on invalid/missing input without discarding surrounding config, and existing ConfigStore/settings queue handle persistence. Optional ToolbarMenuInput showToolbar/canSetToolbarVisibility/canCreateEntry/canSaveEntryChanges default true/false/false/false. Exact View toggle and folded direct New entry/Save use captured Page source/preference ownership; existing editor/save contracts remain. See docs/TOOLBAR-VISIBILITY.md; two native round-trip/malformed groups are prepared.

View/toggle-detail now writes only the existing general.showDetailOnSelect boolean (default true), sharing toolbar/settings persistence. Optional ToolbarMenuInput.showDetailOnSelect defaults true and canSetDetailVisibility defaults false; required detailVisible remains API-compatible but no longer represents the menu check. Temporary pane collapse and independent position/dimensions do not change the preference. Native load/set/ACK/disk/reload coverage is prepared; no new config/IPC/secret read. See docs/DETAIL-VISIBILITY-VIEW-MENU.md. Columns fixture repair records the existing normalizeSettings({}) versus normalizeSettings({general:{}}) toolbar migration distinction and complete dispatcher resolver context in docs/COLUMNS-SORTING-FIXTURE-REPAIR.md.

general.entryListSorting now persists {column,direction,databaseOrder} in TS/Rust camelCase config. Defaults retain title/asc/false; each malformed field uses a validated caller fallback in TS/native default in Rust. Exact sortable builtin/custom: IDs admit <=2Mi UTF-16 units without trimming/truncation; password/totp/unknown builtins refuse. Native serde accepts missing or wrong-shaped nested values without discarding valid surrounding config; normalize_config covers direct typed set. One Page useEntrySortPersistence client binding restores/publishes existing ordinary sort state through the existing settings queue, preserving pending drafts across unrelated publications and refusing stale ACK/disposed callbacks. Report order stays independent. See docs/ENTRY-LIST-SORTING-PERSISTENCE.md; prepared round-trip/reactive/native fixtures await the sole verifier.

ToolbarMenuInput.entrySortMenu defaults null. EntrySortMenu is names-only copied visible sortable metadata plus remembered column/direction/enabled; <=256 sortable columns, <=64Ki UTF-16 ID+label units and <=8192 scanned inputs are admitted whole. Canonical JSON column IDs and two fixed direction IDs require unique enabled View/Sorting/terminal ancestry. Page uses existing sorting variables, now persisted by the shared binding above. No new vault command is introduced. See docs/ENTRY-SORT-MENU.md.

Configure Columns adds optional ToolbarMenuInput.canConfigureColumns:false and a strict names-only complete catalog/result helper. Saved ID/order/visibility/width plus missing hidden builtin/custom defaults are captured; <=8192 columns and <=2Mi UTF-16 ID+label units are admitted whole. Apply requires one complete unique ID permutation, strict booleans and30..400 integer widths/title0. The existing general.entryColumns TS/Rust normalization/persistence chain receives one copied full result, with no new schema/IPC. See docs/ENTRY-COLUMN-SETTINGS.md; runtime acceptance remains delegated.

ToolbarMenuInput adds optional alwaysOnTop:false and canSetAlwaysOnTop:false for the existing general.alwaysOnTop preference. The unique enabled View terminal leaf requires a boolean check; Page reauthorizes against current desktop/settings state and updates only the shared preference. No new config field or IPC is introduced. See docs/WINDOW-VIEW-MENU.md.

ToolbarMenuInput adds optional detailPanePosition (default right) and canChangeDetailPosition (default false). Only detail-position-right/bottom under View/detail-position resolve to the existing GeneralSettings field; repeats are inert and exact enabled ancestry is reauthorized before a settings write. No IPC/secret/config schema is added by the menu overlay; see docs/DETAIL-PANE-SETTINGS.md.

Detail placement development adds GeneralSettings.detailPanePosition:right|bottom (default right) and detailPaneHeight:integer120..480 (default220). Rust camelCase/default/lenient malformed-field serde and native normalization match the strict frontend values; frontend invalid input retains the caller fallback. Existing panelWidths.detail/right260..640 and its object shape are unchanged. Position switches retain both dimensions, settings acknowledgement/persistence remain the existing queue. Source review and prepared ConfigStore/actual-service/controller tests are not runtime acceptance. See docs/DETAIL-PANE-SETTINGS.md.

Domain worker time bounds: `domains` refuses more than 129 inputs, any input over 4096 bytes, or an already-expired deadline before touching the worker, so a caller never queues work it cannot use. The worker is a single process-wide thread over a bounded eight-slot channel: production submits with `try_send` (a full queue fails instead of blocking the caller) and waits with `recv_timeout(deadline)`, and the worker re-checks the deadline at every iteration and at each QuickJS interrupt poll. Tests cover the maximum 129-input batch projection, expired requests being refused before any JavaScript runs followed by recovery, and four consecutive real QuickJS interruptions on full batches that still leave the engine reusable.\n\nSecret logging and web storage audit: the renderer contains no console.log/error/warn/info/debug call at all, so no renderer log path can carry a secret. Both localStorage writers (services/settings.ts and services/vault.ts) serialize through `withoutSecrets`, which strips accessKey/secretKey and entry secrets before persisting. Native log statements are limited to fixed prefixes plus an error display; the credential-related ones are `#[cfg(test)]` opt-in notices, an RNG/store failure description (never the bytes), or a port-binding failure from bridge/rpc start. No statement formats a password, master key or keyfile. Process-memory residue remains a device-level check.\n\nKPRPC owned-field cleanup: RPC-created custom fields are tracked in `SecPivot.RpcOwnedFields` as name + content hash + protection, and an omission on a later write removes only fields that this manifest still proves unchanged. Anything the user edited (value or protection, including an ABA restore) is dropped from the manifest and never deleted; existing user fields, foreign metadata, unmarked legacy fields, linked aliases/sources, reserved names, OTP secret fields and duplicate names keep their existing semantics. Invalid manifests, oversized claims and failed persistence all fall back to retention rather than cleanup. Covered by ten native tests in vault/rpc_owned_fields_tests.rs.\n\nFont sizing: the remaining AceFont axes are already covered. `isValidFontSize` keeps pixels integral but lets points be fractional (`6 ..= maxPixels * 0.75`), `parsePointFontSize` admits plain decimals such as `8.5` while rejecting control characters and anything over 32 characters, `convertFontSizeUnit` rounds only on the px side, and `fontSizeCss` emits the validated `${size}${unit}` pair — DPI needs no application handling because the browser maps CSS `pt` to pixels through the standard reference DPI. Underline and strikeout ride the same four code-owned decoration values. Only a real renderer check remains.

Release optimisation profile: the exact GitHub release environment (`CARGO_PROFILE_RELEASE_LTO=true`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`, `CARGO_PROFILE_RELEASE_OPT_LEVEL=3`, `RUSTFLAGS=-C target-cpu=x86-64-v2`) compiles here — `cargo build --release --lib` finished in 15m38s producing a 114 MB rlib — so the extreme-optimisation combination itself is sound and only the packaging/signing/NDK side still needs CI. Note the local `[profile.release]` stays deliberately fast (opt-level 0, cgu 256) and `panic = "abort"` must not be set: `attachment_size` relies on `catch_unwind`.

Large-list rendering: pagination, the virtual window and ARIA indices are settled. `virtual-list.test.mjs` covers an empty list, the overscan buffer, sliding with the scroll offset, clamping at both ends, a zero overscan and safe degradation on non-finite or negative inputs, and `EntryTable` publishes `aria-posinset`/`aria-setsize` on entry rows only (separator rows are visual and excluded from the ordinals) with a polite live region for status text. What remains is a real large-vault performance run and real Narrator/NVDA coverage.

Secure desktop master-key entry and `ProtectProcessWithDacl` (decided 2026-12-13): **not implemented.** Secure desktop needs a separate Winlogon desktop plus a service-class process to relay input, which raises the attack surface far more than it raises the bar — KeePass itself does not recommend relying on it — and a self-applied DACL on the vault process is undone the moment a same-user process is allowed to open it, so it adds maintenance risk without a comparable gain. SecPivot already sets `WDA_EXCLUDEFROMCAPTURE` on its windows (`platform::shield::set_capture_guard`), which addresses screen-capture exposure at a fraction of the cost, and keeps master-key material in `Zeroizing` buffers. Revisit only with a concrete threat model that capture exclusion does not cover.

Unreadable remote credentials (settled 2026-12-13): the secret itself cannot be recovered — the key material lives in the OS store, so a reference whose entry is gone is unresolvable by design. What was missing was the diagnosis: `remote_secret::load` now returns `None` for an unresolvable reference (still never the literal reference, so it can never be used as a credential), `ConfigStore` keeps the affected profile names as runtime-only state (never written to `config.json`), and `remote_secret_present` carries an `unreadable` flag that the remote settings panel renders as a warning telling the user to enter the credential again. `load("")` still returns `Some("")` so "nothing saved" stays distinguishable from "saved but unreadable".

Windows Favorites export (decided 2026-12-13): **not implemented.** KeePass' `WinFavsBaseFolderName` / `WinFavsFileNamePrefix` / `WinFavsFileNameSuffix` write one `.url` shortcut per entry into a user folder so Internet Explorer's favourites list becomes a vault index. SecPivot ships its own tree, filter and quick-find, and the feature would dump an unprotected, plaintext index of every title and URL onto disk outside the encrypted vault — a net privacy loss for a browsing surface nobody on current Windows uses. The official keys stay unread (they are not a user preference; they describe an export destination). Revisit only if a real request appears for exporting bookmarks into a browser, and then as an explicit, warned, opt-in export rather than a background mirror.

Managed-policy surfaces (decided 2026-12-13): **Policy / AppPolicyFlags, UIFlags, KeyCreationFlags and KeyPromptFlags are out of scope.** All four are administrator-enforced state for managed deployments: Policy imposes minimum password length/quality, forced expiry and copy/export permissions, UIFlags and the two key-flag sets pin UI and key-dialog state. SecPivot is a personal, local-first client, so enforcing them would let a foreign database lock its own owner out of changing the master key. The parts users actually need already exist at the official locations: the password generator options and named profiles, history/recycle-bin limits under Database Settings, and `master_key_change_force`/`_force_once` plus the weak-KDF warning are read and surfaced rather than enforced. Revisit only if SecPivot ever gets a managed-deployment story with an explicit unlock path for the owner.

Confirmation dialogs (decided 2026-12-13): **no in-dialog "do not ask again" control** for `cmd://` and the newer-KDBX prompt, and the reference prompt keeps the official once-per-operation rule instead of per-REF. Reason: KeePass 2.59 has neither a per-REF prompt nor a suppression checkbox on these dialogs — it exposes one persisted policy switch per dialog — and SecPivot already mirrors that (`general.showCmdUriConfirmDialog`, `general.showDbOpenUnkVerDialog`, `general.showRefPPlhConfirmDialog`). Adding an inline opt-out would also mean replacing the native message box with a custom task dialog, and a checkbox inside a security prompt trains users to dismiss it. Turning the persisted setting off remains the supported way to stop the prompt.

Favicon history (decided 2026-12-13): `apply_favicons` **does not** create a history version per repointed entry, unlike the official Favicon Downloader plugin which backs each one up by default. Rationale: one download run can repoint every entry of a host, so per-entry backups would add tens to hundreds of near-identical versions in a single click, and the only thing that differs is database-level icon bytes that the version does not carry meaningfully. The session still marks itself dirty and the change is journaled, so the mutation is visible; users who want a restore point save before running the fetch. Recorded as a deliberate divergence.

Auto-Type picker password column (decided 2026-12-13): **not offered**. KeePass exposes `ColPassword` behind `AppPolicy.UnhidePasswords`, and SecPivot keeps that bit cleared in `normalize_autotype_ctx_flags` (`(value & 0x7b) | 0x1`). Rationale: a pick list is a low-value, high-exposure surface for credentials — the password is already reachable through the chosen entry and the reveal path — so the six other columns already match the official chooser (title, user name, URL, notes, sequence, comments) and every display column compiles `{REF:…}`. This is a deliberate divergence, not a gap.

KPRPC plugin-owned form metadata: the official v1 Entry DTO builds `formFieldList` from the entry's configured Kee `Field`s (KeePassRPCService.DTOV1.cs), each FormField carrying `name` (html name), `id`, `displayName`, `type`, `value` and `page`. SecPivot now parses `Fields` from the `KPRPC JSON` entry field (`helpers::kprpc_form_fields`): `ValuePath` of `.` takes the stored `Value`, any other path reads that entry field, `UserName`/`Password` paths are skipped (the two standard items already carry them), empty values are omitted, `Type` maps to `FFTtext/FFTpassword/FFTradio/FFTcheckbox/FFTselect`, and a `CustomMatcher` supplies the html name/id. The values ride `RpcLogin.form_fields` and are appended after the standard two items in `entry_dto`; `GetAllDatabases` light entries keep the list empty so no configured value reaches the browser outside a matched login. Verified by kprpc_form_field_metadata_from_entry_config_reaches_find_logins_and_light_entries_stay_clean.\n\nEntry-F / Entries-F clipboard exchange: `clipboard_format_for_count` maps one entry to `Entry-F` and 2–4096 to `Entries-F`, refusing anything else. The native window fixture tests/fixtures/clipboard-native-write.rs (run through scripts/test-clipboard-write.mjs) covers OS publication and readback: every privacy combination publishes the exact formats with text before binary, a failed private commit clears every format without freeing OS-owned memory, the committed binary callback runs once under one lock, a preferred `Entries-F` read takes one lock and one captured sequence, `Entry-F` is used as a read-only fallback only when the preferred format is absent, and an advertised-but-unreadable preferred format never falls back (so stale content is never read).\n\nBrowser XML export: export_xml_content delegates to the vendored to_plain_xml, which re-serializes the KDBX XML into official plaintext form. A `Protected="True"` value is base64-decoded and re-emitted as plaintext with `ProtectInMemory="True"` (official XML has no ciphertext slot, so the protection flag carries the intent and no value is lost). Binary timestamps are decoded from their 8-byte seconds offset into `%Y-%m-%dT%H:%M:%SZ`, and an out-of-range year refuses the whole export (InvalidData) instead of writing a changed value. Text is written through BytesText so CR/LF and markup are escaped verbatim. A round trip is covered by official_resave_of_native_xml_import_reopens_history_and_resolved_references and legacy_plain_protected_values_and_base64_dates_remain_supported.\n\nXML exchange foreign metadata: official `<CustomData><Item>` carries only a string `Value` or no value, so an incoming item is admitted as that string (or None) and no bytes are lost; SecPivot's own binary/absent types travel as an explicit `SecPivotType="Binary"|"None"` attribute and an unrecognised type value is refused rather than guessed (`read_entry`). Attachment protection travels as `SecPivotProtected` with protected-by-default for foreign XML. Historical versions are re-nested through `SecPivotHistory` because official exchange cannot express nested history; a node holding both `History` and `SecPivotHistory` is refused. World-writable identity is not trusted: duplicate keys, missing `CustomData` targets, history-count mismatches and ciphertext all fail with no payload error leaks (native_xml_import_preserves_tree_history_binaries_icons_references_and_destination_settings, legacy_plain_protected_values_and_base64_dates_remain_supported, malformed_identity_duplicates_missing_references_and_ciphertext_fail_without_payload_errors).

Field references across clients: the main entry list and tree serialize raw field values (official main list behaviour — only the Auto-Type chooser, copy and auto-type paths compile placeholders). Browser-extension answers follow KeePassRPC instead: collect_rpc_logins and collect_bridge_logins compile a whole-field `{REF:U@I:uuid}` / `{REF:P@I:uuid}` reference through the same resolver as copy (cycle, bin and missing-target refusals) and keep the stored text when the reference is broken, so an extension never receives a literal `{REF:…}` as a password. Verified by rpc_and_bridge_logins_compile_up_references_like_keeppassrpc.

Quick Find concurrency: one caller slot per QuickFindState; beginning a newer query cancels the previous permit (UUID v4 ids, ptr-eq in Drop so a stale permit never clears a newer one), cancel only targets the matching id, the worker uses try_lock and returns QUICK_FIND_BUSY instead of waiting, and closing refuses work. A worker that was superseded while queued now returns QUICK_FIND_CANCELLED before touching the settings store or the session lock, so superseded keystrokes never contend with the newest query. Native state-machine tests in commands/quick_find.rs; renderer admission, busy retry bound and stale rejection in tests/quick-find-controller.test.mjs.

Multi-database topology audit: reorder_entries, reorder_groups, move_entries_previous_parent and move_group_previous_parent all start from check_entry_quick_edit_origin(revision, lifetime), and the lifetime is renewed on every open/switch, so a token captured in one database can never mutate another. On the renderer, setActiveSession advances topologyRevision and activeSessionId before any queued refresh, and every topology service call captures sessionEpoch + topologyRevision + activeSessionId and re-checks them after IPC. Late results are refused end to end: tests/entry-batch-257-273-services.test.mjs (every offer settings and mutation yield rejects caller active ABA epoch and close without late publication; reorder and move no-op preserve dirty revision) and the Page-side stale-owner tests in entry-batch-257-273-page.test.mjs.

Merge fidelity evidence: history identity and ordering (merge_history_tests: identical/different undated versions, creation-only variants, equal-time conflicts refused without mutation, missing dates through KDBX reopen, same-time protection/policy/tag distinctness), entry and group metadata in both directions including source-only metadata and authoritative newer deletion (merge_times_tests), and attachment identity through `prepare_attachment_merge`/`finalize_attachment_merge` (tests.rs: new entry sharing a deleted local payload, branched histories, source removal keeping historical bytes, header renumbering, colliding new entry ids, recycle-bin history after reopen, updated and created sources). Every dimension of the merge TODO is covered by a named test.

History retention vs official KeePassLib: `trim_entry_history` and `trim_entry_history_by_size` mirror `PwEntry.MaintainBackups` (PwDatabase.cs keeps the database-level traversal): a negative cap is unlimited, otherwise the oldest snapshots are dropped until the count or the cumulative recursive size fits, and a single snapshot larger than the whole budget is removed too. Age maintenance mirrors the KeePass 2.59 `DatabaseOperationsForm.OnBtnDelete` rule pinned in docs/OLD-HISTORY-MAINTENANCE.md: every top-level version whose last-modification is at least N days old is removed, with **no minimum version kept** (old_history_may_empty_a_history_entirely_like_the_official_dialog), missing dates are retained, future versions survive a zero-day interval and nested bodies of removed versions go with them. Icon references inside trimmed histories are covered by native_icon_catalog_and_age_retention_preserve_real_depth65_binary_aliases_and_kdbx (65-level nested history, one removed version, exact survivors, builtin fallback, KDBX reopen).

Database maintenance vs official KeePassLib (PwDatabase.cs): duplicate detection compares values only (official `EqualsEntry` comment: ignore protection), and SecPivot narrows candidates with a salted fingerprint but decides every deletion with a full byte comparison of standard fields, custom-field counts/values and attachment bytes, so a collision cannot delete anything; every group, entry and candidate pays into the shared MaintenanceBudget. `DeleteEmptyGroups` removes groups without entries or children bottom-up; SecPivot marks a group removable when it has no entries and every child is already removed (same recursive-empty semantics) and removes through GroupTrack, which also clears `recyclebin_uuid`, `entry_templates_group` and `last_selected_group` — unlike the official dialog, which leaves the pointer dangling; a later deletion recreates the bin because recycling stays enabled (empty_group_maintenance_may_remove_the_recycle_bin_and_deletion_rebuilds_it). `DeleteUnusedCustomIcons` keeps icons referenced by groups, entries and every history version; SecPivot scans the same three sources with a two-million-version bound.

Password display audit: the reveal path is covered end to end. Session/epoch and exact entry-object admission before and after IPC (tests/password-hiding.test.mjs: visible password reads retain exact entry identity…, actual table reveal handler…), late reads invalidated by hide/clear/scroll/replacement without extra workers (scroll, replacement, hide and clear invalidate late reads…), empty entries never requesting plaintext (empty entries never request plaintext…) and the four-reader cap. Linked passwords follow `{REF:…}` through resolve_credential_with_password_reference with a visited set (cycles), a 32-hop limit, bin refusal for referenced targets and a not-found error (entry_duplication_tests.rs). Each of the four TODO scenarios therefore has direct evidence.

History comparison: `history_diff` compares the five standard fields by value **and protection flag** (matching custom fields); a missing field still equals an empty one by value, so a protected empty password differs from a missing one only through its flag. `HistoryVersion.hasPassword` reports whether the snapshot carried a non-empty password so the dialog shows “(no password)” instead of the mask for empty snapshots; the value never crosses the wire. Verified by history_diff_reports_protection_changes_on_standard_fields_but_keeps_missing_equal_to_empty and history_versions_report_whether_a_snapshot_had_a_password_without_its_value.

History entry-point audit: every content mutation goes through edit_tracking/track_changes or a candidate publication (entry/group CRUD, editor saves, batch edits, tags, icons, colors, expiry, moves, reorders, imports, exchange paste, RPC/bridge writes). Three deliberate exceptions never create an entry version: the SecPivot.Favorite field (cross-device favorites; official KeePass keeps favorites client-side), the HOTP counter rewrite (advance_hotp_counter stamps last_modification so merge keeps the counter forward) and apply_favicons, which repoints every entry of a host without a backup — unlike the official Favicon Downloader plugin, which creates one by default. That favicon trade-off is an open product decision in TODO.md. Same-second divergence, missing timestamps and history-count boundaries are covered by merge_times_tests, merge_history_tests and the history-event count tests.

Tag maintenance follows the official KeePassLib StrUtil.NormalizeTags (official branch StrUtil.cs): trim each tag, replace ","/";" inside one tag with ".", drop empty items, deduplicate, then naturally sort with the same platform comparator as group sorting (StrCmpLogicalW on Windows). A tag list already in that order is not repaired. The explicit RepairTags maintenance keeps its user-triggered scope (only lists that are not normalized), so the migration strategy for separators equals NormalizeTag's "." replacement. Verified by tag_repair_follows_official_normalize_tags_deduplicate_and_natural_order and the updated options-integration save/reopen expectations.

Database change journal: every mutation that calls `mark_dirty` (in-place edits through `require_db_mut`, or candidate publications through `publish_entry_candidate_snapshot`) appends one encrypted batch to `Meta.CustomData` under `SecPivot.ChangeJournal.v1.<batchUuid>` (vault/database_journal.rs; one JSON `{version,batchId,time,records}` per batch, fixed-width nine-digit UTC time, strictly increasing). Records carry `id`, `batchId`, `time`, `objectType` (entry|group|database|icon), `objectId|null`, a bounded unprotected `name` (title/group/database/icon label), `action` (created|modified|moved|deleted|restored) and names-only `changes` from the fixed `CHANGE_KINDS` list — never field values, passwords, notes or attachments. An over-limit/corrupt journal never blocks the edit: it sets the session's journal-failed flag and `prepare_change`/`prepare_save_as` refuse the next save with `DATABASE_CHANGE_LOG_LIMIT`/`_INVALID` until the stored batches read back cleanly. Journal batches are excluded from `VaultState.metaCustomData`, from `DatabaseChanges` in entry/group projections and from the meta-equality test oracles (`equal_without_journal`/`meta_equal_without_journal`). Journal state resets on adopt/replace/remote refresh/merge/file reload/close so parked tabs and reopened databases never share baselines. `merge_databases` unions the remote copy's journal batches into the merged database (`merge_change_journal`), because the vendor merge never touches `Meta.CustomData`. Main-only async `find_database_changes({sessionId,revision,requestId})` returns `DatabaseChangeLog {revision,records}` newest first through the shared advanced-search caller/cancel slot; utils/database-change-log.ts admits the complete shape (UUIDs, fixed-width times, enum/action/change-kind whitelists, strict newest-first order, no duplicate ids), copies known fields only and marks `locatable` from the current tree. `databaseChangesDraft` in +page.svelte owns open/close/locate with the same expiry-target guards as history events. See docs/DATABASE-CHANGE-JOURNAL.md.

History events add main-only async find_history_events({sessionId,revision,requestId})->HistoryEventFindResult with complete names-only events, chronological ordinal and exact nine-digit UTC date. history-event-find.ts admits complete current-count/identity/date/order/change shapes; service and Page bracket IPC/publication/navigation with source and cancellation ownership. This is independent of the legacy change_timeline and history-count enhancement. See docs/HISTORY-EVENT-FIND.md.

Bounded entry274–286 acceptance is sealed in docs/ENTRY-BATCH-274-286-VERIFICATION.md:1455 distinct frontend,1520 fully exercised non-live native plus8 explicit live opt-outs and3 ignored,ACL2,complete command18,actual UI20scenes/74PNG. Original fullverify RED and the one pre-ABA/pre-touch build remain retained; all original failures and affected continuation closures are preserved. Next fixed287–307 build covers the final composition with ABA/touch and readable narrow grid. No broad TODO is checked;308+ remains a separate development/acceptance batch. Headless Chrome and bounded officialmethod vectors do not prove full native/.NET/SprEngine/provider/OS/client/process parity.

Group-subtree-expansion250–252 development: group_expansion_offer({sessionId,expectedRevision}) returns {token,revision}; set_group_subtree_expanded({sessionId,uuid,expanded,expectedRevision,token}) returns {changed,delta}. delta is groupsExpanded with the exact target UUID map and complete persistence status. Root itself is excluded, leaves direct-call no-op, visible bin/read-only supported. Unit252 excludes the configured hidden empty leaf bin from writes/delta using raw group/entry-ID emptiness, matching build_group visibility; its unseen flag stays untouched. Effective flags bump revision once without changing dirty/modifiedAt/content/history/time; no-op retains native revision/cache/reload. Renderer checks exact scope, status types and revision before immutable delta publication. No settings flush is needed. Product/KDBX/official/actual-component acceptance is pending; see docs/GROUP-SUBTREE-EXPANSION.md.

> Bounded231–239 acceptance (2026-12-03): names-only custom catalogs/captured
> entry drafts, eight literal symbols, native/guide CLEARFIELD, compact sequence
> rows, shared Select navigation and two modern PICKCHARS guide examples are
> covered in `docs/GROUP-AUTOTYPE-231-239-VERIFICATION.md`. The original sole
> full verify remains RED;29 canonical stages have composed PASS with only
> failed/affected or unexecuted continuations. One product build,1265 accepted
> frontend cases,1494 native cases plus ACL2,42 replay plus other-platform1,
> and24 actual UI cases/96 PNGs are recorded. Three synthetic artifact emitters
> remain ignored; real WebView/IME/input/client parity and broad TODOs stay open.

Group-name-sorting248–249 development connects sort_groups {sessionId,uuid,scope,expectedRevision,token} -> EntryQuickEditResult {changed,state}; scope is children|recursive and changed counts effective child-list permutations. Source/lease/worker/persistence guards, exact candidate publication/rollback, strict settings flush and captured page epoch/root/request/busy guards are shared with group operations. Root is allowed; bin sources/descendants refuse and bin sibling slots stay fixed. Windows uses cached StrCmpLogicalW keys; the portable exact-numeric/lowercase fallback has explicit culture differences. Names cap4,096 bytes/8MiB aggregate, objects100,000, coarse5s deadline. No-op preserves revision; effective plans publish once. No new config/schema/vendor patch is added. See docs/GROUP-NAME-SORTING.md; later acceptance remains pending.

Group-duplication246–247 development connects duplicate_group {sessionId,uuid,expectedRevision,token} -> {uuid,entryCount,state}. The shared origin/worker/persistence guards read actual persisted locale/duplication preferences only after final source admission. Native rejects root/bin/inside-bin/contains-bin and malformed raw membership, adds exact subtree counts to100,000 final limits and publishes one complete candidate with existing rollback. entries.rs::apply_duplication_options is shared with entry duplication. vault.duplicateGroup strictly flushes and checks offer/epoch/active/page owner, distinct UUIDv4/count/next revision. Page raw drafts/captured callbacks expire on source replacement and use raw-store versus page-proxy completion identities; newer selection/reveal survives. UI is native-only. Preferences/defaults/schema are unchanged. See docs/GROUP-DUPLICATION.md; composed acceptance queues after fixed231–239 and240–244, no broad TODO is checked.

Group-duplication245 development adds Database::duplicate_group and DuplicatedGroup in the already patched dependency: complete raw subtree copy, new current/history identities, current creation/access times only, preserved literal references/location/history metadata and shared resource pools with new owners. Root/link/cycle/resource/lease validation precedes mutation; first-party source bounds, preference transforms and candidate publication remain separate. Only the reviewed mod.rs patch section/hash changes; product/formatting/official/KDBX acceptance is pending. See docs/GROUP-DUPLICATION.md. No broad TODO is checked.

Group-rearrange243 UI contract (development, unverified): optional GroupTree/GroupNode onreorder(uuid,movement,sourceRoot) carries the captured complete root. A shared GroupReorderContext is passed recursively; fixed reorder IDs alone enter nested authorization. No extra IPC/schema. See docs/GROUP-REARRANGE-MENU-LAYOUT.md.

Group-rearrange242 development (unverified): GroupReorder is exactly top/up/down/bottom. Native reorder_group({sessionId,uuid,movement,expectedRevision,token})->EntryQuickEditResult uses the existing quick-edit lifetime offer and group/icon origin queue; frontend validates0/1 change and exact native revision. No config/schema/vendor change. See docs/GROUP-REARRANGE.md.

Frozen240–244 frontend fixture correction (unverified): the fixed catalog is exactly16 ordered categories/157 unique tokens/55 parameterless tokens, retaining43 values and100 repeats. Extracted sequence functions require the current names-only transform source and USERNAME/u closures. Extracted group menu functions require real reorder metadata/context/resolution plus the current derived initializers; root context identity is memoized per root input to match Svelte ownership. Complete original oracles and new fixed-leaf/nested-dangerous-ID/source-root controls remain pending the sole verifier's affected continuation. See docs/TRANSFORM-REORDER-FRONTEND-FIXTURE-REPAIR.md.

Group publication accessor contract: `VaultStore.get()` returns the raw `VaultState | null` publication; the service's writable `state` remains module-private. Page completion compares `vault.get()` with the service result and separately retains the page's Svelte root proxy across `tick()`. Neither `vault.state` nor a raw/proxy cross-comparison is valid. The bounded 240–244 repair and its pending unified continuation are recorded in docs/GROUP-REARRANGE-ACCESSOR-REPAIR.md.

Later group publication accessor repair (development, unverified): duplicate completion has two raw reads, sort completion has one, and subtree expansion completion has two. All use `vault.get()` while keeping their existing raw-result, page-proxy and asynchronous ownership checks. This later repair depends explicitly on the separate frozen 240–244 repair; it adds no public store property, IPC or settings. Baseline and dependency identities are recorded in docs/GROUP-BATCH-ACCESSOR-REPAIR.md; later unified acceptance remains pending.

Reorder service activity correction (unverified): `vault.reorderGroup` captures the existing `topologyRevision` alongside session ID/epoch and requires equality at every existing admission boundary. Successful open/create/close/switch transitions invalidate it, including active A-to-B-to-A with an unchanged original session epoch. Caller callback checks remain additional; the service rejects independently. No public DTO/IPC/global topology behavior changes. See docs/GROUP-REORDER-ACTIVITY-REPAIR.md.

Later group service activity propagation (unverified): duplicateGroup, sortGroups and moveGroupPreviousParent independently capture/check the existing topologyRevision at every existing admission. Epoch/active/caller/lifetime/revision/result and previous-parent raw publication guards remain. Explicit frozen reorder and real staged-reload mover repairs are dependencies; later source is excluded from240–244 acceptance and awaits its own combined verification. See docs/GROUP-LATER-ACTIVITY-PROPAGATION.md.

Group mover snapshot rollback correction (unverified): `entries.rs::move_group` takes ownership of the actual `pending_file_reload` before `mark_dirty` and restores it together with database, dirty/revision/modifiedAt and cached snapshot on snapshot refusal. Effective success still invalidates that old candidate, and boundary no-op never takes it. No DTO/IPC/persistence shape changes. The real encrypted staged-candidate regression and retained original native failure are recorded in docs/GROUP-MOVER-RELOAD-ROLLBACK-REPAIR.md.

Bounded group/Auto-Type 210–230 composite acceptance is complete; see
`docs/GROUP-AUTOTYPE-VERIFICATION.md` for exact frozen sources, retained failures
and supporting-byte reuse. The sole full verify stays RED and the only product
build passes. Coverage is 1,243 distinct frontend cases, 1,483 fully exercised
non-provider native cases plus ACL2, command18, replay40 plus other-platform1
and 24 actual-component scenes/96 PNGs. No broad TODO is checked. Later 231+
is separate; native WebView/OS/IME/input/providers/full-client limits remain open.

Auto-Type240–241 development (unverified): the guide adds a parameterless T-CONV default and separate names-only field/mode builder. Eight canonical mode IDs and16 fixed categories are exposed; numeric/mask admission stays strict. The dialog captures source membership once, defaults to USERNAME/u and preserves source/mode selections without editing the draft. Preview and Insert use the same builder. No config/DTO/IPC change. See docs/AUTO-TYPE-TRANSFORM-GUIDE.md and docs/AUTO-TYPE-TRANSFORM-GUIDE-LAYOUT.md.

Auto-Type239 development (unverified): fixed selection category has PICKCHARS and PICKCHARS:Password:C=3 with parameterKind none, rejecting numeric parameters/nonzero masks. Catalog now has15 fixed categories plus conditional customFields. No native/DTO/config/IPC change. See docs/AUTO-TYPE-CHARACTER-SELECTION-GUIDE.md.

Select-navigation238 development (unverified): shared Select props and value/onchange contract stay the same. Highlight/typeahead never publish; explicit selection checks current expected value and liveness, closing or disabling invalidates pending focus. No config/DTO/IPC change. See docs/SELECT-KEYBOARD-NAVIGATION.md.

Auto-Type236 development (unverified): the CLEARFIELD fixed guide item is parameterless and rejects numeric parameters/nonzero masks. Normal keys remain repeatable. Preview/Insert share the existing builder literal; no DTO/config/IPC change. See docs/AUTO-TYPE-CLEAR-FIELD-GUIDE.md.

Auto-Type235 development (unverified): configured case-insensitive CLEARFIELD plans the official HOME/Shift+END/BKSP/50ms sequence, sharing existing token/placeholder/group budgets. No token, DTO, IPC or config shape changes. See docs/AUTO-TYPE-CLEAR-FIELD.md.

Auto-Type234 development (unverified): fixed literal symbol items generate official brace and ^+%~() escapes, declaring parameterKind none. Numeric parameters and nonzero masks remain rejected; the UI hides controls and uses the same literal for preview/Insert. No native/DTO/IPC/config change. See docs/AUTO-TYPE-SEQUENCE-LITERAL-SYMBOLS.md.

Auto-Type233 development (unverified): optional customFieldNames metadata is normalized by the shared names-only helper inside the initial untrack snapshot. Dynamic S: items use approved literal sequences directly; fixed tokens retain their existing strict builder. Late prop changes do not replace the active catalog. No DTO/IPC/value resolution change. See docs/AUTO-TYPE-SEQUENCE-CUSTOM-FIELDS-LAYOUT.md.

Auto-Type231–232 development (unverified): buildAutoTypeCustomFieldInsertions(names) returns unparameterized {S:Name} items, exact-deduped and bounded4096 names/4096 bytes each/1MiB accepted names. Braces/controls/invalid scalars/standard or ASCII-case ambiguities are omitted. Entry sequence drafts capture visible Save-normalized names; no values, persisted DTO or IPC change. See docs/AUTO-TYPE-SEQUENCE-CUSTOM-FIELDS.md.

Auto-Type229 development (unverified): buildAutoTypeSequenceInsertion(id, parameter?, modifierMask=0) strictly accepts integer masks0–7 only for repeat tokens, emitting ^%+ canonical prefixes. Value/timing tokens require0; two-argument defaults remain compatible. characters has26 lowercase letters/10 digits and repeat metadata. No persisted DTO/IPC change. See docs/AUTO-TYPE-SEQUENCE-MODIFIER-CATALOG.md.

Auto-Type227–228 development (unverified): AutotypeToken adds Modifiers; ReplayStep::Pick carries an optional following modifier state. Shared planning supports prefixes/groups/single-character repeat commands. Terminal values use official brace and metacharacter escapes; picker raw modifier text stays literal. No persisted DTO/config/IPC change. See docs/AUTO-TYPE-MODIFIERS.md; combined acceptance is pending.

Bounded197–209 plus reviewed216 acceptance is complete; see
`docs/GROUP-PROPERTIES-VERIFICATION.md` for frozen sources, retained failures and
supporting-byte reuse. Coverage is1211 distinct frontend cases,1461 fully exercised
non-provider native cases plus ACL2, complete command16 and28 actual-component
scenes/88 PNGs with four manual inspections. All29 canonical stages have composed
passing evidence; the sole full verify remains RED. No broad TODO is checked.
Native WebView/OS/IME/input/providers/full-client and whole-process limits remain
open. Earlier development notes below are historical;210–215 and217+ are separate.

Group property None/omitted and fieldless choices retain their wire shapes; Never, Inherit and Default use empty struct variants so internal-tag Serde rejects payload extras. Read/write DTO plus actual command/validator execute in the affected complete fixture.

Auto-Type226 development (unverified): the fixed insertion catalog exposes43
existing native value placeholders across eight categories, plus the existing
key/timing categories. Exported category order and parameterKind metadata keep
none/repeat/milliseconds contracts independent of presentation. Value commands
reject numeric parameters; no native/DTO/schema/IPC resolution changes. See
docs/AUTO-TYPE-SEQUENCE-VALUE-CATALOG.md; combined acceptance is delegated.

Auto-Type225 development (unverified): the shared dialog preserves raw decimal
parameter text and rejects invalid values without coercion; generated preview
and explicit selection insertion share the fixed builder. Invalid parameters do
not affect main draft Apply. Parameter edits retire pending caret work. No IPC
or persistence change. See docs/AUTO-TYPE-SEQUENCE-PARAMETER-LAYOUT.md;
combined acceptance is delegated.

Auto-Type224 development (unverified): buildAutoTypeSequenceInsertion(id,
parameter?) accepts only fixed catalog IDs, fields without parameters, special
keys with safe integer0–4096 counts and timing with safe integer0–2147483647ms.
Defaults retain short key/default delay literals; malformed values throw a static
category without coercion. No field/IPC/schema/input access. See
docs/AUTO-TYPE-SEQUENCE-PARAMETERS.md; combined acceptance is delegated.

Auto-Type223 development (unverified): keys.rs parses fixed KEY/count commands,
allowing unsigned counts0–4096 and at most16384 individual existing Key tokens.
Pure parsing enforces256KiB/1024 placeholders; direct replay checks key totals
and platform availability before native input. No DTO/settings/schema changes.
See docs/AUTO-TYPE-KEY-REPETITIONS.md; aggregate/terminal/HOTP/replay acceptance
is delegated to the sole verifier on the final assembled batch.

Auto-Type222 development (unverified): EntryEditorDialog opens the shared guide
for the local default or one association identity, capturing session epoch,
original revision, selected group and template generation. Source/revision/
permission/reload/close changes retire nested state; Apply requires the same
owner. Inheritance clears the stored sequence, while custom/default Save retains
literal whitespace. Suggestion reads and errors remain owner-bound; final Save
still uses the existing entry transaction and batch mode omits Auto-Type. See
docs/AUTO-TYPE-SEQUENCE-EDITOR.md; combined acceptance is delegated.

Auto-Type220 development (unverified): the shared editor captures initial mode,
custom text and inherited text once, retaining drafts across loading/suggestions.
Typing/insertion converts the displayed inheritance to custom without changing
its captured preview. Apply validates the selected mode and returns retained
custom text; parents ignore invalid custom text when inheritance is selected.
Actual selection replacement and delayed caret work repeat ownership guards.
No vault/input/IPC API. See docs/AUTO-TYPE-SEQUENCE-LAYOUT.md; acceptance is delegated.

Auto-Type221 development (unverified): GroupPropertiesDialog's nested editor
captures the local mode/text and applies only to that same writable owner. The
page owns lazy suggestions with a separate request and view/epoch/revision/source
guards; errors do not block local editing. Main Save/Close/mutation handlers
refuse while nested editing, with the main body inert. Group save remains one
existing patch/candidate. See docs/AUTO-TYPE-SEQUENCE-EDITOR.md; acceptance is
delegated with210–222 at the final assembled ref.

Auto-Type219 development (unverified): get_auto_type_sequence_suggestions uses
sessionId/groupUuid/expectedRevision and the existing caller-owned worker/source
queue. AutoTypeSequenceSuggestions contains revision/groupUuid/groupSequence/
sequences; root/descendants/current entries/associations plus official defaults
contribute exact deduplicated literals, never history or resolved field values.
Whole-response limits and source/epoch/revision guards preserve all-or-refuse
behavior. Strict TS copying requires the effective/default sequences in the list.
No settings/KDBX/mutation surface. See docs/AUTO-TYPE-SEQUENCE-SUGGESTIONS.md for
limits and the retained culture-sort difference. Combined acceptance is delegated.

Auto-Type218 development (unverified): AutoTypeSequenceMode/AutoTypeSequenceEdit
describe local inherit/override drafts. Literal text and UTF-16 insertion helpers
reject NUL, broken surrogate pairs, invalid selections and output over64KiB UTF-8,
without resolving any field or executing keys. Fixed catalogs reuse existing
recipes and bilingual labels. No IPC/settings/KDBX change in this unit;
see docs/AUTO-TYPE-SEQUENCE-EDITOR.md. Combined acceptance is delegated.

Group-properties216 repair (awaiting affected acceptance): fieldless tagged
expiry never, Auto-Type sequence inherit and icon default use zero-field Rust
struct variants. Serde deny_unknown_fields therefore rejects surplus payload
members instead of discarding them as unit variants did. Kind-only wire objects
and mutation behavior are unchanged. Preserve the original197–209 rejection
failure and let the sole verifier exercise the repaired composed source.

Group-properties215 development (unverified): GroupInheritedTags captures the
copied original ancestor list and owns only local source UUID/tag-index browsing.
Shared source/tag Select controls use bounded previews; readonly TextFields show
complete raw values. Stale-source/noninteger/out-of-range/busy callbacks refuse.
GroupPropertiesDialog adds the conditional inheritedTags section and General
shortcut without changing its patch. Combined acceptance is delegated;
see docs/GROUP-INHERITED-TAGS.md.

Group-properties214 development (unverified): GroupPropertyValues adds required
inheritedTags: GroupInheritedTagSource[] with actual uuid/name/raw tags. Native
uses the existing bounded parent walk, omits untagged ancestors and reverses to
root-to-parent order.4096 tags/1MiB complete source-name/UUID/tag bytes and4096
bytes per name/tag bound projection. TS copies reject sparse/unknown/duplicate/
self sources; own-tag arrays also reject sparse holes. No patch/settings/KDBX
schema change. UI follows; combined acceptance is delegated;
see docs/GROUP-INHERITED-TAGS.md.

Group-properties212 development (unverified): groupPropertyUuidRepresentations
validates a canonical UUID and returns32 uppercase Hex digits plus Base64 of its
16 bytes in literal text order. GroupPropertiesDialog captures these readonly
display values from the copied actual source UUID, including real-root identity.
No DTO/patch/IPC/storage change. Combined official/utility/UI acceptance is
delegated; see docs/GROUP-PROPERTIES.md.

Group-properties211 development (unverified): page drafts capture readOnly with
view/epoch/revision. Read admission permits readonly native sources; permission
changes retire the owner, while Save independently requires writable source.
GroupTree/recursive nodes receive explicit allowReadOnlyProperties capability;
only General/Auto-Type entries may dispatch readonly. The dialog readonly prop
keeps text selectable and Custom Data browsing local; no DTO/IPC/schema change.
Combined acceptance queues after197–209; see docs/GROUP-PROPERTIES.md.

Group-properties208 development (unverified): the shared property draft adds
customDataRemove. Its builder validates exact unique originating keys and copies
only pending removals into the general/Auto-Type/icon patch. Custom Data viewing,
32-row pages, cross-page selection and undo stay local until the one Save.
Raw metadata values remain readonly; no config/browser/native schema changes.
Combined acceptance is delegated; see docs/GROUP-PROPERTIES.md.

Group-properties206 development (unverified): raw group customData is a bounded
sorted CustomDataEntry list, with exact empty/absent/string/base64 values and
subsecond UTC modification metadata. Optional customDataRemove copies exact
unique existing keys before await; native validates membership before cloning.
Deletion joins the same property candidate and one touch/publication/rollback;
unselected values, entry/history/meta maps remain raw. UI is next and combined
acceptance is delegated; see docs/GROUP-PROPERTIES.md. Full parity stays open.

Group-properties205 development (unverified): GroupPropertiesLocalDraft adds
icon with raw/default/custom identity helpers. Nested EntryIconDialog applies
only the exact picker draft; outer save emits changed icon/general/Auto-Type in
one patch. GroupPropertiesDraft owns lazy previews with an independent request
generation, source/revision admission and bounded existing service. Saving waits
for that owned preview read; successful previews are reused, failures retry on
reopen. Source/visual/native acceptance remains queued; see docs/GROUP-PROPERTIES.md.

Group-properties204 development (unverified): raw DTO adds nullable iconIndex
and customIcon; optional icon patch chooses default/builtIn/custom. All69 and
existing-source UUID validation shares group_icons::resolve_group_icon_selection
with the unchanged standalone command. General/Auto-Type/icon publish one candidate;
no-op/default48 preserve raw fallback. TS copies exact DTO/patch shapes. UI and
unified acceptance remain next; see docs/GROUP-PROPERTIES.md.

Group-properties203 development (unverified): native normal/root Auto-Type
actions open GroupPropertiesDialog with a captured initialTab. General/Auto-Type
sections share GroupPropertiesLocalDraft and produce one minimal copied patch;
nullable/empty own sequence and unchanged inherited display are not rewritten.
Parent enable labels and readonly inherited sequence come from the202 DTO.
Browser keeps legacy reduced forms. UI/contract/native acceptance remains queued;
see docs/GROUP-PROPERTIES.md. Full GroupForm/SprEngine/platform work stays open.

Group-properties202 development (unverified): raw DTO adds autoTypeSetting,
autoTypeSequence and searchingInherited/autoTypeInherited/autoTypeInheritedSequence.
The autoType patch has optional tri-state enabled and inherit/override sequence;
literal65536-byte strings and nullable/empty no-op storage are preserved. Source
ancestors are walked iteratively with cycle/missing/100000-node refusal. TS copies
and native whole-patch candidate publication agree; UI/verification remain next.
Both native group sequence lookup paths now use literal nonempty semantics.
See docs/GROUP-PROPERTIES.md; full GroupForm/SprEngine/platform work stays open.

Group-properties200 development (unverified): get_group_properties returns raw
real UUID/name/notes/tags/nullable searching and expiry flag/date with origin.
update_group_properties accepts optional literal metadata, finite searching and
tagged expiry, publishing one candidate with same-value refusal. Navigation DTO
and settings remain unchanged; see docs/GROUP-PROPERTIES.md. Evidence delegated.

Root-group197 development (unverified): set_group_icon_selection admits the exact
root sentinel and resolves it in the originating database. Root snapshots carry
effective icon/customIcon with existing scalar mappings; no DTO/settings/KDBX
schema changes. Service/page source guards and shared picker/manager return remain;
see docs/ROOT-GROUP-ICON-SELECTION.md. Runtime evidence is queued after183–196.

Icon-management183–196 bounded composite acceptance is complete; see
`docs/ICON-MANAGEMENT-VERIFICATION.md` for frozen sources, retained original
failures and reviewed supporting-byte reuse. Coverage is1175 distinct frontend
cases,1451 fully exercised non-provider native cases plus ACL2,56 specialized
KeePass cases,11 complete icon-command groups and24 actual-component/Page
scenes/148 PNGs with four manual inspections. Full pinned official method/library
bodies execute69 enum/11 rename/4 depth65 deletion/2 import/partial import/9
filename vectors (4 filename agreements/5 explicit differences). All29 canonical
stages have composed passing evidence; the only full verify remains RED. No
broad TODO is checked. Real native WebView/OS/IME/input/provider/SAF/system picker,
full .NET/GDI+/client parity and whole-process/arbitrary-depth limits remain open.
Earlier development notes below are historical;197 onward is a separate batch.

Resource-history196 development (unverified): vendor EntryRef/EntryMut and
attachment/icon reverse owners use current owner IDs plus complete Vec<usize>
paths. Relative historical navigation, XML reconstruction and import/duplicate
preserve real nested ownership; vendor debug serde now uses path arrays.
No renderer/settings/KDBX schema change; see docs/RESOURCE-HISTORY-PATHS.md.

Icon-history195 development (unverified): native pending_history_icons counts
EntryTrack custom-icon owners and is skipped by serde/cleared on clone.
has_pending_history covers both resources at existing clone/import/merge gates;
try_remove returns CustomIconPendingHistoryError without mutation on a lease.
No renderer/settings/KDBX contract change; see docs/CUSTOM-ICON-HISTORY-LEASES.md.

Group-icons194 development (unverified): transient useDefault/returnDefault flags
preserve null reset across manager return; newly imported UUID clears the flag.
Folder48 remains a local preview until Apply sends null. No persisted/native
contract change; see docs/GROUP-ICON-SELECTION.md. Runtime evidence delegated.

Bounded 166–182 composite acceptance is complete; see
`docs/TAG-QUICK-EDIT-VERIFICATION.md` for frozen sources, original failures and
reviewed dependency closures. The gate covers 1,158 distinct frontend cases,
1,443 fully exercised non-provider native cases plus ACL2, eight complete-command
cases, 47 specialized KeePass cases, 13 direct official comparisons and 27 actual
official policy vectors. Actual-component coverage is 20 scenes/140 PNGs with four
manual inspections across five themes, two locales and 1280/320px. All 28
canonical stages have composed passing evidence; the only full verify stays red.
No broad TODO is checked. Earlier 153–165 acceptance remains historical; later
183–194 is excluded. Native WebView/OS/IME/input/providers/system picker, full
.NET/WinForms culture, whole-process memory/CPU/queue and nested-history icon-path
indexing remain open.

Custom-icon history index repair: the existing vendor entry-specific and bulk
attachment reindex APIs also rebuild current/direct-history custom-icon entry
owners. EntryTrack drop and existing age/count/size/delete history callers reuse
them, preserving icon bytes, pool objects and group owners. The 166–182 affected
native/provenance gate remains delegated; see docs/CUSTOM-ICON-HISTORY-INDEX-REPAIR.md.

Entry/maintenance command lint repair: the five mutation entry points in
entry_quick_edit.rs, entry_tags.rs and maintenance.rs retain their named IPC
arguments and injected Tauri dependencies, with function-local
`#[allow(clippy::too_many_arguments)]` matching existing commands/vault.rs policy.
The serializer drops its unused History import. The 166–182 affected lint gate
is delegated; see docs/ENTRY-MAINTENANCE-COMMAND-LINT-REPAIR.md.

Custom-previews193 development (unverified): transient reactive picker drafts carry
loading/unavailable/error state alongside copied PNG maps. Manager combines same-
revision/catalog-lifetime reads; returning reuses only complete current previews.
Snapshot caches and persisted contracts remain unchanged. See docs/CUSTOM-ICON-PREVIEWS.md.

Custom-previews192 development (unverified): get_custom_icon_previews takes
sessionId/expectedRevision and returns origin, PNG UUID map and unavailable UUIDs.
Read-only byte copies are bounded512/3MiB/12MiB; preview PNG output is256KiB each
and16MiB URLs total. vault.getCustomIconPreviews validates copied replies without
state publication. The internal CustomIconPreviewInput alias names the existing
`(String, Zeroizing<Vec<u8>>)` raw UUID/image pair without changing data or IPC.
See docs/CUSTOM-ICON-PREVIEWS.md; assembled evidence pending.

Group-icons191 development (unverified): GroupFlow icon selection is now a nullable
EntryIconSelection plus captured revision and exact-target/current predicates.
Reactive GroupIconDraft retains source/view/epoch/UUID; CustomIconDraft explicitly
returns to entry/group/standalone with optional groupUuid. No persisted field.
See docs/GROUP-ICON-SELECTION.md; assembled runtime evidence remains delegated.

Group-icons190 development (unverified): set_group_icon_selection accepts real
group UUID, nullable EntryIconSelection, expectedRevision and lifetime token;
returns changed0/1 plus masked VaultState. vault.setGroupIconSelection copies
requests and validates offer/reply with source/epoch/page guards. Builtins0–68,
existing custom UUIDs and null reset are explicit; no settings schema change.
See docs/GROUP-ICON-SELECTION.md; assembled evidence remains pending.

Custom-icons189 development (unverified): toolbar canManageIcons is a transient
default-false menu admission. CustomIconDraft adds explicit entry/standalone return
mode; standalone has no entry UUIDs and carries the existing catalog/source token
and revision. No persisted settings or native DTO change; see docs/CUSTOM-ICON-FILES.md.

Custom-icons188 development (unverified): native picker helpers return path/name
records or tagged file/folder destinations, retaining source identity in the page.
Android PNG saves now use image/png. Imported ordered UUIDs seed a one-time manager
selection and pending entry-picker selection after revision/catalog refresh;
export counters do not replace vault state. No settings schema is added; see
docs/CUSTOM-ICON-FILES.md for remaining direct verification and entry points.

Custom-icons187 development (unverified): import_custom_icons accepts copied
files[{path,name|null}], expectedRevision and catalog token, returning fresh UUIDs
and a full-icon state. export_custom_icons accepts UUIDs, file/folder destination,
revision/token and returns exported/failed counts only. Both TS services recheck
session/epoch/page around strict settings flush and invoke. Native reserves one
shared icon/persistence worker; file/decoder/export buffers stay native and import
states retain normal previews. See docs/CUSTOM-ICON-FILES.md.

Custom-icons186 development (unverified): native prepare_custom_icon normalizes
common raster inputs to bounded PNG; import_custom_icons creates64-or-fewer fresh
unreferenced pool records in one candidate, returning ordered UUIDs/state.
Export PNG retains existing geometry. File IPC follows in187; see
docs/CUSTOM-ICON-RASTER-POOL.md for decoder/pool/resource boundaries.

Custom-icons185 development (unverified): keyed page manager consumes184 catalog
identity and copies rename/delete selections; own mutations adopt new revision
and reload metadata. External revision clears stale catalog; tab/close/reload
retires the draft. Returning entry picker uses new revision and surviving exact
UUIDs without applying an icon; see docs/CUSTOM-ICON-MANAGEMENT.md.

Custom-icons184 development (unverified): get_custom_icon_catalog returns
source token/revision and metadata rows with UUID/name/time and separate current,
historical and group counts. rename_custom_icon/delete_custom_icons take explicit
sessionId/revision/token; writes return changed/state with full icons. Native
and TS/service contracts are connected; see docs/CUSTOM-ICON-MANAGEMENT.md.

Custom-icon183 development (unverified): native Entry/Group icon_builtin() and
set_icon_custom_with_builtin retain optional raw IconID under the effective
custom UUID. Both XML fields survive modeled current/history/group conversion;
merge/restore/exchange carry both. Effective frontend DTO/IPC remains unchanged.
See docs/CUSTOM-ICON-FALLBACK.md; direct and combined proof is pending.

Entry-icon182 development (unverified): the page copies selected UUIDs, first
entry effective icon and bounded native custom-icon data before showing a keyed
draft. Captured view/epoch/revision and raw callback identity gate confirmation;
nested scalar selection is copied before shared setEntriesIcon admission. The
custom list refuses malformed/remote/empty URLs and bounds512 IDs/4Mi each/16Mi
aggregate. Native commands/settings schemas remain as181; decoded image and
full custom-icon management evidence stay open. See docs/ENTRY-QUICK-EDIT.md.

Entry-icon181 development (unverified): set_entries_icon takes source
sessionId/uuids/revision/token and selection {kind:builtIn,index:0..68} or
{kind:custom,uuid}. Existing custom IDs only; missing icons refuse. Service
copies nested scalar selection before offer/strict-flush. Replies changed/state;
see docs/ENTRY-QUICK-EDIT.md for native effective-icon and fallback boundaries.

Entry-color178 development (unverified): set_entries_color takes explicit
sessionId/uuids, null or exact #RRGGBB color, expectedRevision and token.
Native RGB equality skips no-ops; replies contain changed/state. Shared
mutateQuickEntries owns copied args and offer/strict-flush/epoch guards for
color and expiry. See docs/ENTRY-QUICK-EDIT.md; final batch checks are delegated.

Entry-expiry176 development (unverified): entry_quick_edit_offer returns
token/revision; set_entries_expiry takes explicit sessionId, uuids, now/never,
expectedRevision and token, returning changed/state. Native Now captures UTC
minus one second; Never retains dormant expiry dates. See docs/ENTRY-QUICK-EDIT.md.

Entry-tags173 development (unverified): entry_tag_offer(sessionId,
expectedRevision) returns token/revision; mutate_entry_tags takes explicit
sessionId, copied uuids/tags, add/remove, expectedRevision and token. Replies
contain changed count and public VaultState only. Native persistence/worker
ownership and effective-change history publication remain source-bound;
service refuses stale epoch/view admission around offer/strict config flush.
See docs/ENTRY-TAG-MENU.md; final batch checks are delegated.

History-retention172 development (unverified): serialize.rs count/size retention
and single-version deletion now use History::retain_indices instead of cloning
and rebuilding snapshots with add_entry. Retained bodies/order/nesting remain
exact; attachment reindex and existing candidate transactions still own removal.
No current content/time/IPC changes; see docs/OLD-HISTORY-MAINTENANCE.md.

Old-history170 development (unverified): maintenance offer adds historyDays with
365 fallback; oldHistory accepts optional historyDays (0–3650 integer), both
Tauri/Rust and TS agree. Candidate remembers native MaintenanceHistoryDays,
returns deleted top-level version count and changed=0. Zero deletions preserve
state only when the day metadata is already identical. No automatic save or
current-version mutation; see docs/OLD-HISTORY-MAINTENANCE.md.

History-retention169 development (unverified): the existing vendor types/mod.rs
patch adds History::retain_indices, removing membership without cloning or
flattening retained bodies. Bounded age planning, owning-entry attachment
reindex and candidate publication follow170–171. Other upstream files are
unchanged; see docs/OLD-HISTORY-MAINTENANCE.md.

Tag-view167 development (unverified): nullable tagEntryIds distinguishes inactive
from active-empty/refused tag views. The page binds exact names to current
view/epoch without query/config serialization or remembered-option writes.
Accepted advanced search clears the exclusive tag mode. See docs/TAG-FIND-MENU.md;
combined evidence is pending.

Tag-view166 development (unverified): the transient public-tag index contains
only existing group/current tags and entry IDs, including inherited tags and
empty tagged groups. No DTO/config/IPC/persistence changes; native empty arrays
remain authoritative. Exact-name JSON menu identity avoids query encoding loss.
See docs/TAG-FIND-MENU.md; combined evidence is pending.

Search/tag/menu153–165 bounded contracts are verified; see
docs/SEARCH-TAG-MENU-VERIFICATION.md. Required tags are positive, quoted, exact
current-own-tag conditions (128/4096 UTF16), independent of keyword inversion.
Native tagNames, including [], are authoritative; editable text uses comma,
semicolon, Tab and fullwidth comma while keeping duplicate order/interior spaces.
The serializer refuses lossy lists; explicit RepairTags preflights a private
candidate and reports changed tag lists with deleted0. No-op/publication rollback
retain session state, history/resources and protected import source archives.
Actual local save/reopen and complete synthetic command/service/page paths are
covered. Tag-specific remote/separate-key/scoped output and full platform/memory
proof remain open. Historical139–152 records below retain their original scope.

Search/menu/regex139–152 bounded composite verification is complete; see
docs/SEARCH-MENU-REGEX-VERIFICATION.md for frozen sources and retained failures.
Coverage is1096 frontend tests,1423 fully exercised non-provider native tests,
ACL2, command11, replay30 and40 actual-component scenes/120 PNGs. All28 final
gate stages have passing current/source-matched evidence; the single original
full verify remains red. Replacement40 retains35 agreements/5 differences;
public search68 retains57/11. Native WebView/OS/IME/provider/input, full .NET/
SprEngine and nested-history depth65 remain open. No broad TODO is checked;
later153–165 is separate. Earlier130–138 records remain historical.

Transient ranges and exact keyed drafts remain outside saved query/profile
schemas. Page acceptance precedes filter/last-used writes; source/view/symbol
epoch/deleted-target refusal execute. validate_advanced_search_query is main-only,
uses Matcher::new and reads no vault. Its independent permit stays with the
worker through caller abandonment/panic; copied-query service returns fixed
codes only. See NATIVE-SEARCH-VALIDATION.md and SEARCH-DRAFT-OWNERSHIP.md.

Native advanced-search130–138 bounded composite verification is complete; see
docs/NATIVE-ADVANCED-SEARCH-VERIFICATION.md for frozen source, retained failures
and dependency-closure reuse. Coverage is1077 distinct frontend tests,1416 fully
exercised non-provider native tests, ACL2, seven complete command groups and24
actual-component scenes. One full verify remains red;28 final stages have passing
current/source-matched evidence. Original68 public official vectors retain57
agreements/11 differences; full native/.NET/SprEngine and platform parity remain
open. The History factory flattens nested bodies, so nested-history depth65 was
not exercised. No broad TODO is checked. Earlier130–138 notes below describe
this bounded implementation, not later139–150 development.

Search-profile136 verified bounded implementation: utils/search-profiles.ts owns copied
finite query snapshots and exact-name save/replace. AdvancedSearchDialog loads
the editable name, labels updates explicitly, rejects invalid names/queries and
explains named keyword/tag persistence. Existing config duplicate normalization
retains all legacy queries. No schema/IPC/CSS/token is added. See
docs/SEARCH-PROFILE-EDITING.md; batch verification is sealed in NATIVE-ADVANCED-SEARCH-VERIFICATION.md.
Native advanced-search130–132 verified bounded implementation: current/named/last-used
queries add false-default searchInHistory/derefData and finite password scope.
advanced_search_entries/cancel_advanced_search are independent main-only commands;
NativeAdvancedSearchResult returns revision and IDs only. Actual source/view/epoch
and caller-owned cancellation gate ID publication. Browser refuses native modes.
See docs/NATIVE-ADVANCED-SEARCH.md; this is covered by the130–138 composite.

Advanced-search103–129 bounded composite verification is complete; see
docs/ADVANCED-SEARCH-VERIFICATION.md for frozen source and retained failures.
1061 distinct frontend tests,1405 fully exercised non-provider native tests,
24 actual-component scenes and68 official search cases (57 agree/11 differences)
are covered. All13 worker guards pass in the ordinary parallel suite; production
CPU/queue behavior is unproved. One full verify remains red;27 final stages have
source-matched success evidence. Tag delimiter/trim round-trip, hidden-value/full
.NET/SprEngine and native WebView/platform limits remain open. No broad TODO is
checked. Earlier103–129 preparation notes describe the now-exercised scope.

Search127–129 verified implementation adds always-serialized own tagNames arrays on native
entry/group DTOs, with optional legacy/browser TS hints. Search normalizes copies
and resolves group ancestry from the complete snapshot. Explicit custom values
exclude protected/linked placeholders. See docs/ADVANCED-SEARCH-VALUE-BOUNDARIES.md.

Advanced-search124–126 verification (bounded composite verified): fieldNames searches independent
present standard/visible custom names. Native stringFieldNames metadata is sorted
and authoritative even when empty; projection reads keys only and retains value
masking. TS/Rust finite scopes and shared compact UI carry the new code. Internal
reserved/empty custom names remain excluded. See docs/ADVANCED-SEARCH-FIELD-NAMES.md;
this source is included in the sealed103–129 composite.

Advanced-search121–123 verification (bounded composite verified): false-default matchAllTerms
adds bounded quoted/negative AND terms over public scopes; regex keeps the whole
pattern. TS/Rust last-used/named contracts and actual dialog draft actions carry
the flag, without automatic keyword/tag persistence. Parser uses four official
ASCII separators and quote grouping;4096 UTF-16 units/128 terms/NUL refusal are
explicit limits. No CSS/token is added. See docs/ADVANCED-SEARCH-TERMS.md;
this work is included in the sealed103–129 composite.

Advanced-search118–120 verification (bounded composite verified): optional finite fields arrays
combine public scopes with OR then one inversion. TS/Rust preserve legacy absent
selection and explicit empty arrays. Prepared needsGroupPath controls lazy path
construction; shared RadioGroup optional checkbox mode reuses all existing CSS.
Remembered options still omit keyword/tag text. Apply/Cancel/Load/Reset and
actual keyboard/config/legacy checks have bounded composite evidence. See
docs/ADVANCED-SEARCH-FIELD-SELECTION.md; full official search remains open.

Advanced-search115–117 verification (bounded composite verified): groupName/groupPath are finite
TS/Rust named-query and last-used field codes. PreparedAdvancedSearch.test takes
optional public SearchGroupContext; useEntryFilter supplies actual parent-group
metadata and lazily caches root-inclusive newline paths by snapshot-root identity.
Default all-fields and existing display paths remain independent. See
docs/ADVANCED-SEARCH-OPTIONS.md for contracts and sealed combined evidence.

Advanced-search112 UUID scope verification (bounded composite verified): an explicit UUID radio
scope searches the public entry identity, including its original form and a
validated32-hex uppercase form (KeePass ToHexString), preserving regex anchors.
All-fields default and candidate group policy remain unchanged. TS/Rust named
query and last-used field whitelists accept uuid; no secret fetch or new IPC.
Actual scope/config/matching evidence is recorded; see docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search109 group admission verification (bounded composite verified): false-default
ignoreGroupSearching inversely maps KeePass RespectEntrySearchingDisabled.
Only an explicitly applied advanced query can include search-disabled groups
within the already selected subtree; ordinary browsing, Quick Find, Auto-Type,
recycle-bin scope and group settings remain unchanged. TS/Rust named queries,
finite last-used options and actual shared dialog controls carry the switch.
Combined inheritance/component evidence is recorded; see docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search107 expiration verification (bounded composite verified): excludeExpired is a
false-default current/named query and last-used option, independent of Quick
Find. Prepared filtering captures one current instant, uses a valid expires
value with <= boundary and otherwise the legacy snapshot flag; onlyExpired
shares that predicate. UI activation of either expiration mode clears the
other, while forged contradictory queries match nothing. Existing query/draft
persistence boundaries remain. See docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search106 case mode verification (bounded composite verified): caseSensitive defaults
false in current/named queries and finite last-used options on TS/Rust. Actual
prepared text/regex matching uses the chosen case mode; UI, Load/Save/Apply and
local Reset are connected. This uses existing JavaScript text/regex semantics,
not complete .NET InvariantCulture/Regex compatibility. No protected-value read
or search text persistence is added. See docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search103–129 verified contract: general.lastUsedSearchOptions contains
only the finite legacy field code, optional fresh concrete fields array, and
regex/matchAllTerms/caseSensitive/exclude/onlyExpired/excludeExpired/
ignoreGroupSearching/onlyFavorites/requireQualityCheck booleans. The default is
exclusive all with false flags; text/tag conditions are never saved automatically.
TS strict normalization and native container defaults/save/reload are exercised.
See docs/ADVANCED-SEARCH-VERIFICATION.md for exact source and limits.

Recent/text 97–102 bounded composite verification: frontend 1013, 1399 fully
exercised non-provider native tests, 11 new native groups and 36 actual-component
scenarios. Official casing 84 retains 18 explicit differences. The only full
verify remains red; original 100ms oracle isolation and uncovered continuation
are separate. Aggregate resource refusal is unresolved; full MRU/SprEngine/platform
parity remains open. See docs/RECENT-TEXT-OPTIONS-VERIFICATION.md.
No broad TODO is checked.

Auto-Type transforms100-102 implementation: T-CONV adds fixed
u/upper/l/lower, base64-dec and hex-dec modes to the same resolver/terminal-output
contract. No IPC/config schema changes. Strict decoded UTF-8, shared budgets and
existing password-reference metadata/HOTP ownership remain. Unicode casing is
locale-independent and decoders are enhancements; see docs/AUTOTYPE-TEXT-DECODERS.md.

Recent-database97-99 implementation: general.recentFilesMax is a
default12 integer0-100 in TS/Rust, with0 disabling/clearing paths and names.
normalizeRecentFiles accepts a capacity; full/native normalizers and the three
related updateGeneral keys prune paths/names together. rememberRecent uses the
saved capacity. No IPC or vault schema change; bounded native/synthetic save/load checks passed.
See docs/RECENT-DATABASE-SETTINGS.md for fallback and platform limits.

Display fonts94-96 combined verification is complete for the bounded local-font
implementation: frontend1006,1388 fully exercised non-provider native tests,
replay29, options38/30 and24 actual-component theme/locale/width cases. Two
credential entries are default opt-out; native WebView and complete AceFont
remain open. One full attempt and uncovered continuation retain initial failures;
see docs/DISPLAY-FONT-SETTINGS-VERIFICATION.md. No broad TODO is checked.

Display fonts94-96 implementation: general.standardFont and
passwordFont use DisplayFont{enabled,family,customFamily,size,sizeUnit,bold,italic,underline,strikeout}, with independent
false/default/empty/0/px/false/false/false/false defaults in TS/Rust. Strict booleans, preset or
bounded quoted local families and zero/integer8-20px/fractional6-15pt normalization use the existing settings save/load path.
settings-bootstrap applies standard base-size precedence and independent
password tokens without extra IPC or vault/credential schema fields. Native
old-config/load and actual bootstrap/normalizer checks are pending. See
docs/DISPLAY-FONT-SETTINGS.md for override and platform limits.

Password-reference91–93 bounded verification is complete: strict serde types,
old/default policy, false/true fresh save/load and normalized bad-file fallback
are covered. The complete current prompt/replay selectors pass; no wire secrets
are introduced. See docs/PASSWORD-REFERENCE-CONFIRMATION-VERIFICATION.md for
source receipts and limits.

Password-reference91–93 development (historical plan): general.showRefPPlhConfirmDialog
is true-default strict TS/Rust bool. ConfigStore.password_reference_confirmation
reads only that scalar. AutotypeContext adds nonsecret password_reference_used,
set by actual P/reference-chain compilation and preserved through existing
fast paths/finalization. Native prompt Request adds serialized kind Characters /
PasswordReference; confirmation requires zero length/count, hidden=true and
empty-position explicit acceptance. Existing current/reply/cancel IPC owns it;
preview is refused for confirmations. See docs/PASSWORD-REFERENCE-CONFIRMATION.md;
all current context/fixture literals must retain their secret cleanup assertions.

Encrypted88-90 composite verification is complete; see
`docs/ENCRYPTED-KDBX-EXPORT-VERIFICATION.md` for exact source hashes and limits.
The gate covers992 frontend and1382 ordinary native tests, ACL2, complete-command
selectors38/30, official KeePassLib32 and actual-component previews26. Initial
failures and affected continuation remain recorded; no second full verify was
run. Synthetic symlink/8.3 availability, native WebView/OS/provider, foreign
metadata and process-memory limits remain open. The two command slice changes
borrow the selected keyfile path without changing admission or credential scope.

Encrypted export88–90 development (unverified): database.exportMasterKeySpec
has TS/Rust false defaults and strict TS bool normalization. The saved scalar
getter encrypted_export_preferences returns parent/separate-key/open/show flags.
Desktop export_kdbx accepts path, existing XmlExportScope, optional ExportKey and
sessionId; guarded password plus optional keyfile path is present exactly when
the saved key policy is true. It returns ExportResult{postActionFailed}. The
service copies arrays/key shape before await and flushes(true). The native copy
serializes KDBX4.1 using loaded cipher/KDF/compression without adopting source
credentials or state; all/root preserves complete modeled data, subset uses the
XML selection rules. Config/native/official/source-invariance checks are pending.

The runtime reload/download/merge entry points use captured authorized bytes and admitted consumers. The legacy reload_file/prepare_file_reload and persist_remote_refresh/persist_remote_merge wrappers compile only under cfg(test), preserving domain and ownership fixtures. vault re-exports prepare_local_open and the two legacy remote consumers only under cfg(test). RemoteRefreshJob stores its transport Arc only in tests; runtime transport ownership stays in RemoteRead before secret preparation.

Source-read command boundaries use the nonsecret VaultSession::has_unsaved_changes
and has_lifetime getters. The latter compares only the live lifetime for an
already committed remote upload; it does not require the captured revision or
base hash to remain unchanged. Private session fields remain private.

# Data Contracts

43–60 integration retains25–30 tray flags/defaults/strict boolean normalization and the nonsecret TrayPreferences getter. tray_preferences is a compatibility facade to the one tray_settings runtime; the earlier500ms observer is replaced by one Windows visibility hook. The original prepare_hide/finish_hide reservation, configuration-read refusal and successful-only cache are retained, without a mutex across Tauri APIs. These extensions and all43–60 feature behavior remain pending unified verification.

Keyboard layout batches64–66 development (unverified): IntegrationSettings.autoTypeAdjustKeyboardLayout / Rust auto_type_adjust_keyboard_layout is strictbool/defaulttrue, with existing camelCase/container defaults and explicit native default_true. TS malformed/missing input falls back to the saved value ortrue. ConfigStore.autotype_adjust_keyboard_layout copies onebool at each input boundary; this follows the official live flag read and does not extend the safety-policy revision tuple. Main-only autotype_layout_supported()->bool reports Windows plus a valid current-thread HKL; no HKL/window/title crosses IPC. The shared Auto-Type toggle uses updateIntegration with existing persistence. LayoutGuard is created/dropped inside the actual replay worker, including cancellation/error/unwind, and is never transferred through IPC or moved from the main thread. TCATO wire/WM_CHAR and all previous state/status/HOTP contracts remain unchanged. Native/TS default/type/roundtrip, source contracts and actual controls await fixed unified verification.

Window actions batches61–63 development (unverified): GeneralSettings.minimizeAfterAutoType / Rust minimize_after_auto_type is bool/defaultfalse under existing camelCase/container defaults. TS normalization accepts booleans only and falls back to the saved false-default value; native bool serde rejects malformed types. ConfigStore.autotype_window_preferences copies only(minimize,alwaysOnTop), without AppConfig/credential clones. Main-only IPC autotype_window_supported()->bool is Windows capability, autotype_focus_lease({sessionId})->{id,remainingMs}|null uses the actual captured active lifetime and native foreground. autotype-focus-lease events contain{id,active} only and never authorize an exemption. Lease limits are32/120s; frontend shares the existing1000ms IPC deadline/250ms revalidation with menu and character-picker leases. Commands auto_type/autotype_pick/auto_type_otp keep their existing state/status/consumed-HOTP replies; post-minimize depends on private ReplayOutcome::Completed in the worker, not those admission replies. Actual roundtrip/IPC/contracts and combined regressions await the fixed queue.

Pending batches58–60: IntegrationSettings.autoTypeInterKeyDelay (TS number/Rust i32, camelCase) defaults to -1 for old configs. Native custom serde accepts integer JSON, maps invalid types to -1 and clamps -1..i32::MAX; normalize_config also clamps typed negatives. TS normalizeAutoTypeInterKeyDelay accepts finite integer numbers and normalizes the existing fallback when input is malformed. The native ConfigStore.autotype_inter_key_delay getter copies only that scalar. Each replay reads it at actual execution start; changes affect the next replay, so the existing live safety revision/tuple stays unchanged. Global -1 selects35ms and0 selects1ms; inline DELAY= accepts u32 and includes true0. tcato_send remains the same command name/arguments/Result<(),String> wire shape while becoming async. Type/serde/load/save/reload/fixture/command verification is pending.

1Password per-website matching and history are deliberate non-mappings, not gaps: every `overview.urls` record becomes protected `1Password Website N URL`/`N Label` custom fields in source order (empty, duplicate and raw strings stay distinct, labels never become keys or rules), and source history stays inside the protected source JSON instead of fabricating native History snapshots. The history-representation evaluation is settled (2026-12-18): source history is not promoted to native History because partial source records cannot form complete historical entries; docs/ONEPASSWORD-SOURCE-HISTORY.md records the decision. The reason the fields do not broaden automatic matching is recorded in the website-rules contract above: official 1Password scopes per website while SecPivot's KPRPC accuracy is entry-wide with an entry-level `blockedURLs` veto, and the official 1PUX format page (retrieved 2026-12-18) documents only label/url on URL objects, so no behaviour-setting encoding is claimed. The per-website mapping decision is settled: keep the raw URL records archived and do not infer a browser policy; docs/ONEPASSWORD-URL-BEHAVIOR.md records the decision. Metafile icon decoding uses a bounded hand-written EMF/WMF admission parser documented in docs/CUSTOM-ICON-METAFILES.md, with hard caps on records (4096), objects (256), points (32768) and coordinates (±1e6). Any record it does not model returns INVALID before native decode, and decoding is Windows-native only. Extending coverage further needs a real GDI+ reference to compare against, so the remaining item is bounded rather than open-ended. Recursive SprEngine (decided 2026-12-13): **not adopted**. The single pass stays authoritative because rescanning replacement text would turn a field value containing `{PASSWORD}` into an executable placeholder — a stored-data-to-execution escalation. If it is ever revisited, the non-negotiable conditions are: replacement text is never rescanned, any nesting comes from the sequence author's own text with an explicit depth limit, and the 1024-placeholder / 256 KiB budgets still bound the work. Same reasoning applies to the .NET numeric and regex dialects, which stay on the single-pass path.

Recursive SprEngine is a safety trade-off, not a missing feature: `autotype::values::expand` walks the sequence once and its replacement text is never rescanned, which is what stops a field value containing `{PASSWORD}` from becoming an executable placeholder; the same single pass bounds work with MAX_PLACEHOLDERS (1024) and MAX_EXPANDED_BYTES (256 KiB). The official SprEngine resolves nested references, so adopting it means giving up that injection guard or adding an explicit depth/allow-list design first. .NET numeric and regex dialects ride on the same decision. Auto-Type text transforms are a set of deliberate design choices rather than gaps: the one-pass T-CONV compiler implements `u`/`upper`, `l`/`lower`, `base64`, `base64-dec`, `hex`, `hex-dec`, `uri` and `uri-dec`; both parameters are parsed completely before any field resolves so a field value can never rewrite a delimiter or the mode. The Raw and field-driven-mode question is decided (2026-12-18): official `SprEngine.PerformTextTransforms` splits parameters before compiling them, but compiles the mode and skips Auto-Type escaping for `raw`, so raw output re-enters sequence interpretation; SecPivot keeps fixed source-level modes and terminal escaped output, and deliberately rejects `raw`, dynamic mode, extra parameters and unknown-mode fallback (docs/AUTOTYPE-TEXT-DECODERS.md). Nested conversion and recursive TOTP belong to recursive SprEngine, and Unicode casing is locale-independent Rust mapping rather than .NET current-culture parity. IPv6 URL HOST now uses System.Uri's eight bracketed four-digit uppercase hexadecimal groups across supported schemes. IDNA hosts deliberately remain canonical lowercase ASCII A-labels rather than copying runtime-dependent Unicode System.Uri.Host display; docs/AUTOTYPE-HOST-SHAPE.md records the decision and prepared cross-scheme tests. File, mailto and the remaining .NET Uri components have their own executed comparisons in the sealed G4 report. Character picker selection policy is settled: `PICKCHARS:<Field>:<options>` and the legacy `PICKPASSWORDCHARS:<n>` parse with official option split (single `=`, trimmed case-insensitive keys, last-write wins) for `count`/`c`, `hide` (true/yes/enabled/checked/1 and false/no/disabled/unchecked/0), `id`, `conv`, `conv-offset` and `conv-fmt`; standard fields map to their uppercase names and anything else becomes a custom `S:<name>` source. A `count` above zero requires exactly that many selected UTF-16 units, indices may repeat, and an index that would split a surrogate pair or address a NUL refuses the selection (picking_tests covers "A😀B" with [1,2,0] → "😀A", [0,0,3] → "AAB" and refusal of [1,0,0]). Request, id and encoded payloads are bounded and the encoded form never prints its source. Character picker positions are UTF-16 code units, matching the official Windows PChar semantics: `pending.source` is a `Zeroizing<Vec<u16>>`, every selected index must address an existing non-NUL unit, and an accepted selection is re-validated with `String::from_utf16` before the worker rebuilds the text from its own source (renderer text is never trusted). An out-of-range, duplicated-by-count or NUL index refuses the reply. Cross-platform focus handling remains a device check. Character picker batches55–57 development (not a green gate): Character-picker desktop IPC: char_picker_supported()->bool; char_picker_current()->Request|null (id,length,count,hidden,remainingMs); char_picker_focus_lease()->{id,remainingMs}|null; char_picker_reply({id,indices,hidden,accept})->{selected:string|null,source:string|null}; char_picker_cancel({id})->void. All handlers require main. Events char-picker-request and char-picker-close carry only metadata/ID. Explicit reveal alone returns text, with source additionally requiring security.unhideButtonAlsoUnhidesSource=true. TS/Rust normalize the new opt-in boolean to false for missing/invalid input. ConfigStore.char_picker_preferences borrows only hiding and column-presence flags, never remote credentials. Source compilation retains deferred HOTP preparation/finalization behavior; cancel after consumption retains the unsaved counter state. Contracts/round trip and native/WebView execution await unified verification.

## Pending password visibility batch52–54

The five security booleans are rememberHidingPasswordsMain=false, hidePasswordsMain=true, separateHidingSettings=false, hideInEntryWindow=true and unhideEmptyData=false. TS defaults/strict normalization and native container defaults/deserializers agree; malformed hide flags fail to true and malformed opt-in flags fail to false. Only booleans persist. Initial get_config/browser load forces hiding before publication unless remembering is enabled; ordinary setting writes do not reset an explicit View choice.

VaultEntry adds optional emptyCustomFields: sorted names of directly empty visible custom values, with reserved/invalid/linked fields excluded. Protected text remains absent and the existing hasPassword hint supplies password emptiness. Missing hints mean unknown, never empty. This does not change entry input, KDBX field protection or credential commands. Native serialization/domain/config load/roundtrip and renderer verification are pending; history emptiness is outside this batch.

services/password-hiding.ts installs one main-renderer lifetime subscription to vault.tabs, retaining only open session IDs across settings navigation. New IDs reset hidePasswordsMain when remembering is off; ordinary tab switches do not. utils/password-hiding.ts owns that topology comparison and the bounded-concurrency VisiblePasswordCache. Cached plaintext is keyed by exact visible VaultEntry objects; hide/scroll/column removal/narrow summary/replacement/destruction invalidate generations. Page reads capture SessionViewGuard and native session epoch, reject busy/close/reload and changed entry objects. EntryDetail reads use their own visibility generation and existing keyed source guard. Editor initialization uses independent or main/visible-password-column settings and publishes only hideInEntryWindow on valid-owner close, including Cancel. All described behavior is developed, not yet verified.

Batches49–51 pending: GeneralSettings retains existing trayShowOnlyIfTrayed/trayGrayIcon/traySingleClickDefault, strict bool/defaultfalse in TS and container-default Rust serde; no other field/default changes. Desktop main-only tray_icon_capabilities()->{showOnlyIfTrayed,grayIcon,singleClickDefault}; visibility requires a successfully installed Windows main-window hook, gray requires a tray/bundle icon, click preference is Windows-only. ConfigStore::tray_preferences()->Result<TrayPreferences,String> copies these scalars only. Successful set_config schedules bounded refresh; execution rereads saved policy on the main thread, never applies the captured older settings snapshot. No renderer timer, window visibility argument or new secret payload. Windows false click default now selects DoubleClick; true selects left-button Click/Up. Other platforms keep prior click behavior and ignore unavailable preferences. All persistence/capability/native/UI checks await unified verification.

Batches46–48 pending: desktop main-only application_idle_lock_supported()->bool; application_idle_lock_observe({sessionId,workspaceSessionIds})->Result<Option<String>,String>; application_idle_lock_activity({activityToken})->Result<bool,String>. Only IDs cross IPC, never keys/coordinates/field contents or renderer timestamps. Native observe requires live worker, actual visible/focused window, saved enabled policy, active/full workspace IDs and no close; one UUIDv4 lease expires after30s and binds SessionEndSignal plus all history lifetimes. Observe does not advance the native deadline; activity compares old expiry before updating it. ConfigStore::application_idle_seconds()->Result<u32,String> reads existing0–240 auto_lock_minutes, no schema/default change. TicketKind distinguishes global input stamp/application activity UUID and Ticket::ready now takes AppHandle; initial2.5s admission and final saved seconds/full native lifetimes stay distinct. Worker teardown emits main-only background-idle-capability:false; frontend generation rejects late supported replies and restores the existing timer using monotonic shadow remaining time. background-idle-lock and close_all_vaults retain43–45/37–39 wire shapes; no heartbeat or new close command. All new contracts await unified verification.

Batches43–45 pending native idle contract: remove global_idle_lock_request registration/renderer invoke; global_idle_lock_supported reports an installed, live Windows worker plus scalar input capability. The process timer invokes the existing admitted globalIdleToken path internally through close_workspace_for_idle, keeping seconds/lifetime/first-admission guards and native save confirmation. background-idle-lock is main-only publication with {requestId:UUIDv4,phase:"closing"|"closed"|"retained",closedSessionIds:string[]}; only closed carries actual wiped IDs, up to1024, and no field/path/input text is published. The listener validates shape, tracks native closing independently of renderer invokeClose and reconciles current native sessions in the topology queue; closed IDs revoke their epochs immediately. Native clipboard cleanup reads ConfigStore::clipboard_lock_enabled and reuses the owned-record routine; credential cleanup reads the current remember-password preference and native captured paths, without IPC credentials. Existing close_all_vaults parameters/result stay unchanged. Prior31's observable vaultClosePending now composes renderer commands with independently owned native request tokens. Config defaults/ranges are unchanged. Unverified extension; OS suspend and prompt completion remain distinct from renderer suspension.

The fixed37–42 composite gate covers911 source files and915 frontend tests
(906 retained unchanged successes plus9 affected checks). Native1340 tests combine
1331 retained successes,8 affected transform checks and1 isolated unchanged URI
check; ACL2/bins/docs also pass. Ten new native groups cover config reload and
terminal conversions;21 complete-production synthetic groups exercise idle
timestamps, tickets, close admission and guarded exit. Repaired replay14, values
command15 and list/system29 groups pass. Eighteen mounted Security/Editor previews
cover light/dark/custom at1280/320px, support/refusal, numeric writes and exit masks.
Official complete parameter-parser/text-transform bodies execute54 literal cases:
49 agree,4 invalid percent/UTF-8 cases deliberately refuse and legacy .NET URI
punctuation differs. CompileInternal/TransformContent remain identity seams.
Original failures and exact supporting-source reuse remain recorded; this is not
one green verify. Real Windows/WebView/exit/input/clipboard, other-platform idle,
complete SprEngine/.NET Uri/client compatibility and process erasure remain partial.

Batch40–42 adds no IPC, schema or default. expand_values keeps its String and
FnMut(&str)->Result<Option<String>,AutotypeError> contract; T-CONV parsing calls
the same resolver for known parameter fields, then returns escaped terminal
text. Default/preflight/finalization stages therefore retain the same reply
and HOTP lifetime contracts. Transforms share256KiB/1024 limits with the outer
sequence; malformed/syntax/unsupported and budget errors use static categories.
The mode is fixed source text (base64/hex/uri/uri-dec), exactly two source
parameters; embedded fields cannot alter delimiters or mode. HOTP/keys/nested
transforms in parameters are rejected before stateful finalization. New child
values/transforms.rs must be copied with values.rs into future native fixtures.
Native/fixture checks and49 official literal cases agree; strict errors and legacy
URI punctuation differences are explicit. Complete recursive parity remains pending.

Batch37–39 verified bounded contract (supersedes34–36 close return):
security.lockAfterGlobalSeconds is strict integer0–86400/default0; strict bool
exitInsteadOfLockingAfterTime/alwaysExitInsteadOfLocking defaultfalse. The native
ConfigStore::idle_lock_preferences returns only(u32,bool,bool), no credentials.
global_idle_lock_supported()->bool and global_idle_lock_request()->Option<String>
are main-only. close_all_vaults gains optional globalIdleToken/timedIdle and
returns bool indicating a guarded native exit was scheduled after successful
closure. Copy/system/global tokens are mutually exclusive; copy/system cannot
be relabelled timedIdle. VaultStore.closeAll(whenCurrent?,copyWindowToken?,
systemLockToken?,globalIdleToken?,timedIdle?)->Promise<boolean> always flushes
strictly and preserves normal cleanup. invokeClose<T=void> forwards its result
without changing pending/failure refresh semantics and retains31's
vaultClosePending. lockVault retains Promise<void>, forwards token/timed options
and minimizes only a successfully empty workspace without a scheduled exit.
Only initial global ticket admission checks input/expiry; final wipe checks
all workspace lifetimes and enabled unchanged seconds, permitting save dialogs.
Config reload, complete production adapters and actual lock-function controls
pass the composite gate; real native IPC/exit behavior remains unverified.

Entry-list GeneralSettings fields are strict bool with defaults false/false/true.
Native wrong types use these defaults; TS malformed partial input retains the
caller's explicit fallback. ConfigStore copies only the three flags. Main-only
entry_list_values(sessionId, revision, entryIds, columnIds, requestId) accepts
UUIDv4 and256 IDs/32 columns, returns revision/options/cells in camelCase.
Cancellation compares request UUID and actual permit ownership. The service
strictly flushes preferences, retains source/epoch/close guard and does not commit
a snapshot. The controller validates policy, requested cells and current view.
Root fields and aliases share destination-field recursion frames, so cycles
retain their token without duplicating suffix text. Passwords, protected/linked
custom fields and known OTP seeds remain masked; reserved otp is absent from the
public custom-field DTO and expands to empty. No projection cell is needed for
a masked/nonreference field. REF @P stays literal; @O reads public values only.

System-lock batches82–84 development (unverified): security.lockOnWindowMinimize
joins lockOnSessionSwitch/lockOnSuspend/lockOnRemoteControlChange with strict
false defaults. ConfigStore.system_lock_preferences copies four bits; the
Windows try_system_lock_preferences never waits or clones AppConfig. Main-only
system_lock_capabilities returns {sessionSwitch,suspend,remoteControlChange,
windowMinimize} from actual hook/WTS installation. Native-lock and dialog scalar
getters avoid copying remote credentials. HWND admission captures <=1024 bounded
nonsecret IDs/lifetimes before queuing, with a two-second initial deadline.
The native worker invokes close_workspace_for_system_native(app,token,keep_rpc).
The existing close_all_vaults.systemLockToken wrapper remains single-use and
cannot coexist with copyWindowToken. Initial and final admission compare the
complete open workspace, supported saved reasons and original lifetimes; the
ordinary close transaction separately checks edits/saves. A prompt can outlive
the initial deadline. Native background-system-lock emits only
{requestId:UUIDv4,phase:closing|closed|retained,closedSessionIds:string[]}.
services/system-lock.ts performs pending/topology reconciliation and strict
policy flush, without lock/clipboard/window calls; IDs may be bounded non-UUID
registry identifiers. Remount reconciles missed notifications. Shared
finish_background_lock(app,paths,timed) uses empty-workspace admission for
owned clipboard/credential cleanup and current minimize/exit policy. System
events use timed=false; idle workers use timed=true. The native dialog callback
owns DialogActivity even if its awaiting caller is aborted. Queue reservation
and Attempt Drop release busy/ticket state after cancellation/error/unwind.
All current helper bodies, old adapters and fixture dependency closures need
the sole verifier's combined gate; no tests were run by the developer.

The fixed31–36 composite gate covers899 source files,906 passing frontend tests,1330 native tests through retained whole-suite results and affected8/unchanged isolated URI1 continuation, plus ACL2. Fourteen new native groups cover config/list/workspace identities.29 complete-production synthetic groups cover list commands, system tickets/hooks and close adapters;36 actual-component previews cover three themes at1280/320px. Failed runs and corrected test-oracle assumptions remain recorded; this is not one green verify. Real Windows/WTS/WebView/clipboard/input, other-platform listeners, full SprEngine/.NET Uri and process erasure remain unverified.

Fixed batches4–12 are verified as a composite gate with retained failures and affected/remaining continuation. Frontend coverage combines744 unchanged successes,109 repaired-file checks and5 new picker checks (858); native1274 first ran1272 pass/2 fail, then the unchanged100ms URI oracle passed in isolation. The old zero-second clipboard test attempted a Windows binary-read API and returned Err; no contents were logged or persisted. It now requires explicit LIVE opt-in and returns a skip without it; that skip is not clipboard behavior evidence. Quick Find affected3, ACL2, contract, Clippy and final formatting pass.66 actual-component synthetic previews cover11 surfaces in three themes at1280/320px. Actual Windows/WebView, OS focus/input/clipboard, Android/provider and independent complete official semantics remain partial.

Quick Find adds general.quickFindSearchInPasswords and quickFindDerefData,
both false by default in TS and Rust. Appearance > Display uses the shared
SettingToggleCard; strict normalization and native container serde defaults
preserve old configuration. ConfigStore::quick_find_settings reads only these
flags and quickFindExcludeExpired, without cloning remote credentials.

Main-only quick_find_entries takes {query, sessionId, revision, requestId};
requestId is UUIDv4. It reads saved native preferences and returns only
{revision, options: {searchInPasswords, derefData, excludeExpired}, entryIds}.
cancel_quick_find takes {requestId} and cancels only that current request.
Both commands use static QUICK_FIND_* errors. The query enters Zeroizing before
validation; matches, expanded values and query text are never returned or saved.
The worker holds the addressed session/registry during its read, checks revision
and close/cancel state, and yields QUICK_FIND_BUSY rather than waiting for the
active session mutex. Query permits cancel superseded work and compare identity
plus Arc ownership before clearing their slot on Drop.

services/quick-find.ts owns120ms debounce, UUID requests, finite BUSY/CANCELLED
retry and readiness. +page flushes preferences strictly before invoking and
checks controller generation after the flush. SessionViewGuard, renderer epoch,
revision, query and preference identity reject stale results, including A→B→A.
The native ID getter synchronously rejects stale IDs before effects rerun;
handleQuickFindSubmit waits for ready() and a render tick before native-result
focus; its guards also retain the captured browseGroup, advanced query and revision.
Native nonempty ordinary Quick Find uses the private search pipeline; advanced
search stays separate and browser demo keeps its existing public metadata filter.

Native search supports ASCII whitespace/quoted AND terms, negative terms and
bounded //case-insensitive regex//, standard/custom values, inherited tags,
group paths/names and UUIDs. EnableSearching inheritance limits result rows;
REF target resolution also catalogs disabled-searching rows. The recycle-bin
subtree is excluded from both rows and references as a SecPivot protection.
Password search is opt-in; enabling dereference can nevertheless match a password
referenced from another field, and the setting explains that behavior.

Read-only expansion covers TITLE/USERNAME/PASSWORD/URL/NOTES, S:custom,
URL:RMVSCM/SCM/HOST/PORT/PATH/QUERY/USERINFO/USERNAME/PASSWORD and REF targets
T/U/P/A/N/I plus custom-name targets, searching T/U/P/A/N/I/O. O searches
custom values. Unknown/invalid references and cycles retain their literal;
missing recognized custom values and invalid URL components expand to empty.
No command, environment, OTP or macro execution occurs. Rust url parses URL
components; .NET Uri canonicalization/default-port and non-HTTP details remain
an interoperability boundary, requiring an independent oracle. This new search
resolver does not change the older Auto-Type helper's REF search semantics.

Limits are4096 query bytes/128 terms,100000 rows/64 group levels,64KiB values
and expansion,4096 inherited entry tags,32 expansion levels,2M budget steps,
64MiB processed bytes and2s deadline. Limit/cancel errors discard the whole
result. Secret field/term/expansion/lowercase buffers are Zeroizing; parsed URL
serialization is reclaimed into Zeroizing on Drop. Parser/library temporaries,
framework query copies and whole-process erasure are not claimed. Native domain/config/controller and synthetic UI checks pass; complete AppHandle command concurrency and independent resolver oracle remain partial.

Text-preview batch adds general.dataEditorWordWrap (strict bool/default
true) and dataEditorFont {family,customFamily,size,sizeUnit,bold,italic,underline,strikeout}. TS/Rust container defaults
agree on default/empty/0/px/false/false/false/false. Family accepts default/mono/sans/serif/custom;
size accepts0, integer8–32px or finite fractional6–24pt; sizeUnit defaults topx.
The TS utility supports a current fallback and returns a fresh font object;
settings writes replace the nested object. Zero size follows secondary UI font,
default family keeps the existing preview font and an explicit family maps only
to preset local CSS stacks or one bounded quoted local family name. No arbitrary
CSS declaration or remote font resource is stored.
Word-wrap toggling changes only pre white-space/word-break and horizontal scrolling;
font/bold/italic are presentation. No vault/attachment IPC, bytes or external editor
contract changes. DataEditorSettings is shared between Appearance Display and the
preview's nested DataEditorSettingsDialog. Full AceFont/RichText/content editing
is not implemented. Old-config/native write/reload and actual controls/text preview/theme-width synthetic verification pass; native WebView/provider and complete AceFont remain partial.

The verified23–24 subset adds {DT_YEAR/MONTH/DAY/HOUR/MINUTE/SECOND/SIMPLE}
and their DT_UTC_ variants. One UTC instant and its local offset are captured
on the first date token and shared by all14 components; SIMPLE is yyyyMMddHHmmss.
No value is loaded from entry/config/renderer fields. platform/autotype/metadata.rs
also supplies URL:RMVSCM/SCM/HOST/PORT/PATH/QUERY/USERINFO/USERNAME/PASSWORD.
SCM/RMVSCM now use the raw first colon before URI validation: absent/leading
colon gives an empty scheme, absence preserves the full removal value, and
removal skips exactly two forward slashes. Case/spaces/Unicode/backslashes
remain literal; inputs over64KiB UTF-8 or containing control characters reject.
These two projections admit cmd/file/mailto/relative text without execution.
The remaining seven parts admit absolute HTTP(S)/WS(S)/FTP, single mailto authority
and explicit file URIs
within the existing control and UTF-8 limits. Explicit file URIs later
normalize backward separators and internal literal spaces. File query text
joins PATH and QUERY is empty; explicit file PATH decodes one layer of escaped
dots/slashes/backslashes before pinned path compression, retaining other escapes
and fragment separation; boundary whitespace and network URI whitespace/
backslash refusal remain. See docs/AUTOTYPE-FILE-URI-NORMALIZATION.md and
docs/AUTOTYPE-FILE-QUERY-REPAIR.md and
docs/AUTOTYPE-FILE-PATH-ESCAPE-REPAIR.md for the original mismatches and
continuations. A later bounded repair applies the same one-layer
dot/separator decoding to WS(S) PATH before compression; the extra pass stays
absent for HTTP(S)/FTP, and implicit DOS/UNC paths keep literal percent signs. An
empty-authority explicit file source with a literal drive marker must use a
literal root separator; encoded separators, other trailing text, and an empty
remainder refuse. Encoded colons/bars in the first path segment are ordinary
rooted text, and a real authority retains UNC ownership. The G4 comparison
(docs/AUTOTYPE-URL-VERIFICATION-20261207.md) remains the historical record of
the two former differences; independent System.Uri/native and unified
acceptance for this repair belong to docs/AUTOTYPE-URI-ESCAPE-PARITY.md. Later rooted
implicit DOS/UNC paths normalize separators and escape raw percent/query/fragment
characters, allow internal spaces and retain literal SCM/RMVSCM. Invalid roots,
device hosts, host-only UNC and boundary whitespace refuse; no file is opened.
Three metadata/two actual entry groups are prepared for the next composition,
not frozen G4. See docs/AUTOTYPE-IMPLICIT-FILE-PATHS.md. Network URLs
require a nonempty authority. File allows an empty host and original DOS-rooted
forms; relative/non-DOS single-slash file sources refuse. File PORT is -1, PATH
removes the parser-leading slash only for original DOS-rooted input, and original
localhost hosts are preserved. DOS PATH normalizes its drive bar to colon;
a discarded non-DOS authority must pass pinned host validation before HOST
restoration. FTP question-mark/query text becomes encoded PATH with empty QUERY;
HTTP(S) query prefixes and known HTTP(S)/FTP ports retain their existing rules.
Parser output stays encoded and all components remain terminal text.
Invalid parsed component URLs reject the sequence instead of official invalid-URI
empty substitution. Plain {URL} and other native command-launch behavior retain
their existing ownership. These stricter component bounds and terminal source
policy are explicit product behavior, not complete .NET Uri/SprEngine parity.
Five additional native groups are prepared for the later assembled gate; see
docs/AUTOTYPE-LEXICAL-URL-PROJECTIONS.md. FTP adds two prepared complete projection/entry groups;
see docs/AUTOTYPE-FTP-URL-COMPONENTS.md. Three additional file-URI groups are
prepared for that same later gate; see docs/AUTOTYPE-FILE-URL-COMPONENTS.md. They are not executed PASS evidence.
Values flow through the same native literal escaping and expansion bounds.
Official literal projections cover140 date and63 ordinary HTTP(S) components;
empty-query and capture/terminal-value boundaries pass native checks. Official
IPv6 long-zero and Unicode IDNA outputs differ from this parser's compressed
IPv6 and punycode. Full .NET Uri/SprEngine semantics remain partial.

The complete G4 repair fb18a556 corrects only three executed trigger sources:
DOS PATH maps an ASCII drive bar to colon; a discarded non-DOS file authority
supplies HOST only after pinned Host::parse validation; FTP question-mark/query
text becomes encoded PATH and QUERY is empty. Literal SCM/RMVSCM, UNC PATH,
localhost, credentials, fragments and bounds retain their existing owners.
Two complete groups append; the sole old FTP PATH/QUERY expectation changes,
with complete original-file inverse preservation. Original1689PASS/1RED/four
ignored and four official/native differences remain retained; final affected
sole-verifier acceptance is pending. Future implicit/normalized file/mailto/
WebSocket development is outside G4. See docs/AUTOTYPE-FILE-FTP-PROJECTION-REPAIR.md.

Later metadata.rs mailto_component admits a nonempty single authority without
slashes/path/list syntax. Encoded credentials/query remain terminal, PATH is
empty, explicit source ports survive (including80) and the default is25. Pinned
host/port validation and existing whitespace/control/64KiB/output bounds apply;
no mail/DNS/network/launch or renderer credential transfer occurs. Two metadata/
one actual entry groups are prepared for the next eleven-group composition,
outside G4; four obsolete negative-only rows have complete inverse preservation.
See docs/AUTOTYPE-MAILTO-URL-COMPONENTS.md. Official/native execution remains pending.

Later ws/wss admission reuses the existing pinned special-URL parser and default
ports80/443, with explicit nondefault ports, encoded credentials/path/query and
terminal source/output/HOTP ownership unchanged. No network connection or IPC/UI/
configuration surface is added. Two metadata/one actual entry groups append to
byte-identical prior fixtures. Together with implicit/explicit file and mailto,
the next composition has14 prepared groups; G4 stays separate. Actual official/
native acceptance is pending. See docs/AUTOTYPE-WEBSOCKET-URL-COMPONENTS.md.

Saved/associated/group Auto-Type sequence preparation now resolves requested
standard fields only, plus case-insensitive {S:Field}, {UUID} (uppercase32hex),
{GROUP}, {GROUP_PATH}/{GROUPPATH} and {GROUP_NOTES}. Group paths use official
dot separators and exclude the topmost ancestor except for root entries.
Custom values use native linked-field getters; ambiguous case-only field names
or missing fields reject. Every resolved value, including REF, is terminal
literal text; nested field/command execution is deliberately not supported.
Entry sequence input is at most64KiB, expanded text256KiB,1024 placeholders.
Comments are removed first. Native compile validation precedes minimizing/input.

{TIMEOTP} selects TOTP independently of a coexisting HOTP, shares one computed
code across occurrences and permits read-only sessions. {HMACOTP} is deferred
by pure preparation and finalized by desktop input callers under the same
originating lock. All occurrences consume once through the existing atomic
OTP candidate/snapshot path, after full token/size validation; malformed seeds,
read-only or exhausted counters refuse. Cancel/failure after consumption retains
dirty state. auto_type and autotype_pick now return the existing AutoTypeOtpResult
shape {state,status}, with no code/seed in the wire reply. vault.autoType and
vault.autoTypePick publish masked state at their captured origin/epoch before
handling replay failure; their public result stays Promise<void>.
Native global/menu HOTP emits browser-vault-changed with no payload; refresh
reads current masked state/tab summaries. Entry-menu lease retains ID/deadline
and advances only its previously admitted consumed origin. Replay admission
precedes field/seed resolution and binds the post-consumption source.
Completed describes helper return, not native delivery.19–24 native value/OTP
transaction tests, actual service/picker publication and15 complete command/menu
controls pass. The menu keeps lease ID/deadline/phase and advances only the
admitted origin while its ActivityPermit remains held. Complete SprEngine and
real native IPC/input remain partial.

Desktop auto_type_otp requires {sessionId:string,uuid:string,kind:"hotp"|"totp"}.
It returns AutoTypeOtpResult {state:VaultState|null,status:"completed"|"cancelled"|
"failed"}; state is masked and present only after HOTP counter consumption.
No OTP seed/code travels in this command's arguments or result. Preparation
errors are fixed categories. Replay refusal still returns consumed HOTP state;
vault.autoTypeOtp captures origin/epoch and commits it before reporting status.
The page suppresses stale feedback. Completed means the replay helper returned,
not proof of OS input delivery. Browser/Android reject this desktop command.
Supported fields include legacy HmacOtp/TimeOtp/otp and official separated
HmacOtp-/TimeOtp- secrets/parameters. Native saved-sequence OTP compilation passed the19–24 composite gate described above; full SprEngine remains incomplete.
Extracted command5 groups, native KDBX/rollback and actual service/source publication tests pass. Real IPC/input and complete SprEngine remain unverified.

totp_code now returns OtpCodeResult {code:TotpCode,state:VaultState|null}; the
public vault.totpCode method still returns TotpCode to its consumers. Native
HOTP consumption plus masked state publication is atomic: snapshot failure
restores the counter and session metadata. Service origin/epoch guards commit
HOTP state before returning the code; late closed/replaced responses reject.
TOTP/Steam return state:null. Contract, native counter/history/rollback and service out-of-order/closed/replaced/parked-owner tests pass; real WebView/provider remains unverified.

otp_fields.rs decodes KeePass's first nonempty Secret/Secret-Hex/Secret-Base32/
Secret-Base64 per selected kind. TOTP defaults SHA1/6digits/30seconds, accepts
HMAC-SHA-1/256/512 plus SHA1/256/512 aliases, and supports 1..8 digits and uint32
period. Blank/zero length/period use official defaults. Missing HOTP counter is
zero. Invalid numeric/algorithm/encoding or counter overflow rejects instead of
defaulting to a different credential; each seed input is bounded to64KiB.
Native HOTP precedes legacy HOTP/Steam, then native TOTP precedes legacy TOTP.
Explicit advanced actions choose their requested kind independently. Known OTP
seed custom fields are masked in ordinary/history DTOs even when stored ordinary;
storage protection is unchanged by a code read. Explicit custom-field access remains.

`general.showAdvAutoTypeCommands` defaults false with strict TS/native bool
normalization and safe wrong-type fallback. `general.autoTypeCtxFlags` defaults
0x2b; integers0..127 normalize to(value&0x7b)|1, all invalid shapes use0x2b.
Title is mandatory; the password bit is excluded. AutotypeCandidate adds optional
url/notes/sequence/comments,
omitted unless enabled in the actual picker; username becomes empty when hidden.
Display copies are single-line, at most4096 UTF-8 bytes including ellipsis.
Title, user name, URL and notes are compiled like the official chooser
(UIUtil.CreateEntryList): `{REF:…}` is dereferenced through the same resolver as
sequences (T/U/P/A/N/I only, so a reference can never address a password), a
dangling reference keeps the raw text, and every other placeholder such as
`{PASSWORD}` stays literal. Verified by
picker_columns_compile_field_references_like_the_official_chooser_without_credentials. Sequence preview is raw and may contain user
literal text; replay resolves independently by the existing native token.
No password field is added to this DTO. Native128 masks and real config round-trips pass; synthetic component keyboard/long-text previews cover three themes and1280/320px.

ColSequenceComments(0x40) prefers !-prefixed raw comments, strips their marker
and joins them with " - "; otherwise it joins all comments. With that column
enabled, the sequence preview removes balanced {C:...} comments; display-only
parsing never dereferences fields. Disabled comments preserve raw sequence preview.
Live hiding and next-request enabling follow the existing column contract.

`integration.autoTypeSafety` persists allowInterleaved, cancelOnWindowChange,
cancelOnTitleChange (all false) and abortOnWindows (empty), matching KeePass.
TS independently normalizes booleans; Rust uses container serde defaults.
ConfigStore validates the complete list before writing: at most128 input lines,
trimmed/deduplicated nonempty filters,4096 UTF-8 bytes each, no CR/LF/NUL;
//...// regex bodies use the existing256-byte/100000-size Rust regex bounds.
Errors expose a category/line number only. validate_autotype_abort_windows
accepts {patterns} and returns normalized strings without changing configuration.
The settings panel retains an independent draft, validates it before update,
and requires a successful persistence flush on Apply. ConfigStore's replay
revision advances only after successful policy/dash-setting persistence;
unchanged per-character reads avoid the configuration mutex and credential clones.
Invalid hand-edited native lists are refused at replay admission, never truncated.

Desktop replay APIs take AppHandle: run_sequence/run_sequence_guarded,
execute_tokens and focus::send_text_to_foreground. Credential-producing manual,
selected, matched-global and TCATO commands admit ReplaySession before native
preparation, bind its nonsecret lifetime/revision under the same active/registry
locks after preparation, then transfer the exact permit through
run_sequence_admitted or send_text_to_foreground_admitted. TCATO binds after HOTP
counter mutation. VaultSession::autotype_origin and
VaultSessions::autotype_origin_current check active/parked origin and workspace
close admission; no origin or credential payload is added to IPC. Entry-menu
run_sequence_guarded composes the existing captured source/focus/activity guard
with the shared policy and retains the entire ActivityPermit until thread exit.

`general.minimizeAfterOpeningDatabase` and startMinimizedAndLocked mirror
MainWindow.MinimizeAfterOpeningDatabase and Application.Start.MinimizedAndLocked
(false). Opening controller readiness is emitted after master-key/KDF review;
prepare_open_window_minimize accepts {sessionId} and returns a nullable opaque
2-second token; complete_open_window_minimize consumes {token,sessionId} against
active-end/native preference/window checks. Startup applies only in native setup,
which starts with empty vault state and never reads a saved master credential.

`general.focusResultsAfterQuickFind`, focusQuickFindOnRestore and
focusQuickFindOnUntray mirror the three KeePass MainWindow booleans (all false).
TS normalizes each boolean independently; Rust GeneralSettings container defaults
load old/partial config. The display settings page reuses existing toggle cards.
Desktop window-search-focus emits {requestId,sessionId,reason:restore|untray};
consume_window_search_focus receives {requestId,sessionId} from the main window
and consumes only a matching two-second ticket. Tickets retain a nonsecret active
end signal so switching/closing/reopening cannot revive stale focus requests.

`integration.checkHotKeys` defaults true in TS/Rust and is normalized as an
independent strict boolean. Container serde defaults retain older config loads.
The desktop main-only `check_auto_type_hotkey` takes no renderer arguments and
returns nullable `{layoutId, character, shortcut}`. ConfigStore reads only this
flag and shortcut, without copying remote credentials. The native result checks
the exact Ctrl+Alt+A accelerator and Polish primary layout language. Windows10
1607+ uses a fake256-byte key state and bounded8 UTF-16 units with ToUnicodeEx
flag4; older systems/other OSes return null. No key state read/input injection.
`appSettings.disableHotkeyWarning(whenCurrent)` stages false only in the existing
persistence queue; the visible store changes after a current successful masked
acknowledgement. A failed false snapshot is replaced with current settings before
retry. Cross-field edits keep the existing queue's superseding semantics.

General adds entryListAutoResizeColumns=false and alternatingRowColor="" in
TS/Rust defaults with native container serde compatibility. Normalization is
strict boolean and existing validHex/valid_hex accepts only empty/RGB/RGBA.
Appearance > Display publishes through updateGeneral; invalid hex remains a
local draft. EntryTable receives autoResizeColumns/zebraColor from +page.
Auto-resize is display state only: fixed34px/70px icon/action columns are
reserved, visible data columns receive equal units from clientWidth-1, with
the existing30px minimum. Window/list/visible order/mode changes reset runtime
manual overrides; pointerup still persists the resized column width, and
pointercancel restores the grid without saving. Turning auto-resize off uses
the persisted manual widths. Default behavior remains the fixed-width layout.
Custom zebra color defaults to the semantic theme; group-only parity remains
stable across virtual slices and hover/selection colors retain priority.
Native reload, layout truth tables and actual ResizeObserver/zebra/theme-width synthetic checks pass; real pointer resize and opt-in mobile full columns remain partial.

general.minimizeAfterClipboardCopy=false and security.clipboardClearOnExit=true
mirror KeePass MainWindow.MinimizeAfterClipboardCopy/AceSecurity.ClipboardClearOnExit.
TS/Rust defaults and strict boolean normalization preserve older config; native
container serde defaults supply missing values. Appearance > Window reuses
copy_window_action_supported and its shared toggle; Security > Clipboard adds
a desktop-only toggle gated by clipboard_exit_clear_supported. Both native
adapters currently support Windows, without claiming other-platform execution.

CopyWindowPermit captures DropToBack/Minimize from saved native preferences;
Minimize takes priority. record_copy/take/finish retain existing clipboard
generation, deadline, active origin lifetime/revision and close transaction
checks. current_action checks the captured action again at final dispatch;
flag changes cannot turn an old ticket into a different window operation.
Renderer copyValue captures the choice and checks view/epoch/revision/settings
before admission; sensitive locking still precedes the window action. Native
entry-menu copies use the same precedence and preserve their source/generation
and captured action across save prompts. Native/renderer locking and
minimizeAfterLocking remain independent. ConfigStore's new narrow getters copy
only two window flags or the exit flag, without cloning remote credentials.

Clipboard Publication adds one (generation, WipeTask) owned record containing
only a zeroizing SHA-256 fingerprint, format and optional native sequence.
Native text, renderer text scheduling and binary exchange record it even with
zero timed delay. Replacement, explicit clear/cancel and successful conditional
or timed clear release it. Native text retains its committed sequence; renderer
text/binary paths remain hash-based and do not prove ownership of externally
re-copied identical bytes. No copied plaintext or exchange payload is retained.

The existing native ExitGate calls clear_our_copy_on_exit only after approval
and a final empty-workspace check under the active mutex. Enabled Windows
cleanup verifies current generation/content (and native sequence when present)
under the existing clipboard lock; foreign content is preserved. Config error
uses the enabled default; clipboard I/O failure is best effort and does not
cancel an approved exit. Cancelled/failed close never calls exit cleanup.
The one owned fingerprint is serialized with reservations/timed clearing via
PUBLICATION, without retaining the scheduler lock during clipboard I/O.
The initial old zero-second test attempted a Windows binary clipboard-read API and returned Err; no content was logged/persisted. Later native live tests require explicit opt-in. Synthetic publication/exit, captured permit/config/UI checks pass; final native dispatch and real clipboard remain partial. Pending renderer/plugin writes during final process teardown,
foreign identical copies, cross-window/native ordering and platform clipboard
interoperability remain separate evidence boundaries.

Save/close toolbar batch: GeneralSettings adds strict boolean
disableSaveIfNotModified=false and hideCloseDatabaseButton=true on both TS/Rust
container-defaulted config paths. Normalization rejects non-boolean frontend
values. Manual Save may persist a clean database through unchanged save_vault
with force=false; the preference gates renderer actions only. Auto-save stays
dirty-only. Configuration reload/shared predicate checks pass; dedicated clean native persistence and full toolbar-close interaction remain partial.

Tree/list batch: TS GeneralSettings adds entrySelGroupSel=true and
listGrouping="auto" (auto/on/off). Rust adds strict bool plus optional
ListGroupingMode; missing old mode migrates showGroupSeparators true→Auto,
false→Off in normalize_config. New explicit mode wins; the old flag is a
derived compatibility alias (mode != Off). Rust's serialized Some enum is the
lowercase string expected by TS. Invalid frontend values use fallback; invalid
native enum/bool types remain config parse errors. No new IPC/vault payload.
Migration, persistence/reload and strict-mode checks pass; actual tree pointer and complete official control-flow oracle remain partial.

Database maintenance passes native domain/KDBX, actual worker permit and synthetic UI checks; independent official and complete budget/collision evidence remain partial.
`database_maintenance_offer {sessionId:String,expectedRevision:u64}` returns
nonsecret `{token:String,revision:u64}` from the current decrypted lifetime.
`maintain_database {sessionId:String,kind,expectedRevision:u64,token:String}`
accepts camelCase duplicateEntries/emptyGroups/unusedIcons and returns
`{kind,deleted:usize,state:VaultState}`. Native checks writable/lifetime/revision
before waiting and at worker entry, holds registry persistence through worker
publication and uses one admitted blocking worker. Analysis limits are five
seconds,100000 entries/groups,2000000 steps and128MiB hashed/compared bytes;
per-entry duplicate limits are4096 fields/1024 attachments. These bounds cover
analysis, not candidate cloning, vendor removal or snapshot publication time.
No-op returns an icon-omitting snapshot without marking dirty or invalidating
the cache/pending reload. Changes clone after analysis and publish through
`publish_entry_candidate_snapshot(candidate,include_icons)`; the existing
entry publisher delegates with false. Unused-icon deletion passes true so the
renderer receives an authoritative complete icon set; either snapshot branch
retains the complete original rollback including pending reload.

Unused-icon tombstone repair (development, unverified): each actual candidate
removal records its UUID in `Database.deleted_objects` with one shared UTC
`Times::now()` value. Empty deletion remains inert; icon removal and tombstones
share the existing full-snapshot publication/rollback. See
`docs/UNUSED-ICON-TOMBSTONE-REPAIR.md`; unified verification remains pending.

The service captures session/epoch, strictly flushes config for mutation and
commits only current replies. The page obtains the lifetime before enabling
confirmation and owns its source view/revision/token/busy state. After publication,
missing tree-selection and browseGroup identities are both cleared; Quick Find
keeps the list's browse scope independent of tree following. Browser mode
explicitly rejects native maintenance. `general.showDbMaintenanceResultsDialog`
is a strict boolean/default true in TS and container-default native config;
it controls result dialogs, while status tips and destructive confirmations stay.
Official equality compares standard/custom strings and binary name/bytes without
protection; history and remaining settings are not merged. All duplicate copies
are reduced to the newest, preferring outside-bin, with later preorder entry
winning equal dates; this one-pass completeness enhances official repeated runs.
Missing/native unknown dates rank past, including KeePass's legacy sentinel.
Empty special-group metadata cleanup and conservative reverse-icon retention
are explicit enhancements. Native KDBX/rollback/config and synthetic runtime checks pass; independent official fixtures, complete budget/collision/deep-history and actual provider/WebView remain partial.

`database.fileSaveAsDirectory` defaults empty. TS/Rust accept absolute drive/UNC/
Unix local paths without trimming spaces; reject ASCII controls, relative/URI
forms, dot/dot-dot UNC server or share components (including device namespaces),
invalid Windows characters and lengths over4096 UTF-16 units. Invalid
typed config fields default safely; serde/default preserves old configs.
Only desktop database creation/Save As consumes it. `general.showImportStatusDialog`
defaults false with strict bool normalization. Native file imports accept an
optional request-local `progress` channel with only `reading`, `parsing` and
`applying` string observations; see `docs/NATIVE-IMPORT-STATUS.md`.
IoHost.setImportStatus receives an opaque Symbol id, captured view/operation/
native epoch and generic phase or null, never percent or file data. Native config/current picker/activity and actual synthetic theme-width checks pass; real dialog/provider execution remains partial.

Keyboard config adds autoTypePasswordGlobal and autoTypeSelectedGlobal, both
empty/disabled by default, with typed TS normalization and native serde reload.
They map to KeePass HotKeyGlobalAutoTypePassword and HotKeySelectedAutoType.
The password binding is opt-in; KeePass's Ctrl+Alt+Shift+A default is intentionally
not installed automatically. App actions add autotype (Ctrl+V) and
autotype-password (unbound). Manual auto_type {uuid,sessionId,sequence?,requestId?}
uses saved entry/nearest-group sequences when sequence is omitted, falling back
to SecPivot's non-submitting {USERNAME}{TAB}{PASSWORD}. Global matching/selected
dispatch falls back to official {USERNAME}{TAB}{PASSWORD}{ENTER}.

PendingAutoTypeRequest stores a UUIDv4 id, captured title, native mode/kind and
monotonic expiry in the owning session: Match120s, Selected10s. Picker events
are {sessionId,requestId,candidates}; autotype_pick requires owner/uuid/requestId.
Wrong or superseded id/kind leaves the newer request intact; matching ids expire
or consume once before current settings/entry checks. Selected global hotkeys
emit autotype-selected-request {sessionId,requestId} only to main without focus.
Its current single selection is guarded by session/runtime/overlay/busy/reload/
close/menu/dialog checks. auto_type with requestId rejects a sequence override
and uses that captured window's association/default; it does not use candidate
heuristics or expired-entry filters, while enable inheritance still applies.
Exact {PASSWORD} preparation resolves only the password credential; username,
title, URL and notes remain empty. Terminal credential text stays literal.

Windows global/TCATO dispatch uses foreground_external_window_title: reject
missing/current-process PID, empty/oversized titles and a foreground HWND change
during title read. Replay is the existing focus handoff; this check does not prove
the eventual target window or real keystrokes. HotKeyEntryMenu has its separate workspace menu described below. Native sequence/inheritance checks use180 independently
executed official KeePassLib results; disposable KDBX and synthetic IPC tests
do not establish WebView/client/OS keyboard interoperability. The native batch
passes1218 unit tests plus2 ACL checks; frontend coverage is788 eventual passing
checks, with52 affected checks rerun after two new fixture corrections. The
credential-control fixture retains the complete current close body using the
renamed nonsecret pending_autotype stub. Verification is composite: earlier
failed attempts are preserved and only affected/remaining checks are resumed.

`keyboard.entryMenuGlobal` maps KeePass HotKeyEntryMenu, defaults to empty and
is trimmed independently in TS; native container serde defaults preserve older
config. Startup registers it after managed config/session/menu state exists,
and config writes re-register it with the other global bindings. Desktop
`entry_menu` owns native Menu event dispatch (Builder hook, independent of tray).
Its UUIDv4 action IDs never contain entry/session IDs or field values. Each
120-second request captures database sessionId/lifetime/revision; unknown/old
IDs preserve the newer request, and known IDs consume it once. No new secret
IPC payload or persisted foreground-title preference is introduced.

`VaultSessions::entry_menu_databases` projects active and parked databases under
the existing active -> registry lock order without switching the active vault.
The tree includes root entries, recursive groups and recycle-bin content; title
and username form sanitized labels, while password fields are read only after
action admission. Limits are 4096 total group/entry nodes, 64 tree levels and
200 label characters; oversized trees are refused with a localized native
message. Database-named submenus/root entries extend the official EntryMenu tree.
Native copy publication returns a generation only; credentials stay native.

`entry_menu_focus_lease {sessionId}` is desktop-only and accepts only main. It
returns null or `{id,remainingMs}` after checking the current active owner,
every captured database lifetime/revision, close admission and foreground HWND.
The popup FocusActivity shares its UUIDv4 request token and 120-second deadline;
selection consumes the request and transfers activity once to a 10-second action.
The main-window `entry-menu-focus-lease {id,active}` event is only an invalidation
hint, never authorization. Cancel/failure/close/expiry release only the matching
token/phase, with native menu destruction outside the state mutexes. On Windows,
popup-return cleanup is queued after Muda's selected MenuEvent; a popup permit
cannot clear a transferred action. The replay guard owns the action permit until
the input thread finishes. Non-Windows foreground admission is unsupported and
nonblocking popups retain only their bounded request, not a focus-lock bypass.

`integration.autoTypeMatching` persists seven independently normalized booleans:
matchTitle=true, matchUrl=false, matchHost=false, matchTags=false,
normalizeDashes=true, allowExpired=false and alwaysShowSelection=false. Native
AutoTypeMatchingSettings uses container serde defaults for old/partial config.
Global Auto-Type and TCATO read ConfigStore at dispatch; autotype_pick reads it
again before candidate/expiry/enable/policy revalidation and credential preparation.
Explicit associations participate independently of title/URL/host/tag heuristics.
Tags include ancestors; expired entries are excluded at expiry<=now by default.
Bare window filters are exact, '*' is the wildcard and //...// is bounded Rust
regex. The seven official dash characters normalize when enabled. Windows uses
CompareStringOrdinal for non-ASCII ordinal matching; non-Windows Unicode folding
remains a separate unverified compatibility boundary. URL host extraction follows
official fault-tolerant GetHost/placeholder removal and HTTP(S)-only www removal.
Full SprEngine NonActive compilation and .NET-only regex remain outside coverage.

The desktop autotype-pick-request payload is now AutoTypePickRequest
{sessionId,requestId,candidates}, including an owner for forced empty selection. The page
checks request and every row against its active owner. Global preparation clears
old pending state first; forced one/zero and multiple matches prepare only a
picker. Pick consumes pending window once and revalidates before resolving secrets.
Enabled entries with no explicit entry/group sequence use the actual default
{USERNAME}{TAB}{PASSWORD}{ENTER}; native disable inheritance is still admission.
Existing searchable-group/recycle/native-website/KeePassRPC vetoes, ranking and
eight-result cap are retained SecPivot rules. TCATO does not open for zero matches.
No password, master key or foreground title is persisted as a preference.

Entry duplication uses `duplicate_entries { uuids, sessionId }` and returns
`EntryDuplicationResult { uuids, state }`. The command reads persisted
`database.duplication` and locale. Defaults match KeePass AceDefaults.Duplication:
`extendTitle: true`, `createFieldReferences: false`, `copyHistory: true`.
TS normalizes each boolean independently; Rust uses container serde defaults for
old/partial configurations. Only confirmation updates preferences; strict config
flush failure stops native mutation. The service captures UUIDs, owner and epoch
before that flush and checks the epoch before IPC and after its response.
Browser duplication is explicitly unsupported because its DTO is incomplete.

`VaultSession::duplicate_entries` validates and deduplicates the complete batch,
then publishes one cloned candidate with rollback. Empty requests are inert;
read-only/invalid targets are refused. Vendor `Database::duplicate_entry` copies
the complete native entry in its original parent, including retained history,
binaries/protection, icons and metadata. Current/history UUIDs are new; current
creation/access/location times reset, other times/usage/expiry/previous parent
remain. Existing references still target original UUIDs. Title suffix and optional
U/P UUID references use the database's field-protection settings. Missing retained
resources or active leases fail before mutation, and copied resource owners are
registered. Duplication does not automatically save the KDBX.

`get_entry_username { uuid, sessionId }`, `get_entry_password` and Auto-Type context
resolve whole-field U/P UUID references through the same bounded native resolver.
It rejects missing/recycled targets, invalid UUIDs, cycles and excessive depth;
terminal values remain literal. Embedded/search/custom references retain their
separate existing sequence-expansion contract, not a generic reference compiler.

`ensure_recycle_bin(db, collapse)` rejects a configured root before mutation. Nonempty default-policy single/
batch entry deletion therefore refuses that configuration without publishing or
removing entries; empty batches remain inert and explicitly disabled recycling
still removes permanently. New or stale-bin replacements receive official TrashBin
icon43 and explicit false Auto-Type/searching; existing non-root bins retain their
settings. New bins use `is_expanded = !database.recycleBinCollapse` (default false),
read from typed ConfigStore at deletion admission. Existing expansion is preserved.
The preference has matching TS/native defaults, strict boolean normalization,
old-config load and write/reload tests; DatabaseSettingsPanel uses SettingToggleCard.
Successful entry/group recycling now applies Touch(false)-style
access/use accounting to each unique recycled object and its new group ancestors,
without changing content modification time, descendants, history or binaries.
Native absent counters remain absent and known counters saturate. All accounting
is inside the same publication candidate, so refusal also restores ancestors.
Auto-Type admission now checks entry disable and the nearest explicit ancestor
flag before choosing any entry/group/window-association sequence. Explicit child
enable overrides more distant disable as in KeePass. Match walkers use the same
gate. Manual `auto_type` calls `prepare_manual_autotype` before minimizing/replaying;
admission precedes reference expansion and context field copies. General context
reads for URL/TCATO retain their separate owners. OS replay implementation remains independent; the later configurable matching
contract above changes the picker envelope and enabled default-sequence fallback.

`delete_group` is the default-policy wrapper; `delete_group_with_policy` parses and validates the existing target before bin creation,
rejecting virtual/real/case-varied root identities. With recycling enabled it
rejects a root-configured bin, the bin itself and any ancestor containing it;
unless the caller explicitly requests permanent deletion. The frontend always
confirms bin/bin-ancestor removal as permanent. Effective
recycling or recursive permanent removal runs on one candidate and shared
publication rolls back all tree/bin metadata, entries/history/binary ownership
and session/cache/pending reload on refusal. Existing previous-parent/location,
disabled-recycling permanent deletion and tombstone rules remain. `delete_entry`,
`delete_entries` and `delete_group` IPC accept optional `permanent` (omitted = false).
Explicit permanent entry/group deletion bypasses bin creation. The commands use
`delete_entries_with_policy` / `delete_group_with_policy`; default native wrappers
remain. Tracked group removal now reuses raw icon/Meta pointer cleanup after
recursive tombstones, preserving survivor references and atomic publication.
Native group recycling updates access/use for the group and its new ancestors,
matching official Touch(false) for ordinary known counters.
Page/context menus and Delete/Shift+Delete dispatch the confirmed policy. Global
keyboard guards remain; tree focus targets the selected group and other focus
targets entry selection, with read-only deletion blocked. Mixed entry selections
confirm and report the permanent/recycled counts while retaining per-entry policy.
The service captures the origin/epoch before `appSettings.flush(true)`; stale/closed
lifetimes or failed configuration writes refuse before native deletion. The
browser demo supports explicit permanent deletion and bin creation defaults;
it does not implement native tombstones or KDBX persistence.

`appSettings.flush(requireSuccess = false)` keeps existing best-effort callers.
The strict deletion path checks the persistence queue after draining and rejects
with localized generic feedback when the latest value remains unwritten. Failed
values retain the existing bounded retry, and a successful explicit flush permits
the original operation to be retried. The actual set_config-refusal service test
covers this path; source does not infer write success from an awaited drain alone.

`empty_recycle_bin` validates an existing non-root bin before mutation. An empty
bin returns inert without changing native data, dirty/revision/time/cache,
retained history selection or pending reload. Effective clearing removes direct
entries and recursive child groups in one candidate, retaining the bin and all
survivors while recording native tombstones and releasing deleted history/binary
references. Shared publication restores the entire database/session/reload on
refusal. IPC and save-degradation memory edits remain. Root-bin refusal prevents
misconfigured clearing from deleting the whole vault.

`restore_group` validates an existing recycled subtree and a real, non-root bin,
rejecting root/bin/active/missing targets before mutation. It restores to native
PreviousParentGroup only when outside the bin and outside its own subtree;
otherwise it falls back to root. One candidate move changes only the restored
group's parent/previous parent/LocationChanged. Group settings, child order,
descendant metadata, full entry records/history and binary IDs are preserved.
Shared publication restores database/session/cache/pending reload on refusal.
IPC and save-degradation memory-edit policy remain; official previous-parent
movement shares the valid destination path, while root fallback is an enhancement.

`restore_entry` validates an existing entry anywhere inside a real, non-root
recycle bin before mutation. Its destination must exist outside that bin: prefer
the retained SecPivot original-group field, then native PreviousParentGroup,
then root. A candidate move updates PreviousParent/LocationChanged and removes
the original-group marker; complete content, other times, history and binary IDs
remain unchanged. Shared publication restores the full database and dirty/revision/
time/cache/pending reload on refusal. IPC and save-degradation memory edits remain.
Outside-bin/root fallback and marker priority are SecPivot recovery enhancements;
official previous-parent movement can also move within the bin.

`delete_entry` delegates to the validated batch transaction. `delete_entries`
validates every input UUID/existing entry, deduplicates parsed identities in order
and returns inert for an empty batch before materializing a bin. Distinct targets
are recycled or permanently removed once in a candidate; disabled recycling,
recursive recycled containment, original-group metadata and native tombstones
retain their rules. Shared publication rolls back the complete tree/bin metadata,
entries/history/binary ownership and session/cache/reload state on refusal.
Recycling preserves content/history/modification times while updating access/use
for each unique entry and new ancestors. IPC and degradation policy are unchanged.
Repeated raw/case-varied IDs cannot recycle then delete one entry.

`clear_all_history` collects only entries with actual historical versions across
the full tree, including recycled subtrees. `cleared` counts those entries. No
versions returns zero without normalizing absent/empty history or changing native/
dirty/revision/cache/time/selection/pending reload state. Effective purge clears
and reindexes histories in one candidate, preserving all current values/times/
locations and binary IDs, then publishes once with full rollback on refusal.
IPC, browser refusal and save-degradation memory-edit policy remain unchanged.

`restore_entry_version` and `delete_entry_history` retain selection validation and
operate on database candidates through `publish_entry_candidate`. Restore remains
an explicit action even for equal content: it backs up current data, applies the
selected complete native values/attachment protection and retention, preserves
current location and touches modification/access/known usage. Deletion preserves
current entry content/times, remaining order and binary ownership. Publication
refusal restores database/dirty/revision/cache/time/pending reload and keeps the
original selection usable for retry. Save-degradation memory edits and IPC remain.

Standalone `move_entry` validates entry and destination before cloning, returns
the existing snapshot for the same parent and publishes a moved candidate for a
real change. Native parent/previous-parent/LocationChanged are the only entry
changes; complete content, history (including absent history), attachment IDs
and other times remain. Shared publication rollback retains all session/cache/
pending-reload state on refusal. Drag IPC and save-degradation policy are unchanged.

Full editing through `save_entry` and `update_entry` shares
`entries.rs::edit_full_entry`. Final native equality covers all fields/protection,
Auto-Type (including obfuscation/ordered associations), tags, CustomData, icon,
both colors, override, quality and raw creation/expiry/enabled values; binaries
compare resolved bytes/protection by name. Accounting and movement are independent.
Equal submissions discard candidate tracking/IDs and keep history/times/dirty/
revision/cache/selections and pending reload. Pure moves discard the content
candidate, then update only parent/previous-parent/LocationChanged and publish once;
content modification time and history (including absent history) stay intact.
Combined changes back up the complete original before moving and apply count/byte
limits. Restore retains the current location under its existing rules. All full
edits and editor creation now use `publish_entry_candidate`, including pending
reload rollback on snapshot failure. Validation, native write normalization,
managed rule/link behavior, save-degradation edits and IPC envelopes remain.

`add_attachments` now uses `edit_entry_metadata` and its shared candidate
publication boundary. All payloads still decode before mutation; skipped/empty
payload requests retain the existing no-op behavior. Incoming names remain exact,
duplicate names retain last-write-wins semantics, and writes use protected binary
values. After the complete batch, the borrowed native attachment comparator checks
name, bytes and protection, including empty values, without treating local IDs as
content. Equal final maps discard the candidate and preserve history/time/dirty/
revision/cache/selected history and pending reload. Effective additions/replacements
get one complete prior version and count/byte retention; publication failure
restores the database, binary ownership and all publication/reload state. Ordinary
snapshots and history still carry names/sizes/change flags, never binary payloads.
No IPC, file-picker, extraction-token, external editing or browser fallback change.

`update_entries` validates every UUID and deduplicates parsed identities before
applying its partial patch to a candidate database. Equality includes complete
field/protection maps after linked-field refresh, raw expiry/enabled status, icon,
background color and tags: only changed targets receive one complete EntryTrack
backup, modification time and count/byte retention. Unchanged targets retain even
absent history and raw times within a mixed batch. An inert batch preserves dirty,
revision, cache, selected history and pending reload; an empty patch can still
repair an existing stale alias. The shared `publish_entry_candidate` boundary
adopts metadata/custom-field/batch candidates or restores database and publication
state on snapshot failure. IPC and patch normalization remain unchanged, including
existing invalid color/date clearing semantics and save-degradation memory edits.

HistoryDiff includes independent autoType/overrideUrl flags using complete borrowed native equality, shared by history and consecutive timeline transitions. HistoryVersion adds hasAutoType/hasOverrideUrl presence only. get_history_entry_properties requires explicit sessionId plus deny-unknown-fields request {uuid,index,selectionToken}, validates the selected historical record, and returns {version,current} under one session lock. Each side has nullable autoType/overrideUrl. Auto-Type preserves enabled, nullable defaultSequence, supported dataTransferObfuscation 0/1 and ordered exact {window,sequence} associations, including empty strings. No raw values enter ordinary history/timeline payloads. The service validates selection and rejects changed session epochs; browser reads explicitly reject. Restore already copies these native attributes. Native fixtures cover independent changes, raw bytes, nonmutation, read-only reads, stale/closed sessions, KDBX reopen and restore/undo. Official KeePassLib equality confirms ordered associations and all supported fields; native null versus empty preservation is an extension, not an official absent-property distinction. Unknown foreign obfuscation values remain limited by the existing native parser.

HistoryVersion now retains nullable foregroundColor/currentForegroundColor and
currentColor alongside its existing historical background color projection.
All color values come from the same native get_entry_history read; explicit
null current colors never fall back to a newer renderer entry. HistoryDiff adds
foregroundColor, comparing native optional colors independently from background.
The shared comparator feeds consecutive-version timeline events too. Metadata
counts each changed color once and both text/swatch switches use the retained
pair. No command argument, preference, mutation or credential read is added.

HistoryVersionDialog reads current-only protected custom fields through the
existing get_custom_field_value command, routed to its captured sessionId prop.
Historical fields remain unfetchable. Acceptance requires the original keyed
view epoch, session epoch, entry/version identity, selection and row ownership.
Per-field pending tokens deduplicate reads without blocking other fields.
Null remains hidden and retryable; empty strings are valid. No IPC shape,
backend behavior, application preference or history mutation changes.

HistoryDiff attachment changes compare resolved native binary values, including
bytes and protection, by name. Equal sizes do not imply equal content; internal
attachment IDs do not identify user-visible differences. Added/removed/modified
rows stay sorted and the existing wire shape contains names/change flags only.
Dangling native references retain the existing skipped-payload behavior.
Historical/current data stay borrowed within the read; no binary copy, fingerprint,
new credential read or command/setting is introduced. The same comparator feeds
entry history and consecutive-version timeline events.

`get_entry_history` now returns `HistoryVersion.times` and `currentTimes` from
the same native read. Each `HistoryTimes` contains seven explicit nullable fields:
created, modified, accessed, expiry, expiresEnabled, usageCount and locationChanged.
Raw inactive expiry dates and missing flags/counts are retained; `usageCount` is
decimal text, preserving every native `usize` through JSON/JavaScript. This does
not expand the dependency's integer domain on a 32-bit target. `HistoryDiff.created`
compares creation; `expires` compares raw expiry and optional enabled status.
Modification/access/usage/location remain excluded from content identity, while
the read-only Metadata tab displays and counts all seven raw differences once.
Both sides of this time comparison use the retained pair, not a newer renderer
entry snapshot. The existing effective `expires` projection remains nullable.
Header/date values include local time to seconds; timeline chips label creation
and expiry changes. No command argument, mutation or application setting is added.

SecuritySettingsSection is a UI-only type: lock/clipboard/masterKey/saving/expiry.
SettingsDialog owns the selected securityTab and sends section to the existing
SecuritySettingsPanel; its optional all default preserves standalone composition.
Changing sections neither writes a preference nor changes any security default.
Existing setting cards retain their updateSecurity/updateIntegration owners.

`drop_main_window_to_back()` is a desktop-registered, Windows-only command with
an implicit calling WebviewWindow and `Result<bool,String>`. Non-main callers
and unsupported platforms return WINDOW_ACTION_UNAVAILABLE. False means no
eligible target, stale foreground/target, exhausted traversal or refused native
activation; true means SetForegroundWindow accepted the request, not later focus
confirmation. It checks the main HWND is still foreground, scans at most512
successors with cycle detection and rechecks candidate metadata/foreground
before activation. Own-process, invisible, untitled and shell windows are skipped;
disabled/minimized/no-activate/tool windows are additionally excluded. It reads
title length only and stores no external titles, handles across calls, clipboard
contents or vault data. The final Win32 request is best-effort, not atomic with
concurrent OS focus changes; no force/retry/minimize or focus-event suppression
is introduced. `general.dropToBackAfterClipboardCopy` now mirrors the official
default-off preference with strict TS normalization and Rust config reload.
Appearance Window uses a shared toggle disabled without native Windows support.
Entry fields/whole-entry text and OTP codes share copyValue; RPC pairing copies
stay on copyText and never request handoff.

`clipboard_schedule_wipe` accepts optional `windowOrigin:{token,sessionId}` and
returns a nullable nonsecret token. Its ephemeral text is zeroized before recording
one ticket bound to clipboard generation/deadline, native lifetime/revision and
active-end signal.
The supported request token is also returned when native origin admission fails;
lock consumers then cancel rather than falling back to an unbound ordinary close.
IPC failure preserves the request token for the same refusal boundary. Unsupported
platforms and a disabled preference retain ordinary lock behavior.
All old callers may omit the origin and ignore the result.
`copy_window_action_supported()->bool` and `finish_copy_window_action(token:String)`
are desktop registered; the latter requires the implicit main WebviewWindow.
Plain copies finish only after successful still-current renderer admission,
including the captured service epoch and visible revision for in-place reloads.
`close_all_vaults(copyWindowToken?:String)` accepts the implicit calling window;
copy locking consumes the ticket through close_with_save_admitted, validating
under the initial snapshot lock and again immediately before wiping every vault.
Clipboard generation/expiry authorizes initial admission and the final handoff;
once locking is admitted, clipboard expiry/replacement alone cannot cancel the
same-origin security lock. Native lifetime/revision still guard final closure.
Cancellation/save failure ends the action; successful closure rechecks an empty
workspace and the current preference before best-effort handoff. Existing
minimizeAfterLocking still runs afterward. Copy/clear/exchange/timeout generations,
active transitions and revisions reject obsolete actions, including A-to-B-to-A.
No clipboard data or window titles are retained in tickets. Session exposes only
the nonsecret copy_window_origin tuple. Scheduler with_current orders a bounded
window request against reservations without clipboard I/O. Native/renderer tests
do not prove live shared clipboard, native WebView or external-client behavior.

`GeneralSettings.theme` / Rust `general.theme` accepts `dark`, `light`,
`liquid-dark`, `liquid-light` and `custom`. Frontend and Rust normalization
preserve all five; missing/invalid values keep the canonical Dark default.
`selectThemeColors` uses the existing light palette for both light modes,
the existing dark palette for both dark modes and stored `themeColors` only
for Custom. Selecting a built-in never replaces custom palettes. No field,
default palette, schema version or native material/opacity setting is added.
`tests/liquid-glass.test.mjs` covers frontend mode persistence/selection and
geometry/lifecycle; native config tests cover normalization/write/reload.

`SecPivot.LinkedFields` is protected, reserved same-entry metadata owned by
vault/linked_fields.rs. Version1 contains `{version:1,links:[{name,target}]}`;
targets are `{kind:"field",name}` or `{kind:"bitwardenFullName",fields:[four names]}`.
It bounds4096 links,1024 UTF-8 bytes/name and64KiB encoded metadata; names are
unique, trimmed/legal XML, and no alias can be a target (no chains/cycles).
Only UserName/Password may be reserved targets. Missing targets resolve empty.
Native Bitwarden import binds all official100/101,300–305,400–418 IDs to actual
allocated names, creating protected empty editable targets when source values
are absent. The legacy row parser retains import-time snapshots. Generated
linked metadata shares a32MiB aggregate ceiling and the final produced-field budget.

VaultEntry/HistoryVersion expose optional names-only `linkedFields`; HistoryDiff
adds boolean `linkedFields`, so same-value unlinking appears in the timeline.
`save_entry.request.linkedFields` missing/null preserves ordinary retention;
`{mode:"set",fields}` or `{mode:"clear"}` is an explicit atomic editor patch.
Set requires exactly one protected custom alias per binding. Generic literal
alias edits, unprotection and deletion detach; target edits synchronize protected
stored aliases inside the caller's existing history transaction. Original source
JSON stays untouched. Explicit custom-value reads resolve the current local target
literally. Native XML/current/history and entry exchange preserve/validate metadata
and protect aliases. Other KeePass clients retain stored alias values but do not
interpret SecPivot's dynamic bindings. No new command or application setting exists.

LinkedFieldsDraft deep-copies templates, follows source/alias renames and freezes
the current derived value on explicit unlink. Invalid transitional names keep
the draft editable but gate saving. The editor saves current derived values and
the binding patch together.
Custom-field rename/value/protection changes and unlink wait for protected fields,
the password and template resolution; pending or refused reads cannot freeze blanks.
EntryDetail snapshot replacement invalidates secret caches without resetting
notes/inline drafts; snapshot identity rejects obsolete
pending field/password reads. Browser preview refuses managed binding operations.

`import_bitwarden_file({sessionId,path,fileName?,targetGroupUuid?,uriSettings,progress?})` returns
`{state:VaultState,counts:{folders,collections,items,unresolvedMemberships}}`.
The menu routes to native selection/reading/preparation; plaintext rows never
cross IPC. The legacy parse_bitwarden_json command remains for compatibility.
Browser demo rejects this native route before picking. The Rust command checks
writable target/nonnil lifetime before I/O and again at publication; one owned
blocking-worker permit remains held until return. Frontend picker/operation/view
and vault publication epochs independently reject obsolete responses.

vault/import/bitwarden_native.rs accepts bounded UTF-8 JSON (optional BOM),
unencrypted/legacy exports and strict duplicate-key rejection via SecretJson.
It preserves empty, same-name, slash-named and blank folders as distinct native
groups under a new Bitwarden root. Collection IDs map to native tags using the
official KeePass slash display convention; KDBX delimiter/trim normalization
is applied before publication. Exact names, IDs, organization/external metadata,
unused collections and unknown fields stay in the protected original source
export and uniquely named protected per-item JSON. Known cross-organization
membership mismatches and missing folders reject the whole file. Managed exports
can retain memberships outside their exported collection scope; these stay in
source JSON and their count is explicitly reported, without duplicating entries.
Creation/revision RFC3339 dates become UTC native dates at second precision;
their original subsecond/offset text remains archived. Types1–8/quality/favorites,
OTP and existing protected custom/typed values share the strict mapping parser.
Native linked fields retain the dynamic metadata above. Native login URI rows retain all six modes
and raw text in v2 policies with a frozen Bitwarden source profile. Required
uriSettings is `{defaultMatch:0..5,equivalentDomains:string[][]}`; missing/null
per-row match inherits this explicit default. The import dialog explains that
exports omit account settings and asks for the effective default and enabled
built-in/custom equivalent groups; blank groups mean no equivalents. Settings
are protected with the source archive and policy, never application preferences.
Site uses exact tldts7.4.2 private-PSL/Unicode/equivalent selection semantics,
Host uses WHATWG host/default ports; source malformed/empty rows and invalid
regexes remain retained nonmatches. Standard v1/v2 policies keep prior validation.
Profile fields are allowed only in v2. Entry URL is a separate canonical safe
HTTP(S) launch projection; full original row order/nullable metadata remains
in protected Source Item JSON. Regex/Never are omitted from RPC launch lists.
The page cancels source-setting prompts on supersession, tab/epoch changes and
unmount; IO/service epochs reject stale selection/settings/publication. Draft
edits/templates deep-copy profiles; editor/history label source semantics.
Password-only history and attachment metadata are protected archives, never
fabricated full native versions or attachment bytes. Real client/WebView/Android
provider compatibility remains pending.

URI preparation retains serialized policies only, dropping each transient source
settings tree before the next row; source archive plus retained policies charge
the128MiB output ceiling before another retained copy is allocated. Final field
insertion still uses the complete produced-value/field-count budget.

Limits:64MiB input,depth<64,262144 conservative structural tokens before serde,
8192 each folders/collections/items,4096 source fields or memberships per item,
65536 source/produced fields,128MiB produced field values including archives,
64MiB normalized tags. These are separate ceilings, not aggregate heap estimates.
Unprotected native text and all field labels must be legal XML text.
vault/import/tree.rs owns the XML/Bitwarden candidate transaction and exact
DB/dirty/revision/time/cache/pending-reload rollback. XML retains UUID-reference
remapping. Bitwarden detaches literal field maps during identity copying and
restores them by preserved tree order before publication, avoiding reinterpretation
of source strings. Both append protected source archives and publish one full
dirty snapshot without saving. Synthetic fixtures/tests cover native save/reopen,
all eight types, masking, selected targets, stale lifetimes and pending reload.

`import_keepass_xml_file({sessionId,path,fileName?,targetGroupUuid?})` returns
`{state:VaultState,counts:{groups,items,history,binaries}}`. Native XML selection
uses only paths/provider display names; plaintext, attachments and import rows
never cross IPC. commands/import_xml.rs checks the writable target and nonnil
native history lifetime before bounded I/O, holds one blocking-worker permit
until the worker returns, then rechecks the same lifetime/target at publication.
Switching tabs can update the parked origin; close or same-ID reopen rejects it.
The page and io/vault services separately guard picker, feedback and state epochs.
Browser demo retains its explicitly partial flat XML conversion.

vault/import/keepass_xml.rs accepts UTF-8 and BOM-marked UTF-16 PlainXml, one
completed KeePassFile/Root/Group tree, literal ProtectInMemory strings, checked
UTC dates and dense remapping of sparse Meta/Binaries and inline attachments.
It rejects DTD/PI, foreign stream Protected strings, duplicate identities/fields,
missing binary/icon references, nested/mismatched history and invalid native
website policies before mutation. Recognizable old Generator-only SecPivot
envelopes retain their unencrypted Base64 Protected-string compatibility.
Bounds:64MiB input/individual binary,256MiB expanded binaries/icons,depth<64,
262144 nodes,8192 groups/current entries/binaries/icons,16384 historical versions
and65536 string fields. These are ceilings, not aggregate heap estimates.

The patched Database parses prepared inner XML with PlainCipher, treating
PlainXml CustomData as text even when it is valid Base64, then copies the full
tree/current/history/binary/icon model with fresh UUIDs. Imported internal
UUID field/auto-type/OverrideURL references and OriginalGroup are remapped;
managed website-rule JSON remains literal and is never placeholder-rewritten.
unknown extension identity semantics are preserved in the protected source XML
archive, not guessed. Source database settings/key/deletion intent never replace
the destination. Old omitted/empty group expansion defaults true as in KeePass.
The import creates one source-archive entry under the copied root and publishes
one dirty revision/full snapshot (including new icons), without saving. Snapshot
failure restores DB/dirty/revision/time/cache/pending reload exactly.

Independent KeePassLib2.59 reads the synthetic imported KDBX, checks tree/fresh
UUIDs/current/history fields/protection/binaries/icons/dates/references and saves;
native reopening is covered by tests/fixtures/xml-import-official.kdbx and its
provenance JSON. Standard-field protection reset, unprotected newline/type
normalization, absent-date defaults and foreign metadata remain client boundaries.
Fresh IDs retain SecPivot copy-import behavior; official KeePass offers UUID-aware
merge modes instead. Real GUI/WebView/Android provider remains unverified.

Native `export_xml` retains its existing explicit-consent, session/path and void
IPC contract. `VaultSession::export_xml_content` now delegates to the patched
`Database::export_plain_xml() -> Result<Vec<u8>, DatabaseSaveError>`; no secret
payload enters the renderer. The complete KDBX model supplies UUIDs, exact tree
including empty/slash-named groups, current/history fields, native website policies,
metadata/custom icons/deletion markers and one dense current/history binary map.
The controlled writer changes only Generator to SecPivot, protected string values
to escaped literal ProtectInMemory (including empty values), every modeled date
to UTC ISO text, and embeds the binary pool under Meta/Binaries as uncompressed
Base64. It rejects missing refs, illegal XML scalars (including historical secrets)
and dates outside1–9999 before destination writes, without mutating the session.
Unreferenced source header binaries are retained too, as in the native KDBX model.
The confirmation names protected fields, attachments and history explicitly.

Independent KeePassLib2.59 source compilation/import checks and official KDBX
resave/native reopen cover synthetic tree/fields/history/binaries/date/auto-type
values. Fixture/hash/source provenance is tests/fixtures/xml-export-official.json.
Official load resets standard-field memory protection to defaults; resave follows
those defaults and normalizes unprotected CRLF to LF. PlainXml does not preserve
binary memory-protection flags. Native export itself preserves string CR via
references and current/history per-field flags. CustomData retains the existing
KDBX model encoding; this is not proof of all foreign extension/type semantics.
Browser-demo XML export, KeePass GUI/native IPC and
mobile-provider behavior remain separate open work.

`general.quickFindExcludeExpired` mirrors KeePass MainWindow.QuickFindExcludeExpired,
default false, with strict boolean TS normalization and container-defaulted Rust
serde/ConfigStore reload. AppearanceSettingsPanel's display section composes the
shared toggle and persists updateGeneral; the main page passes its live getter
to useEntryFilter. The optional getter retains existing callers' default behavior.
Only nonempty toolbar text search with no advancedQuery applies this preference;
blank browsing and structured queries retain their existing independent filters.
Each qualifying derivation captures Date.now once and compares parsed `expires`
with <=, matching PwGroup.Search.cs. Absent/invalid legacy timestamps fall back
to the expired snapshot flag; valid dates override stale flags. There is no eager
timer for an already displayed query. Group search inheritance, subtree scope,
text caching and advanced predicates are preserved. Tests execute the compiled
Svelte derivation/store with a fixed synthetic clock, plus native config reload;
isolated actual-panel dark/light/320px rendering is not native WebView evidence.

`general.showEntriesOfSubGroups` mirrors KeePass MainWindow.ShowEntriesOfSubGroups,
default false in TS and container-defaulted Rust GeneralSettings. Strict boolean
normalization and ConfigStore reload retain both explicit states. The Appearance
display card and More > View checkable menu share updateGeneral/persistence.
useEntryFilter receives concrete selectedGroup and the live preference; blank
ordinary browsing limits candidate groups to that UUID when off. Null All entries
retains the existing non-bin aggregation, and quick/advanced searches retain their
subtree and enableSearching rules. This changes row membership, never vault data.
The page's direct-browse effect reconciles selected UUIDs, focused entry and anchor
against visible rows under untrack; hidden descendants cannot remain edit targets.
useVaultSelection.reconcileVisibleSelection also owns explicit move/delete pruning.
ContextMenuItem.checked, including false, maps to the existing MenuItem checkbox
role/ARIA state. Cascade focus handling accepts regular and checkable rows.
Independent KeePassLib2.59 GetEntries controls confirm direct/recursive, empty
parent and virtual-result behavior. Compiled production filter/selection/page
and config reload checks plus five isolated Chinese-light/English-dark/custom,
desktop/320px browser cases cover this change. They do not prove native WebView
or other platform execution.

`general.autoReloadChangedFiles` is a default-off SecPivot enhancement in TS/Rust;
the inspected official Configuration directory defines no matching property.
GeneralSettingsPanel persists it through updateGeneral. FileReloadMonitor flushes
settings before `reload_changed_vault(sessionId:String) -> FileReloadResult`.
Unchanged encrypted SHA-256 bytes return unchanged without credentials/KDF/clones.
Changed bytes decrypt off the session lock and optionally merge dirty native data;
the result stages one candidate per session without publishing or writing files.
`apply_changed_vault(sessionId:String,token:String) -> FileReloadResult` consumes
a current one-use ten-second token. Status is disabled/busy/unchanged/ready/reloaded/
merged; nullable state is published only by successful apply, token only by ready.
Both IPCs require explicit session IDs. Candidates bind history lifetime, revision
and baseline hash; mutation/replace/close clears them. Invalid/new-key/conflicting
files preserve live data and save-failure counters. Snapshot refusal rolls back
the previous DB/publication metadata exactly. Local/remote reads reuse file_io/
RemoteStorage; automatic reload performs no save, upload or mirror update.

`prepare_local_open` returns `(Database, PreparedKeyfile, [u8;32])`, hashing the
exact successfully parsed read. Open adoption records local_base_hash; successful
create/save/master-change/Save As record PersistOutcome.hash. Replacement and
close reset it; remote sessions use RemoteTarget.base_hash. Save As completion
accepts the complete PersistOutcome, retaining concurrent dirty edits. Background
checks try the shared persistence gate without queueing. A global owned semaphore
permit stays in started blocking work until exit, including abandoned awaits.

The monitor checks active visible native sessions on owner changes, focus,
visibility events and every30s. Modal, inline-edit/draft and drag guards exclude
preparation and late candidate admission. Activity predicates carry no draft data.
Apply briefly holds fileReloadApplying through IPC/tab refresh; the main page is
inert and shortcuts suppressed. Successful apply renews the service epoch to
reject old reads and remounts the group tree/detail by that epoch, clearing old
revealed fields/history/storage without remounting for ordinary edits or saves.
Synthetic KDBX/MemoryStorage/ConfigStore and actual controller/service/activity
checks plus isolated dual-theme/320px rendering are evidence; native WebView,
provider/platform and real client interoperability remain separate.

`localBackup: {enabled,count,template}` is an independent TS/Rust setting:
default off, count3 (clamped1–50), template `{name}.{timestamp}.{ext}.bak`.
Legacy/partial config reload and both enabled values retain defaults/preferences.
`updateLocalBackup` uses the normal persistence queue; native startup/set_config
sync active, parked and future sessions. Each save job captures its settings;
native creation reads ConfigStore before preparation. `prepare_local_create`
returns `(Database, PreparedKeyfile, PersistOutcome)`; adoption publishes its hash
and cleanup warning. `SaveTarget::local` selects backup-aware filesystem writes,
leaving document URI writes unchanged. Save, Save As, master changes and close
auto-save share it. `complete_save_as(path,revision,outcome:PersistOutcome)` adopts successful
cleanup warnings while retaining concurrent dirty edits.
`validate_local_backup_template(template:String)->String` requires exactly one
timestamp and supports name/ext; the settings card validates drafts before Apply
and flush, discarding disposed replies. Backups preserve prior encrypted bytes
in `.<filename>.secpivot-backups` beside the destination. Backup/index failure
aborts overwrite; retention runs only after successful primary write. Only names
tracked by this feature may be deleted. Successful cleanup failures use the
existing mirrorWarning field and generic saved/mirror-or-backup feedback.
Synthetic native KDBX/ConfigStore, actual Apply/store and isolated light/dark/320px
rendering cover this feature; real WebView, other OSes and Android remain separate.

Remote mirror backup templates are validated before directory creation/writes
when backupCount is positive. Expanded names must be one portable filename,
not the current mirror; Windows separators, drive/device forms and trailing
dot/space aliases are rejected on every host. Disabled backups ignore unused
templates. Timestamped retention recognizes actual dotted millisecond stamps
and the documented undotted legacy shape, with valid dates and numeric collision
suffixes. It excludes the current mirror, directories, symlinks and nonmatching
files. Constant-name templates retain their legacy write behavior but authorize
no retention deletion. Config/IPC shapes and optional remote mirror warnings
remain unchanged; this is not the independent local-vault backup setting.

`logging.enabled` mirrors KeePass AceLogging.Enabled, defaults false and survives
partial/legacy configs in TS/Rust. updateLogging publishes through the existing
persist queue; startup and successful set_config configure the process-wide
DiagnosticLog from ConfigStore's data root. Enabled runs create a fresh exclusive
Logs/secpivot-<UTC>-<pid>-<sequence>.log; disabled runs create nothing. Static event
templates redact placeholders, with only typed config-error category/line/column/
recovery fields allowed separately. No error Display, input values or log contents
are exposed through IPC. Each file stops at1MiB; off/on starts another file without
overwriting/deleting old logs. Unix files use0600. Write/open failures are nonfatal.
`diagnostic_log_status() -> {enabled,active,path,limitReached}` returns metadata
only. LoggingSettingsCard flushes a changed preference, then reads actual status;
while enabled/mounted it polls every5s without repeated persistence. Generations
discard replaced/disposed replies and feedback distinguishes unavailable/full.
GeneralSettingsPanel composes the shared Toggle/Feedback card. Browser fallback
cannot enable native logging. Synthetic filesystem/macro/config-child/host tests
do not prove real WebView, mobile or vendor/framework diagnostic behavior.

`integration.searchKeyFiles` defaults true and
`searchKeyFilesOnRemovableMedia` false in TS/native configs, including old partial
integration sections. Explicit choices persist unchanged; the removable flag is
ignored while the main flag is false. `search_key_files() -> KeyfileSuggestions`
reads native config and returns only `{paths,incomplete,supported}`. On Windows,
OS drive roots supply top-level .key/.keyx regular-file candidates without file
contents, recursion or automatic selection. Removable roots are opt-in; optical/
missing roots are excluded. Errors, >4096 entries/root, >128 suggestions, busy
worker or5s timeout produce incomplete status. A timed-out blocking worker keeps
its single global permit until exit; repeated calls cannot spawn unlimited reads.
Other platforms return supported=false; Android retains manual SAF browsing.
KeyfileSuggestionList flushes current settings before native inspection and uses
KeyfileSearchController generations to discard detached/disabled/changed replies.
VaultCredentialFields supplies explicit candidate selection only for opening
scopes in VaultWelcome/LockScreen; creating vaults and master changes do not scan.
Discovery never submits credentials, reads key bytes or changes attempt counts.
Tests use synthetic directories/IPC, not actual user drives or native WebView.

`security.masterKeyExpiryRec` / `masterKeyExpiryForce` mirror KeePass's global
XML duration/date cutoff strings, default empty and persist unchanged on both
TS and native sides. Invalid strings remain available for correction; only
assessment parses them. Old partial security configs retain disabled defaults.
`get_master_key_expiry_offer(sessionId: String)` reads ConfigStore and resolves
the explicit originating session, returning nonsecret `token`, `fileName`,
nullable `changedAt`, `recommended`, `required`, `forceOnce`, `readOnly` and
`invalidRules` (`recommended`/`required`). Required takes priority. The service
guards replies with the originating renderer epoch; it never republishes a vault.
Assessment adds no storage write, dirty revision or key copy.
`validate_master_key_expiry_rule(rule: String) -> bool` shares its XML parser;
SecuritySettingsPanel's two MasterKeyExpiryRuleCard instances keep local drafts
and publish only after native validation and explicit Apply. Invalid/disposed
replies never overwrite settings. Rules apply on the next opening lifetime.
`change_master_key` accepts optional `expiryToken`; the service includes it only
for an opening renewal. The native persistence permit and session lock guard
the nonnil history lifetime before preparing credentials. Manual changes retain
the existing payload. The token binds the lifetime, not a one-use request.
MasterKeyChangeForm owns password repetition, weak-KDF approval and temporary
strings for both settings and the opening modal; origin changes/disposal clear
the form, and successful current-session persistence alone calls onchanged.
KdfOpenPrompt resolves MasterKeyOpenPromptController before the KDF controller.
Required renewal permits Change or Close, recommended renewal also permits Later.
Read-only required renewal permits Close; failed/cancelled close never acknowledges.
Inspection errors permit Retry/Close, while tab/epoch guards discard late replies.
This is opening UI policy, not a new native ban on other secret/Bridge/RPC APIs.

Database day thresholds follow .NET TimeSpan.Days truncation and >= comparison;
negative/missing thresholds disable them. Global durations use strict changed+
duration < now, dates use strict changed < cutoff. XML duration years/months use
365 days and 30 days after carrying complete years; components retain int32 and
the total signed-int64 100ns bounds. Duration fractions truncate; date fractions
round ties to even. XML date/time/partial-date forms and offsets follow observed
.NET Framework XmlConvert, including local-date defaults and date-bound saturation.
Missing imported key timestamps are reported as null and never given an invented
age; ForceOnce can still require a change. Malformed/overflowing global rules
return per-rule flags without disabling an independent valid/database rule.

KDBX Meta.master_key_change_force_once is Option<bool> in the patched dependency
and XML conversion. Missing preserves the implicit false default; explicit
false/true use the existing True/False converter and remain present on save.
Ordinary local/remote saves, Save As and storage/KDF updates preserve this field.
Successful persist_change consumes an explicit true request as explicit false
in the authoritative new-key write; complete_change applies the same value to
the live metadata alongside the exact committed date. Missing/false stay intact.
Failed preparation/persistence and ordinary Save/Save As preserve the request;
concurrent ordinary edits remain dirty. Opening expiry UI consumes this request
through the same successful master-change write; ordinary saves never consume it.

Local/remote creation initializes KDBX Meta.master_key_changed to a UTC value
at whole-second precision. Master-key persistence consumes the prepared Database
snapshot, updates this date and returns (PersistOutcome, NaiveDateTime).
complete_change receives that exact committed date before adopting credentials;
only this metadata is applied to the live database, preserving concurrent edits
and their dirty state. A closed session refuses adoption. Ordinary save, Save As
and storage/KDF changes preserve the existing date. No public IPC/DTO changes.

`security.masterKeyTries` mirrors KeePass AceSecurity.MasterKeyTries, defaults3,
and retains positive signed-int32 values in TS and native ConfigStore. Invalid
non-numbers/non-finite renderer values fall back to3; values below1 clamp to1
to prevent an accidentally unusable prompt. Only this number is persisted.
`utils/master-key-attempts.ts` owns nonsecret per-prompt tickets, submitted-count
limits, duplicate admission and invalidation. Each new opening intent captures
the current preference; later settings changes apply to the next prompt.
VaultWelcome wires local/recent and remote handlers; selecting another remote
database clears credentials and starts a fresh budget. LockScreen shares manual
and Hello open counts, refunding pre-open credential lookup failures. Exhaustion
clears form strings and ends the prompt, with an explicit restart path. Disposal
and new runs reject old tickets/late Hello submissions. Existing vault IPC and
native credential/session adoption remain unchanged: like KeePass's opening
loop this is a renderer prompt policy, not persistent or native access control.

`security.keyTransformWeakWarning` mirrors KeePass AceSecurity, defaults true,
and is normalized/persisted by both TS and native ConfigStore (legacy and both
explicit values are tested). `isWeakKdfParameters` uses exact BigInt costs:
AES rounds < 600000, or Argon2 iterations × memory bytes < 2 × 64 MiB,
following official AesKdf/Argon2Kdf.AreParametersWeak. This threshold is a
warning, not a password-strength guarantee; current new-vault defaults meet it.
DatabaseSettingsDialog requires explicit approval for a changed weak KDF patch,
bound to the exact reviewed parameters and consumed before the write. Unrelated
metadata edits on an imported weak database do not prompt. MasterKeyChangeForm
preflights the originating session's native costs before changing a master key,
re-reads costs after approval, and rejects changed costs or detached/A-B-A views.
Its warning is dismissed on view change and cannot authorize a different tab.
`getDatabaseSettings()` now checks the originating session epoch after IPC.
No password enters the warning, signature or configuration. The existing native
change/persistence contract is unchanged; this is renderer confirmation, not
native enforcement against callers bypassing the UI. ConfigStore and actual
handler/service controls plus an isolated warning-component render cover this
unit; real WebView/provider behavior remains open.

`get_kdf_upgrade_offer(sessionId: String) -> KdfUpgradeOffer` returns nonsecret
`token` (native history lifetime), `fileName`, exact `parameters`, optional
`recommended` and `readOnly`. Strong costs have no recommendation. Defaults
come from helpers::default_kdf_config, the same source used by create/apply_kdf:
AES600000, or Argon2/Argon2id3 ×64 MiB/4 lanes/v1.3. The algorithm is preserved.
`upgrade_weak_kdf(sessionId: String, token: String, expected: KdfParameters)`
uses stage_weak_kdf's existing persistence permit before locking/resolving the
origin. Native lifetime/parameter/read-only validation rejects stale approval;
only KDF config changes in memory, with one dirty revision and rollback on
snapshot error. No file/provider/remote write happens until ordinary Save,
and the permit prevents an older save completion from reverting the upgrade.
Offer/staging copies no master password/keyfile and no decrypted database.

KdfOpenPrompt is mounted only on the main route, outside TCATO. Its controller
inspects each renderer session epoch once, suppresses strong/disabled costs,
keeps declined prompts acknowledged across tab visits, and ignores late
inspections/completions on view changes/unmount. Closed-tab acknowledgement
records are pruned. Renderer getSessionEpoch reads existing ownership without
recreating it; both IPC service methods guard late replies before publication.
KdfUpgradeDialog shows current/recommended exact costs and leaves read-only
upgrade disabled. Temporary local KDBX and offline MemoryStorage controls cover
deferred persistence, algorithm/content preservation, stale cost/lifetime
refusal, read-only and older-save/parked-origin ordering. Actual host/controller/
service controls and an isolated dialog render cover renderer behavior; native
WebView/provider/official-client runtime remains unverified.

`security.autoSaveOnClose` mirrors KeePass `AceCloseDb.AutoSave`, defaults off,
and persists on both TS and Rust sides. Async `close_vault` retains its optional
sessionId and void success; async `close_all_vaults` retains its argument-free
IPC and void success. Native ConfigStore supplies the preference; renderer
close paths flush pending settings before admission. Cancel/busy/changed use
the content-free `VAULT_CLOSE_CANCELLED:` / `VAULT_CLOSE_BUSY:` /
`VAULT_CLOSE_CHANGED:` markers; ordinary save errors retain their existing
classification. Failed closes refresh native status without dropping epochs,
tabs, cached views, saved credentials or attachment tokens. closeAll rechecks
its optional owner predicate after the settings flush too.

`vault/close.rs` captures stable IDs, decrypted lifetimes, edit revisions and
dirty state before gathering Save/Discard/Cancel decisions. It owns a separate
RAII close-attempt gate, then the existing persistence permit; no vault lock
spans dialogs or storage I/O. It revalidates every target before writes and
before the final atomic close. All-close membership changes, edits or replaced
lifetimes abort closure. Earlier successful saves remain durable if a later
save fails, but every session stays open. Real local/MemoryStorage KDBX tests
cover persistence, conflicts, failure/read-only, mirror warnings and concurrent
ownership; they do not establish native WebView/tray or Android runtime behavior.

`SecuritySettings.repeatPasswordOnlyWhenHidden` mirrors KeePass AceUI (default
true) in TypeScript defaults/normalization and Rust serde/Default. ConfigStore
legacy load and both boolean save/reload values are tested. Only this preference
is persisted; no repeat/primary password enters configuration. MasterPasswordFields
owns shared visibility/repetition UI for local/remote creation and master-key
changes. When visible with the preference enabled, the repeat field is cleared
and disabled; manual re-hide copies the primary value once, then hidden edits
must match. With the preference off both visible fields remain manually editable.
Every create/change handler calls passwordRepeatMatches against the current
preference before IPC. Welcome opens/tab changes reset visibility; master-change
success clears both fields and visibility. Credential IPC/native KDBX behavior
and origin guards remain unchanged; native config and synthetic handler/store
controls are separate from actual IPC/provider verification.

`move_group({sessionId: String, uuid, parentUuid, beforeUuid?})` moves a whole
group subtree into the explicit originating open session. `parentUuid: "root"`
means the virtual root; null/omitted beforeUuid appends, otherwise it identifies
one existing destination sibling. Native validation rejects roots, cycles,
recycle-bin sources/destinations, wrong anchors and read-only sessions before
mutation. A candidate database publishes one dirty revision; snapshot failure
restores the original database/publication state. Equivalent order is clean.
Same-parent sorting changes only the moved group's location time, preserving
previous-parent provenance; reparenting uses native move_to. The vendored exact
permutation API preserves every sibling's metadata. Save/reopen tests exercise
order, descendants, entry history and attachments with synthetic KDBX data.
Renderer invokeSessionState retains epoch/revision guards; browser demo uses
validate-first tree edits and remains separate from native persistence proof.

`DatabaseSettings.kdfParameters` exposes the imported KDBX costs exactly.
`KdfParameters` is tagged by algorithm: Aes has decimal-string `rounds`;
Argon2 (Argon2d) and Argon2id have decimal-string `iterations`/`memoryBytes`,
numeric `parallelism`, and version 16 or 19. Decimal strings preserve u64 values
beyond JavaScript's safe integer range, including byte remainders and legacy
zero AES rounds. Unknown/duplicate fields, malformed costs and truncating
Argon2 costs reject. A `DatabaseSettingsPatch.kdfParameters` value triggers the
existing clone/persist/adopt storage rewrite; if `kdf` is also present, its
algorithm must agree. Omitted parameters keep the algorithm-only legacy behavior.
Concurrent completion copies the requested KDF config and retains newer dirty edits.

`benchmark_database_kdf(sessionId: String, parameters: KdfParameters,
targetMs: u32) -> KdfBenchmarkResult` requires an open originating session before
and after blocking work. Results contain `parameters`, `elapsedMs`, `targetMs`,
`samples`, and `targetReached`. Targets are 100–5000 ms; calibration retains
Argon2 memory/lanes/version and varies only rounds/iterations. Every returned
candidate was measured through the vendored KeePass transform with synthetic
key/salt. A process-wide try-lock prevents concurrent benchmarks; benchmark-only
limits are 256 MiB and 64 lanes, eight measurements, fourfold maximum cost growth
and a 20-second elapsed check between measurements. This is not a hard timeout
or forced cancellation of an active hash. Benchmark does not mutate/persist.
Apply suggestion updates the draft; Save sends the parameter patch. Dialog view
guards and service session epochs discard stale replies; browser preview refuses
native benchmark. Native synthetic KDBX tests exercise timed calibration,
JSON parameter patches, save/reopen for all three algorithms, invalid-patch
rollback and concurrent metadata. Frontend handler/service tests verify explicit
apply/save and lifetime ownership; these do not prove native IPC/device behavior.

The neutral white/gray light ThemeColors preset is mirrored in TypeScript and Rust with the same
21 existing keys. No config migration is needed: selecting light reads the
built-in preset while saved custom theme colors remain untouched. Document
bootstrap publishes general.theme as data-theme so light-only visual rules are
removed when switching to dark/custom. Gray accents and white/gray surfaces replace warm fills;
shell/sidebar/card translucency is renderer decoration. Primary/danger/warning
buttons derive pale blue/red/lemon-yellow from existing link/danger/warning tokens;
light warningColor is #807500 in TypeScript and Rust, with relative-HSL button
tints retaining its yellow hue and dark action text. There are no new persisted
keys. No native opacity/material contract changes.

`settings.ts::updateGeneral("savedSearches", value)` normalizes names and query
defaults before publishing the store, using the same normalization as load and
persistence. Duplicate trimmed names receive ` N` suffixes in list order; no
query is dropped or overwritten. AdvancedSearchDialog's name-keyed list and
delete-by-name therefore observe one unique identity per query immediately.
`tests/saved-searches.test.mjs` covers subscribers, production save/delete
handlers and synthetic masked-config persistence/reload; the isolated browser
check additionally exercises the real keyed component and native Enter input.

`AppSettings.integration` mirrors KeePass `AceIntegration.UrlSchemeOverrides`:
`urlOverrideEnabled` (global-template switch, default on), `urlOverride`
(single global template, default empty, exact command spacing preserved), `builtInOverridesEnabled`
(bitmask over the 27 official built-in rules, `0` = all off), and
`customOverrides` (`enabled` / `scheme` / `urlOverride` rows). The built-in
table itself is code-defined in `config/settings.rs` and never persisted; a
hand-edited mask is normalized against the 27 known flag bits on load. Custom
rules are trimmed, lowercased, deduplicated by (scheme, target), and capped at 256. Both sides are covered by `check-contract` and config round-trip tests.

Entry URL opening goes through the `open_entry_url` IPC command: the entry's
`OverrideURL` template (when set) takes precedence over the enabled global
`urlOverride` template; otherwise the original URL is used. `compile_entry_url`
expands this first stage, then matches one scheme rule against the intermediate
URL (enabled built-ins first, then customs). The global switch gates neither
entry overrides nor scheme rules, matching official OpenEntryUrl/CompileUrl.
An empty entry URL never opens. Placeholders expand in
`platform/url_override.rs`: `{BASE}`/`{BASE:PART}` for the URL being overridden,
`{URL}`/`{URL:PART}` for the entry URL, `{USERNAME}`/`{PASSWORD}`/`{TITLE}`/
`{NOTES}` entry fields, `{APPDIR}`, browser paths, and `{PASSWORD_ENC}` (Windows
DPAPI with KeePass's fixed entropy). BASE is the original entry URL for entry/global
templates and the intermediate URL for scheme rules; URL always remains original.
There is no recursive scheme chaining. `cmd://` templates are split by
`parse_command_line` and launched as a child process; a plain override target
is restricted to valid http/https and uses tauri-plugin-opener rather than a cmd
shell. Raw vault fields cannot authorize commands, including after placeholder
expansion. Unchanged plain URLs use the frontend http(s) handler. Errors contain
no expanded destination or placeholder contents. Native compiler/dispatch-choice
tests, exact ConfigStore save/reload and legacy-load tests, actual frontend-store
tests and browser light/dark/narrow checks cover this addition; no external URL
or command is launched by these controls. The command remains desktop-gated.

Group snapshots retain `searchingSetting: boolean | null` as the original KDBX
tri-state and expose `enableSearching: boolean` as the effective value resolved
over the complete tree. Only null inherits; an explicit true/false overrides the
parent, and the root inherits true. `useEntryFilter` uses the effective value;
selected scope only chooses candidate groups. Native matching and REF use the
same resolver, while recycle-bin exclusion remains independent. This follows
the inspected official KeePassXC nearest-explicit-setting behavior (SP-S118).
GroupMetaDialog omits enableSearching when its effective toggle is unchanged,
so notes/tags edits preserve native None. The update command still treats an
omitted/null argument as keep, and a boolean as an explicit setting; a reset-to-
inherit UI/API is outside this fix. Demo creation uses null, and the demo service
resolves the whole tree on load and before/after mutations. Legacy demo groups
without searchingSetting retain their old boolean as an explicit setting;
already-lost inheritance cannot be reconstructed. Nine native temporary-KDBX
tests pass, including three saved/reopened serialized wire projections shared
with real-rune filter tests. Twelve frontend controls cover filtering, actual
demo services and extracted dialog submission. Wire projection normalizes random
identities and tests search fields; it is not full native IPC/page DOM proof.

SP-S116 adds `statusRevision` to native VaultState and both MutationDelta variants.
The renderer compares edit `revision` first, then this persistence-status counter;
it rejects stale status before touching icon caches or applying tree deltas.
adopt_persisted and note_save_failure advance the counter and invalidate snapshots
without changing the edit revision used by SaveJob/history selection. Deltas also
carry dirty/readOnly/mirrorWarning/modifiedAt from the current native session.
Legacy delta fields remain optional in TypeScript and retain the old delta
contract; missing statusRevision sorts as zero. Demo creation/loading supplies zero.
Eight actual-service controls and eight temporary native KDBX controls pass.
The configured full gate passes after the test-only Clippy correction and earlier
resource-guard interruption. Ordinary save retains valid history choices; these
controls do not prove actual IPC/device/provider scheduling.

Successful `complete_save_as` compares the captured edit revision before
advancing the session revision and invalidating the full snapshot cache.
Concurrent edits retain their dirty flag and modification time; the completion
publishes the new local path/name and cleared read-only/mirror-warning state.
Target-only changes therefore participate in frontend revision ordering.
Native temporary-KDBX tests deliberately interleave prepare/edit/full-read/
persist/complete; counter/warning states are injected and remote is MemoryStorage.

`vault.saveAs` updates the lock-screen quick-reopen path/display name only when
its reply is the snapshot actually accepted by the revision/epoch gate and its
session is still active. A rejected reply returns the current cache without
replacing that target. Its successfully written destination can still enter the
recent-files list. Six real-service synthetic tests cover ordering, replacement,
normal selection labels, parked/closed sessions and invoke rejection; they do
not validate native save-as snapshot revisions, Android IPC or provider writes.

SaveJob, RemoteRefreshJob and RemoteMergeJob own cloned password/keyfile values
as Zeroizing<String>/Zeroizing<Option<Vec<u8>>>. All five session factories wrap
the existing copies immediately, without adding a clone. Guards survive job
handoff, queued cancellation and consumer unwind; successful or Err returns drop
them too. Save can still move its database into the result because the job itself
has no Drop implementation. Refresh/merge result, target, revision, error
classification and IPC/DTO shapes stay unchanged. DatabaseKey, decrypted database,
framework and renderer copies remain separate ownership surfaces.

The four local/remote open/create commands accept `credentials::VaultPassword`
with the same JSON string shape. Its default String-only Deserialize wraps the
owned value in Zeroizing before the async command future is created/polled;
the guard moves into blocking work and back, covering preflight rejection,
unpolled/waiting-future cancellation, worker panic and failed session adoption.
Borrowed password values used by preparation/adoption are unchanged. Local
normal completion drops the guard before capture-guard application. The internal
generic payload supports safe destructor observation in synthetic tests; there
is no Debug/Serialize or raw-value extraction API. Renderer/framework IPC
buffers, open/create keyfiles and other secrets remain separate. The following
contract covers only the new master-change inputs.

`change_master_key` also accepts VaultPassword with the same JSON string shape.
Its successfully read new keyfile is immediately guarded by Zeroizing; both
temporary values move through the worker and remain owned until completion.
`VaultSession::complete_change` borrows `&str`/`Option<&[u8]>` and copies only
inside the resolved session callback. The synchronous session method guards
its new keyfile too. PersistOutcome adoption, revision handling and persistent
save-error counting are unchanged. Buffers inside read/preparation/framework/
renderer code remain separate audit surfaces; stored replacement is covered below.

Four local/remote open/create preparations return PreparedKeyfile, a Zeroizing
Option<Vec<u8>> established immediately after successful read_keyfile. It remains
guarded through preparation errors, worker return/panic and discarded outputs.
Commands take the bytes only inside VaultSessions::open's actual adoption callback.
An active-slot mutex refusal drops the guarded result. Registry open adopts first
and locks its registry afterwards: its local Unregistered guard closes the fresh
session on callback error, registry poison or unwind. Successful registration moves
the session out, leaving an empty guard. Direct session methods transfer only at
immediate adoption. Session-owned inputs and IPC JSON/DTO shapes stay
unchanged, with no extra keyfile clone. Stored replacement/close still wipe the
adopted Vec. Save/refresh/merge job clones and framework/renderer buffers are separate.

`session::wipe_replaced_keyfile` takes/wipes the previous stored Vec before
adopting a new Option<Vec<u8>>. Local replace, remote adoption and complete_change
all use it, including removal to None. Owned local/remote inputs still move
without copying; master completion keeps its existing borrowed-copy contract.
The keyfile-replacement fixture extracts actual adoption/replace/completion/close
methods and wipe helpers, binding Vec to a live-owned observer. Database,
transport, UUID, snapshot and outcome adoption remain stubs; tests cover25 paths,
13 old values and12 adopted new values, not whole-process or native IPC erasure.

Native KDBX Timestamp deserialization requires exactly eight Base64-decoded
bytes and checked duration/date arithmetic relative to 0001-01-01. Invalid
lengths or unrepresentable dates return fixed errors with no source content.
ISO parsing and representable signed seconds retain the previous contract;
optional missing/blank timestamps are unchanged. Synthetic native inner XML
checks and normal KDBX save/reopen controls do not establish damaged encrypted
KDBX/Tauri handler/device/official-client behavior or a whole-process crash.

Entry-exchange `XmlCustomIcon` retains an optional dedicated-text Name and
optional Unix-second LastModificationTime. Resolved `PastedCustomIcon` owns
data/name/native time, with no source identity. Insertion creates a fresh icon
then restores both optional metadata values, including None instead of the
native constructor's current-time default. Dedicated name text keeps empty,
whitespace, Unicode and CR bytes in the internal dialect. Each independent icon
copy charges image bytes plus UTF-8 name bytes against the shared preparation
budget before either allocation. Invalid dates reject during preparation;
unique missing/invalid image data and unresolved references remain separate.
No IPC/renderer schema or official-client/container proof is added.

Entry-exchange `XmlCustomDataItem.LastModificationTime` is optional Unix seconds
in the existing internal dialect. The writer carries each native metadata item's
whole-second timestamp; preparation resolves it to `NaiveDateTime` and rejects
out-of-range integers before returning entries. Insertion retains that time while
the pasted entry itself still gets a fresh UUID and creation metadata. Missing
timestamps remain None. This does not add an IPC field or official PlainXml
Base64/ISO timestamp interoperability, and subsecond fidelity is not established.

DatabaseSettingsDialog replaces its three local choice-button blocks with the
typed `RadioGroup` template. KDF changes restore imported/default draft costs;
compression still binds its original value;
cipher maps the renderer-only keep choice back to null before the unchanged
save patch builder. Keep Twofish therefore never becomes a writable algorithm
or an IPC value. Existing load/save/session guards remain; dirty/save now also
compare and submit exact KDF parameter values.

Entry editor AutoType updates replace only the exposed enabled/sequence/association
settings. `build_entry_autotype(input, previous)` retains the same entry's native
DataTransferObfuscation; standalone updates and the unified save candidate both
provide that prior configuration. Missing configuration and creation default to
None, while omitted/null save autoType still keeps the whole original config.
Native reopened-KDBX regressions cover current/history/time and rollback; no
public DTO field, replay implementation or clipboard operation is added.

Entry-exchange AutoType writes `DataTransferObfuscation` as canonical `0`/`1`.
`parse_auto_type` resolves it into native `AutoType` before insertion, preserving
the known None/UseClipboard setting. Missing markers retain the legacy None
default; trimmed unsigned integer aliases of 0/1 are accepted, while unknown,
empty or damaged codes refuse the whole document with a fixed error.
`PastedEntry.auto_type` holds the resolved native configuration and insertion
clones it. Existing enabled/sequence/association behavior is unchanged. Synthetic
tests cover known configuration transfer, not arbitrary text or replay efficacy;
official client formats and replay efficacy remain separate.

Entry-exchange custom icon definitions have one exact decoded XML UUID text
identity per document. Preparation checks all definitions before filtering
missing/invalid data, rejects duplicates with a fixed error and publishes no
partial entry list. Reordered unique definitions and repeated entry references
remain valid, including empty/unused definitions. This gate adds no trimming,
UUID canonicalization or new policy for unique malformed/missing data or
unresolved references. `exchange_icon_identity_tests.rs` covers ten refusals,
native shared-definition generation and temporary KDBX reopen controls.

Internal entry exchange carries every custom metadata value and key.
Unmarked `CustomData/Item` values retain the legacy exact `Option<String>`
contract; `SecPivotType="Binary"` requires a present Base64 Value and
`SecPivotType="None"` requires an absent Value. The writer marks only Binary/None
and leaves ordinary text unmarked. Preparation validates exact per-entry keys,
types and bytes into `PastedCustomDataItem` before target insertion; unknown
types, invalid combinations or damaged encoding refuse the whole document with
fixed errors. Binary bytes share the existing attachment/icon copy budget,
including padded exact boundaries. This is a SecPivot internal extension;
KDBX metadata type inference, subsecond/foreign timestamp formats and official
client interoperability remain separate.

Entry-exchange custom metadata keys must be unique within each parsed entry.
`parse_entry` checks exact decoded `CustomData/Item/Key` values in a separate
per-entry set and returns a fixed error on duplicates before publishing a list.
Ordinary fields and custom metadata may use the same name; names are not trimmed,
case-folded or Unicode-normalized. Three `exchange_custom_identity_tests.rs`
regressions cover nine refusals and distinct-name/entry-scope/ordinary-namespace
native KDBX reopen controls. Native KDBX metadata typing, icon UUID canonicalization
and foreign-container interoperability remain separate audit work.

Entry-exchange ordinary field names must be unique within each parsed entry.
`parse_entry` checks exact decoded keys before adding ordinary values and refuses
the entire document with a fixed error on duplicates; it does not choose a later
value/protection flag. Per-entry scope keeps the same field in separate entries
valid. No trimming, case folding, Unicode normalization or repeated unescaping
is added. Legacy binary references resolve first in their own namespace, so
legal repeated/shared attachment references remain supported. Three
`exchange_string_identity_tests.rs` regressions cover 18 refusals plus distinct
name and repeated-binary native KDBX reopen controls; full foreign schema/client
interoperability and other metadata identities remain separate work.

Entry-exchange gzip decoding uses `MultiGzDecoder` through the shared limited
reader: every continuous member contributes to one output budget, and bounded
successful output reaches underlying EOF, checking later trailers and rejecting
trailing garbage. Empty members and byte-split XML/UTF-8 are valid; XML validation
runs only after their complete output is assembled. Fixed damage/size errors
publish no prefix. Five `exchange_gzip_member_tests.rs` regressions use at most
4097 synthetic output bytes, including native KDBX reopen checks; this is not
production-limit/OOM, full gzip-header or foreign-container interoperability.

Entry-exchange parsing validates the complete XML envelope before Serde reads
the model: exactly one complete `KeePassFile` root and real EOF, with only XML
whitespace, comments and processing instructions outside it. Existing pre-root
declaration/DOCTYPE handling is retained; these events after root start reject.
Malformed/trailing envelopes return a fixed content-free error before any list
is published. `exchange_document_tests.rs` covers 13 invalid suffixes, four root
controls, legal surrounding misc and synthetic native KDBX reopen fidelity.
This envelope gate does not establish full XML schema/encoding or foreign
container interoperability; gzip-member validation is described above and the
field and binary model contracts still apply.

Entry-exchange encoding caps both the uncompressed document and complete framed
payload at 64 MiB, matching the receiver. Input rejects before compression;
checked frame length includes gzip, optional DPAPI and the four-byte flags word
before return. `exchange_encode_tests.rs` covers small injected boundaries,
including native Windows DPAPI overhead. XML generation and total allocation
costs are separate; no production-sized or clipboard/client proof is implied.

Entry-exchange parsing shares a 64 MiB budget for owned attachment, custom-icon
image/name and marked metadata bytes across every entry. References charge their complete
byte length before cloning; metadata decoding uses bounded scratch and charges
complete output before publication. Overflow returns a fixed size error and no
partial parsed list. Unreferenced definitions consume no copy budget; zero-byte
images still charge any copied name bytes.
`exchange_expansion_tests.rs` uses small injected budgets and synthetic fixtures,
including valid shared-reference KDBX reopen checks. This bounds binary/name copies,
not total heap, definition-pool, XML-model, insertion or copy-side costs.

Native entry-exchange gzip output uses `gunzip_limited`, called with the existing
64 MiB bound by `gunzip`. It reads up to limit+1, rejects overflow without returning
a prefix, and reaches real gzip EOF for within-limit output so existing flate2
CRC32/ISIZE/truncated-footer checks run even at the exact limit. Size and damaged
data use fixed errors. Saturating limit arithmetic also supports an empty stream
at usize::MAX. Four native tests inject limits at most4096 bytes (plus one overflow
byte) and cover a parseable XML prefix, footer damage and legal boundaries;
production wrappers have small valid/corrupt framing controls. No direct64 MiB,
clipboard, allocation/OOM or cross-client proof is implied. Full gzip-header/container
semantics and XML-generation budgets remain separate work; attachment/icon copy
expansion now has the independent cumulative bound described above.

Entry-exchange binary definitions require globally unique numeric IDs. The
parser rejects duplicate definitions before publishing any entries, including
identical/empty bytes, numeric aliases and unreferenced duplicates; the fixed
error contains no IDs or content. Sparse/reordered unique definitions and
multiple entry references remain valid. Unreferenced unique definitions are
accepted but are not inserted as attachments. The shared synthetic fixture
`tests/fixtures/exchange-binary-identity.json` covers six refusals and three
valid native framing/parse/insert/save/reopen/re-export controls with independent
XML/Base64 analysis; this does not establish foreign-container interoperability.

Native entry-exchange document generation refuses any ordinary field whose
original name starts with the exact `BinDes-` prefix. The legacy String-based
attachment references share that namespace, so numeric names could become
attachments and other suffixes could prevent pasting. The fixed error contains
no field names/values, and any conflict aborts the whole selection before a
document is returned for clipboard framing/writing. Source data is unchanged;
near-prefix names and real empty/nonempty attachments retain their identity.
Full prefix-field preservation needs a distinct attachment representation and
independent legacy/foreign-client compatibility work; old ambiguous blobs are
not repaired or guessed by this writer gate.

Entry-exchange `XmlBinary.data` uses default `$text`: self-closing, explicitly
empty or whitespace-only Base64 elements represent zero-byte attachments.
`@ID` remains required, and the binary envelope rejects unknown attributes or
nested data before insertion; invalid Base64 and missing references still reject.
This is the current internal payload contract, not an implementation of foreign
binary compression. `exchange_binary_tests.rs` covers mixed empty/nonempty and
protected/unprotected data through framing, native insertion/save/reopen/re-export,
equivalent empty forms and malformed controls without OS clipboard access.

Native entry-exchange `XmlStringValue` uses `$text`, including exact empty and
ASCII/Unicode whitespace values, and the document writer references CR as
`&#13;` before gzip framing. Field keys and attachment names retain source text;
ordinary/protected flags remain unchanged. The payload still uses SecPivot's
legacy plaintext `Protected` dialect, not official PlainXml `ProtectInMemory`.
`exchange_text_tests.rs` exercises document/frame/decode/parse/insert and temporary
AES KDBX save/reopen without clipboard I/O, plus reference/empty/missing Value
and attachment-name controls. Container/timestamp/history/client compatibility
and actual OS clipboard behavior remain separate and unverified by those tests.

KeePass XML imports validate complete raw `String/Key` identities before any
group creation or bulk IPC. Empty names, edge whitespace and duplicate names
(including standard columns, OTP and managed rules) reject the whole file with
`error.unsupportedXmlFields`; the current native full-field writer normalizes
custom names, so these inputs cannot be safely guessed. Supported raw values,
protection flags and rule modes are unchanged. The shared synthetic
`tests/fixtures/xml-migration-wire.json` records actual Edge DOMParser/production
IO wire inputs with independently decoded native PlainXml expectations; native
tests exercise serde/import/save/reopen/re-export and masked snapshots. This
does not establish full XML group, history, attachment or foreign-client fidelity.

`get_history_website_rules({sessionId:String, request:{uuid,index,selectionToken,source}})`
returns `WebsiteRuleSet|null`. The strict request requires every field; source is
`version` or `current`, with content-free rejection for unknown source strings.
Both sides validate the original selection and historical existence under the
session lock, so current values cannot come from a later revision. None means no
managed field; an empty valid set remains enabled/no-match; malformed stored JSON
rejects. The current and historical readers share the native validated parser.
The renderer read requires a HistorySelection and original session epoch and
rejects closed/replaced results. HistoryVersionDialog receives sessionId from
EntryDetail and uses HistoryRuleView for explicit loads, source changes, retry,
hide and disposal. Switching/hiding drops prior contents immediately; late
responses cannot publish after an operation, selection, owner or lifetime change.
Ordinary snapshots keep presence/diff hints only. Twelve isolated DOM cases and
synthetic service/native tests are separate from real WebView/provider proof.

`get_entry_history` now requires `sessionId: String`. Every `HistoryVersion`
includes `selectionToken`, formed from a random native database lifetime, its
u64 revision, canonical entry UUID and index. `restore_entry_version` and
`delete_entry_history` require the original session, index and token and validate
them under the same session lock before any mutation. A changed revision or
database lifetime returns `HISTORY_SELECTION_STALE:` with a content-free message.
Any vault revision conservatively invalidates the selection; local/remote open
renew the random lifetime even at the same path/revision, remote refresh/merge
advance revision, and a plain save without edits retains selection validity.
Tokens derive from no protected contents and never enter persisted KDBX/config.
Renderer APIs accept a `HistorySelection` object, reject bare indexes before IPC,
and guard read/write completions against closed or replaced Symbol lifetimes.
EntryDetail forwards the retained version, closes an obsolete preview and
invalidates its cached list on refusal; selecting History again reloads it.
Synthetic native/real-service/extracted-handler tests cover these boundaries;
explicit historical policy reads use the contract above; live WebView/Android behavior remains separate.

`save_entry({sessionId: String, request: EntrySaveRequest}) -> EntrySaveResult`
owns single-entry editor creation and editing. `request.target` is explicitly
`{mode:"create"}` or `{mode:"edit",uuid}`; an omitted edit UUID or extra create
UUID rejects, never defaults to creation. `input` retains the full-field contract;
optional/null `autoType` and `flags` preserve their current values. Flag members
retain absent/null keep, empty-string clear and explicit-value set behavior.
The native candidate validates target, attachments, foreground and managed-policy
conflicts before writing, then applies content/Auto-Type/flags in one tracking
scope for edits, trims history and publishes one revision. A final snapshot error
restores the original database, dirty/revision/modified metadata and snapshot cache.
Creation returns its exact UUID with the masked state and creates no initial
history. Memory-only CRUD remains available after save degradation, like existing
editor commands; persistence retains its own writable gate. Standalone mutations
remain available for other callers, and edit-multi retains `update_entries`.
Renderer UUID/state publication requires the captured Symbol lifetime even after
remote replacement; a closed/replaced response rejects. The editor uses the
returned UUID for selection rather than comparing creation timestamps. Browser
preview applies one cloned draft and validates its targets/foreground, without
proving native history, KDBX or provider behavior. Native candidates temporarily
clone decrypted data within the session; no large-vault memory benchmark or
allocator-erasure guarantee is implied.

`EntrySaveRequest.websiteRules` is optional/nullable: missing/null keeps the
managed policy, `{mode:"clear"}` removes it, and `{mode:"set",rules:WebsiteRuleSet}`
replaces it (including an empty explicit no-match set). Unknown members and
malformed structures reject with a fixed message without echoing input values.
Create requests cannot combine the custom-field policy source with this patch.
Validation uses the effective OverrideURL after flags: adding rules rejects an
inherited nonempty override, explicitly clearing it in the same save is allowed,
and clearing rules permits a new override. Content, flags and policy share the
candidate, tracked history, revision and snapshot rollback above.

`EntryEditorDialog` owns a `WebsiteRulesDraft` across tab changes. An initial
presence hint triggers one untracked explicit-session read; failures keep save
disabled until retry or explicit removal. Latest-operation and disposal guards
prevent stale publication; save-state changes never reload the draft. No policy
baseline plus a final disabled draft omits the patch, including blank templates.
Templates resolve policy and every hidden value together before replacing the
draft; missing/null policy reads for a presence hint reject the whole prefill.
`WebsiteRulesPanel` is controlled metadata UI with host default, exact URL bytes,
128-row ceiling and visible override conflicts. Browser preview refuses explicit
policy changes before publishing any draft fields. Its isolated renderer fixture
uses synthetic read/session/save seams; native persistence is tested separately.

`HistoryDiff.websiteRules` compares managed-field presence, complete stored bytes
and its protection flag inside the native session; it sends only the boolean.
Both per-entry history and consecutive timeline transitions use this comparison.
The managed field stays excluded from ordinary custom-field arrays and difference
lists. `HistoryVersion.hasWebsiteRules` remains only a presence hint, including
for malformed foreign policies. History details include the boolean in their
count and Metadata indicator and can switch the historical/current presence
summary; the timeline labels it Website rules. Presence summaries do not fetch policy values; history offers a separate explicit read.
An exact same stored value/protection is unchanged; no field and an empty foreign
field differ. On-demand rule content is read only through the validated historical selection contract above.

Native renderer state publication registers an addressed session's epoch at
admission, including valid explicit IDs not listed yet. Each admission after
disposal and each replacement uses a fresh Symbol identity, so failed re-admission
of an old ID cannot match earlier responses; no disposed-ID ledger is retained.
Completion reads the
current epoch without recreating a missing lifetime. A disposed owner rejects
with the existing no-open-database error; replacement epochs retain the current
snapshot instead of caching the old response or its icons. Remote replacement
uses the same captured epoch. `list_sessions` reads capture `topologyRevision`;
successful open/create/close/switch transitions invalidate older tab-list results.
Listed uncached sessions receive an initial epoch and remain activatable.
Successful backend `close_all_vaults` immediately clears renderer state, tabs and
session/icon/epoch caches before awaiting temp cleanup. Cleanup tokens retain
their existing retry behavior. Synthetic real-service regressions cover these
boundaries; IPC schemas/native persistence, secret getters and UI view guards
remain separate contracts.

Remote `secretKey`/`secret_key` is an opaque password or signing key: frontend
normalization, queued `set_config`, native normalization, protected persistence
and transport construction preserve every character, including edge whitespace.
Only the exact empty string keeps an existing stored credential; a whitespace-only
replacement is a new nonempty value. Endpoint/region/bucket/access-key/prefix/name
normalization remains unchanged, and stored credentials still cross IPC masked.
Frontend real-service and native encrypted-reload/Basic-wire tests cover synthetic
values; no real provider, mobile secret store or recovery of already-trimmed keys
is implied.

WebDAV `RemoteObject.key` is a logical Unicode path, not a percent-encoded URI.
`href_to_key(base_url, href) -> Result<String, String>` decodes each path segment
exactly once before the shared request builder encodes it. Literal plus and
percent-looking names retain their identity. Absolute/path-absolute hrefs and
encoded endpoint paths are supported; legacy base-relative strings retain their
existing interpretation. Query/fragment suffixes are excluded from the path.
Raw dot segments are checked before URL normalization. Invalid escapes,
UTF-8, encoded slash/control/dot segments, interior empty segments and absolute
paths outside the configured root reject the entire list with content-free errors.
Absolute href authorities still do not select the request destination. Direct
create/open keys and S3 keep their existing logical-key contract. Bounded loopback
list/GET/PUT/readback tests cover resource identity, not real provider compatibility.

WebDAV href/size/modified properties are read as complete simple XML values.
Text, CDATA and standard named/numeric references concatenate without per-event
trimming; comments/processing instructions do not erase preceding text. Reference
decoding is once per event, preserving literal entity-looking text. Trim only the
complete value, then apply the existing URI decoder or optional metadata parser.
Unknown references, invalid decoding and nested/truncated property content reject
the whole list with content-free errors. Missing/empty size/date hints and existing
collection handling remain. `tests/fixtures/webdav-xml-text.json` supplies eight
independent standard-XML controls; the native wire regression covers thirteen
filename classes. Namespace/context/status/full XML handling is described below;
provider compatibility remains separate. No IPC/schema
changes are involved.

WebDAV list publication additionally requires exactly one completed multistatus
document root. A second root, unclosed envelope, wrong-root error page or
non-whitespace outside the root fails with a content-free document error.
The envelope pass runs after property parsing, retaining existing field-specific
failures; it uses a streaming depth counter and does not publish partial objects.
Valid empty lists, case-compatible local tag names and surrounding XML whitespace,
comments and PI remain supported. The envelope pass alone does not validate
namespaces/propstat/full XML or resolve external entities. The shared strict-JSON
tests/fixtures/webdav-document-envelope.json supplies independent document controls.

WebDAV PROPFIND explicitly requests DAV:resourcetype alongside size/date, matching
the parser's collection filter. The request-driven native HTTP fixture excludes
non-slashed collections and keeps normal/extensionless files and metadata.
Unavailable type/size/date remain optional; filename extension or zero size is
never used to infer collection membership. Namespace/context handling is described
below; provider limits remain, with no IPC/schema/dependency change.

WebDAV uses NsReader expanded names and expected parent containers for responses,
href, propstat/prop metadata and resourcetype/collection. Unknown/unexpected
elements and their entire subtrees are ignored, including familiar DAV-looking
descendants. DAV prefix aliases/default namespaces and existing uppercase names
remain compatible. An entirely unqualified root selects a separate legacy mode;
unqualified children under a DAV root are not DAV fields. Non-DAV roots and
unbound prefixes reject without XML contents. Scalar errors remain content-free,
and namespace parsing does not resolve external entities. The strict-JSON
tests/fixtures/webdav-namespaces.json corpus covers sixteen independent controls.
Status/full XML handling is described below; provider semantics remain separate.

WebDAV DAV:status is interpreted only directly under response or propstat.
Each propstat accumulates properties until its closing tag. When status is present,
only2xx contributes size/date/type; status may precede or follow prop.
Unavailable properties remain optional and never hide an otherwise listed file.
A non-2xx response-level status excludes that resource. Successful collection
properties retain the existing collection filter. Entire missing-status blocks
retain established compatibility rather than guessing a status code. Present
empty/malformed/duplicate status rejects the complete list with the fixed
"WebDAV 列表状态码无效" error; reason phrases never enter diagnostics.
The three-digit100–599 code uses an HTTP numeric major.minor version token;
complete text/CDATA/reference assembly and namespace/context checks still apply.
remote/webdav_status_tests.rs covers ordering, mixed failures, type fallback,
response statuses, malformed/duplicate lines, extension isolation and real
no-auth loopback PROPFIND. No IPC, config, dependency or credential path changes.

WebDAV list reads use read_response_capped, refusing declared/chunked bodies
over8MiB before returning decoded text. webdav_xml.rs decodes without replacement:
BOM/UTF-16 signatures precede HTTP charset, then XML-declared encoding/default
UTF-8. UTF-16LE/BE with/without BOM and legacy known charsets retain exact names;
invalid bytes or unknown explicit labels reject with a fixed error. Decoded UTF-8
also caps8MiB. These are byte ceilings, not aggregate parser/decoder heap limits.
Preflight caps262144 XML events,64 element levels,128 attributes per element and
262144 total attributes, including ignored extension content. Outputs cap10000
objects and do not return a prefix on refusal. The pinned roxmltree0.21.2 tree
validator bounds262144 nodes, with DTD disabled and no entity resolver. A second
strict reference/attribute/PI check covers surrogate substitution and reserved
PI names that the tree parser alone accepts; XML1.0 legal scalars are mandatory.
Known-field/envelope diagnostics remain; full-document failures expose only
"WebDAV 列表 XML 文档无效". Arbitrary extensions are still ignored semantically
but must be well formed. XML1.1/DTD documents are explicitly unsupported.
31 independent Windows .NET Framework XmlReader cases plus real no-auth loopback
encoding/size checks cover these paths. Real providers/WebView/Android and unknown
DAV schema/extension semantics remain separate. No IPC or application setting changes.

Welcome local/remote open and create forms accept a password, a selected keyfile,
or both, matching native build_database_key and LockScreen. An empty password is
rejected only when no keyfile is selected; local and remote creation validate
confirmation using the current repeat/visibility preference. Keyfile
requests never remember a password-only credential. Existing backend keyfile
validation and IPC shapes are unchanged. tests/welcome-credentials.test.mjs
executes the four production handlers with synthetic service seams; native
keyfile-only create/change/reopen controls are separate from picker/provider proof.

The patched shared Argon2 transform rejects KDBX u64 iteration or byte-to-KiB
memory values that do not fit u32 instead of truncating them. Existing open/save
error contracts carry the failure; no IPC, config schema or default changes.
Native local/remote open keep the active session and avoid mirror creation on
these failures. Save serialization rejects before destination publication,
preserving the previous file. Two empty synthetic KDBX4 fixtures under
tests/fixtures/kdf-overflow-* reproduce the original reader/writer mismatch;
their provenance hashes identify the unpatched registry producer.

The KDBX internal XML writer represents raw CR as character references after
trusted text-only serialization, preserving CR/CRLF in ordinary field values/
keys, current/history versions and group/meta text. Literal entity text retains
its escaped spelling and protected fields retain their base64 ciphertext. The
reader keeps standard XML normalization for raw CR from other producers.
Entry StringValue explicitly deserializes `$text` through a direct String
converter, preserving ASCII and Unicode whitespace. The pinned QuickXML reader
retains blank events only for structs with a dedicated `$text` field; structural
maps and generic optional metadata keep their existing rules. Empty Value and
missing-Value rejection, protected Base64 and current/history semantics remain.
Original-registry fixture/XML provenance and native open/rewrite/current/history
regressions cover this boundary. Invalid XML scalars and group/meta whitespace
remain separate; this change does not recover already-lost content.

KDBX to_xml validates the XML 1.0 Char ranges on actual serialized text before
encrypted destination publication. Forbidden ordinary values/keys/group/meta
and history text fail with a content-free error, preserving the previous file
and live dirty edits. Protected Base64 keeps arbitrary underlying scalars;
TAB/LF/CR/NEL and allowed supplementary noncharacters retain their values.
Import remains lossless in memory; invalid historical ordinary text can also
prevent saving. The reader is unchanged and no automatic sanitization/recovery
or complete native-client compatibility is implied.

CSV export in `utils/csv.ts` and `vault/serialize.rs::escape_csv` adds the
existing formula guard apostrophe to the field value before RFC 4180 quoting.
Commas, quotes and CR/LF therefore remain within one cell. This preserves the
guarded value, not an exact original-value round trip: an inserted guard stays
in imported text and literal source apostrophes must not be stripped. Native
file and frontend wire regressions cover all six guarded prefixes and ordinary
quoted values; independent Python stdlib CSV reads corroborate their boundaries.

`parseCsv` preserves BOM-free text, quoted empty fields, escaped quotes and
embedded CR/LF; CRLF, LF and CR delimit records outside quotes. Malformed quote
placement, trailing text after a closing quote and unterminated quotes throw
`CsvParseError` before any rows return. `io.csvToImportEntries(text, language?)`
translates that content-free error with the current locale by default. The main
CSV handler catches it under the captured view and stops before group creation
or batch IPC. It also discards an obsolete picker completion before parsing.

The XML page handler likewise checks the captured view before conversion and
catches parser failures with localized content-free feedback before any group
or batch write. Its picker lists XML only; Android MIME fallbacks still cover
text/xml and generic provider text. Malformed and encrypted-field XML continue
to fail at the existing parser boundary, while stale picker results do not parse.

New-entry templates resolve all hidden password, OTP and protected-field values
atomically through `resolveTemplateSecrets`. Failed reads retain the draft and
show an error. Component destruction or a session/path change invalidates pending
template completion; the selector is create-only and blank resets template fields.
Recursive `GroupNode` instances forward both `templatesGroup` and `ontemplates`,
so nested group menus retain the set/unset label and dispatch the page callback.

Persistence returns `PersistOutcome { hash, mirror_warning }`: once the remote
upload commits, failure of its optional local mirror is a warning, never a failed
upload. Save, key change, settings rewrite, creation, merge and RPC completion
adopt the committed hash/key and expose `VaultState.mirrorWarning` (null clears it).
Even a stale merge completion advances the remote base while preserving live edits.

Remote OS-keyring field addresses include a hash of the canonical data root and
the full `kind/name` profile path. S3/WebDAV names and portable installations
cannot overwrite one another; legacy embedded keyring references still load and
are migrated to the scoped address on save. Windows DPAPI inline values are unchanged.

This reference defines the frontend ↔ backend contract. Update it together with any change to IPC commands, serde types, config schema, or vault serialization.

`io.pickSaveFile({defaultPath, filters?})` owns native destination selection for
CSV/XML/emergency HTML and both attachment-save entry points. Android uses
`saf.createDocument(fileName, mimeTypes?)`; desktop keeps plugin-dialog save.

Single-instance guard: on desktop, `tauri-plugin-single-instance` is registered
FIRST in `run()`'s builder chain (official requirement); a second process launch
focuses the existing main window (unminimize/show/focus) and exits. The plugin
crate compiles to an empty module on Android/iOS, so the registration is
`cfg(desktop)`-gated; one process per mobile app is already guaranteed. Fixed-on
native behavior mirroring KeePass `LimitToSingleInstance` (default on) — no
config key, and the process-level behavior has no unit test.
Vault create/save-as keep the KDBX MIME default. The helper returns only the
selected path/URI and never remembers exports as recent vaults. Caller view
guards still run before backend secret extraction/write, and emergency HTML
captures `includePasswords` before selecting. Export/attachment IPC schemas and
session-id routing are unchanged. Their writers share `file_io::write_named`:
local paths use atomic replacement; mobile URIs reuse bounded old-content read,
write/readback verification and verified rollback, with file-specific errors.
Temporary export/attachment command buffers and URI readback/rollback buffers
use Zeroizing. Host tests do not prove native Android provider compatibility.

Text imports on Android select via `saf.openDocument(mimeTypes?)`, whose default
remains the KDBX MIME set for vault opening. Import filters include their format
MIME and plain-text/binary provider fallbacks. `read_text_file({path, fileName?})`
accepts an opaque document URI plus its provider display name; local paths always
validate their actual extension and ignore `fileName`. CSV/XML/JSON/1PIF are format
filters, not path authorization. Reads use `vault/file_io::read_with_limit` with
an 8 MiB streaming ceiling and strict UTF-8. Missing/unsupported document names
fail before reading. Picker and read completion both require the original view;
A→B→A after a picker opens cannot start an obsolete plaintext read. Native
provider behavior still needs Android APK/device verification.

`BridgeApprovalPrompt` captures the displayed request object before invoking
`bridge_approve`. Success, failure, busy cleanup and the dismissal callback apply
only while that exact request is current. Replacing a prompt or unmounting
invalidates old IPC completions; an old approval cannot mark or dismiss a new one.
This renderer guard does not replace backend token/session/lifetime validation.

Permanent entry/group deletion and recycle-bin emptying use EntryTrack/GroupTrack
remove, recording concrete DeletedObjects timestamps for every removed object,
including recursive descendants. Ordinary moves into the bin record no permanent
deletion. These UUID/time markers survive KDBX save/reopen and prevent untouched
stale copies from reintroducing deleted records. Genuinely newer content edits
retain the existing merge winner policy; deletion is not an unconditional veto.
Batch UUID validation precedes removals or tombstones. Untracked removal remains
appropriate for temporary merge detachment, which must not create user deletions.

EntryTrack drop explicitly collects released snapshot attachment IDs after
permanent removal has erased their reverse references. Collection requires no
remaining lease or recursive current/history owner. Other shared payloads and
preexisting unrelated orphan headers remain. Native single/batch/subtree and
recycled/empty-bin paths verify current/history removal through save/reopen and
surviving attachment bytes; dependency tests cover aliases and nested guards.
The separate merge finalization contract handles prepared imports.

prepare_attachment_merge returns an opaque in-memory AttachmentMergeState with
the prepared binary IDs and destination's original unreferenced header IDs.
complete_attachment_merge still installs source winners and releases preparation
leases without early collection. After source/losing history union and local bin
restoration, finalize_attachment_merge validates no remaining leases or missing
recursive owner payloads and collects unowned prepared IDs. Original destination
orphan headers and binaries introduced after preparation remain. Source orphan
headers retain the existing exclusion. Actual deleted entry/subtree merges and
saved orphan-header fixtures cover both directions and repeated save/reopen;
existing history/bin/current winner tests protect late owners.

First-party take_shared_histories removes and retains both original histories
from matched entries in temporary canonicalized clones before the crate merge.
The dependency therefore cannot normalize missing historical dates to the epoch.
Source-only entries keep their histories. union_history compares original optional
modification timestamps plus complete content, including creation and expiration, after actual
winners/deletions, before restoring the local bin and final attachment collection.
Undated and genuinely epoch-dated snapshots remain distinct; same-time content
and creation/expiry variants survive, and repeated merges do not grow duplicate versions.
Synthetic KDBX save/reopen, both merge directions, history restore and repeated
merge cover this path. Same-time current-content conflicts still refuse publication.
This preserves more historical variants than official KeePass's timestamp-only
history union; real client round trips remain an independent compatibility boundary.

Patched native group merge decides each object's deletion independently. A newer
deep entry/group edit restores its required ancestors, while unchanged siblings
still follow their own markers. Group removals run child-first after all entry
and group moves and require emptiness; no ancestor removal cascades over a
survivor. Retained ancestors lose obsolete markers and Deleted log events cover
actual removals only. Equal/missing timestamps and content-before-location
fallback keep the existing policy; unknown deletion times remain asymmetric.
This is not a complete cross-client deletion-lifecycle guarantee.

After restoring the final local recycle bin, first-party merge unions both
original DeletedObjects maps for UUIDs absent from the final entry/group/custom
icon sets. It retains the latest concrete time (concrete supersedes unknown),
including objects both copies deleted and records the recipient never received.
Existing merge-generated markers also participate. Final active/bin/icon
survivors do not receive new markers through this union. Object winner rules,
existing survivor markers and local-bin collision semantics remain unchanged.
This prevents three-copy resurrection from dropped/older deletion metadata;
unreferenced attachment retention and physical erasure remain separate concerns.

`RpcSideChannelPrompt` dismisses and releases its pending password on expiry,
manual close and unmount. Its wall-clock countdown catches delayed timer callbacks
and refreshes on focus/visibility resume and before copy. Old timer/copy completions
must still own the same request object to update the UI. The event payload is
`{ requestId, password, expiresInSecs }`; `requestId` is a process-monotonic decimal
string, distinct from the connection id. `rpc-side-channel-ended` carries only
`{ requestId }` on subsequent setup (proof or replacement) and connection exit.
The renderer closes only the matching prompt and remembers the latest nonsecret
identity, rejecting old/duplicate shows and end-before-show delivery. A connection
owns a secret-free RAII prompt lease; its end callback never locks vault/lifetime
state. `vault/session_end.rs` provides weakly registered, nonsecret one-shot
signals ended centrally by successful active-vault transitions in `VaultSessions`.
The prompt registers under the active mutex; open/create adoption, active close,
lock and tab switch therefore end even idle prompts. Parked close, failed changes
and idempotent switch preserve them. Proof with an already-ended signal is refused,
including a return to the original stable tab id. No new IPC command is required.

KeePass XML export uses the official PlainXml value contract: escaped literal
text and `ProtectInMemory="True"`. Import decodes old unencrypted `Protected`
Base64 only when `Meta/Generator` identifies SecPivot, with strict UTF-8 validation;
foreign encrypted fields and mixed protection markers fail before any import writes.
Native `TimeOtp`, `HmacOtp`, `SteamOtp` and `steam` fields remain custom fields,
including their protected flags; only `otp` uses the dedicated input. XML export
writes actual OTP keys once and includes entry expiry. Browser export-row mapping
copies custom fields and expiry instead of reducing XML to the CSV field set.
XML export encodes CR as a character reference to preserve credentials through
XML newline normalization. Both writers reject characters outside XML 1.0's
Char production before destination I/O rather than deleting them. Browser
`buildKeePassXml(rows, lang?)` uses the UI locale for its content-free error
(default English for existing callers). Rust's intermediate document is
Zeroizing, including failure paths; returned command content retains the existing
zeroizing writer boundary. PlainXml still cannot represent every KDBX secret.

Structured Bitwarden import retains types 1–8 (login, secure note, card, identity,
SSH key, bank account, driver license and passport). Typed fields use protected,
source-prefixed unique custom names; unknown extension values retain JSON, and
malformed known string fields/unknown types reject the whole parse with a
content-free record number. `ImportRow.qualityCheck?` passes through
`io.importRowsToEntries`, `ImportEntry`, and `ImportEntryInput` to `import_entries`.
Rust flattens the ordinary `EntryInput` alongside optional `quality_check`;
the common batch insertion validates groups/attachments first and sets the flag
at creation. Bitwarden login enables quality evaluation, other types disable it;
absent metadata keeps the KeePass default (CSV/XML/1PIF unchanged). Browser bulk
fallback preserves the same flag. Ordinary full-field edits still preserve flags.
These are schema-based synthetic KDBX regressions, not native export validation.
Common name/notes/folderId and login username/password/totp values must be
strings when present and non-null. Missing/null optional values stay empty.
Login must be an object; folders/fields must be arrays with valid members.
Custom field names/values use the same string check, and present types must be
numeric 0–3. Missing legacy type remains Text; invalid metadata never becomes
an unprotected guess. Content-free errors reject the whole document before
rows return. Synthetic command/wire/KDBX tests preserve valid hidden/linked
masking and optional values; full source-format compatibility remains partial.
Linked type-3 fields resolve official login/card/identity IDs into protected
import-time snapshots through `import/bitwarden_links.rs`; Identity FullName
follows source name-part composition. Optional absent/null targets become empty
protected fields. Unknown/cross-type/non-integer IDs or malformed target values
reject the whole parse. Stale field.value never overrides the linked target.
Dynamic linkage after edits, URI matching modes, native history and attachments
remain separate migration work; the native route now preserves collections as
described above, while this legacy row parser remains unchanged in scope.

The legacy parse_bitwarden_json row command accepts at most one nonempty URI with absent/null `match`.
Explicit modes 0–5 and multiple nonempty URIs reject the entire parse with a
record-numbered compatibility error. Malformed array/object/string/mode shapes
and embedded whitespace reject as invalid rather than becoming native URL
destinations. Missing/null/empty URI collections remain valid. No partial rows
are returned or schema fields added; complete per-URI matching remains pending.

KPRPC empty allow/block regex expressions are ignored by the shared matcher,
including browser host adapters and auto-type scoring. Nonempty whitespace and
explicit wildcard patterns retain their meaning; existing compile/input limits
and malformed-regex handling are unchanged.

Native `update_entry_flags` validates the optional foreground color before
writing any matching/quality/color attribute. An invalid color leaves the raw
entry, cached snapshot, dirty flag and revision unchanged, including a later
save/reopen. Existing absent/empty/valid values and target-error order remain.

`update_entry_flags` and `update_entry_autotype` refresh the entry's
`Times.last_modification` with `Times::now()` when normalized attributes change,
so an old timestamp does not obstruct a standalone edit's merge. Both use
`entries.rs::edit_entry_metadata`: mutate a database candidate, take one complete
pre-edit snapshot with EntryTrack, apply count/byte retention and publish once.
Repeated normalized values or omitted flags keep history, timestamp, dirty state,
revision, cached snapshot and existing history selections. Validation precedes
candidate mutation. Publication refusal restores the database, dirty/revision,
modified time, cached snapshot and pending external-reload offer; successful edits
invalidate that offer. Existing in-memory editing after save degradation remains
available; persistence retains its writable gate. The editor continues to use
`save_entry` for one complete pre-edit snapshot instead of attribute follow-ups.
Native fixtures cover both commands, protected fields/attachments, retention,
KDBX reopen/restore/undo and rollback. Production service tests cover exact
requests, parked owners, clean no-op replies and closed-owner refusal. Independent
KeePassLib 2.59 backup/no-op/count/byte comparisons pass; native no-op dirty/revision
preservation is an enhancement. Other editing entrances remain separate.

`update_custom_field` shares this helper through a fallible callback that compares
the complete native field map with the prior entry after detachment and linked
value refresh. Value equality includes protection, so same text with a changed
protected flag is a real edit. Explicit same-value alias detachment and repairing
stale dependent values likewise produce one complete prior version; a missing
field differs from a newly stored empty field. An equal final map discards the
candidate without changing history, time, dirty/revision, cache, selections or a
pending reload offer. Callback and publication errors retain the original state;
successful publication clears the offer. Field text retains its exact bytes,
while the existing name trimming/reserved-name validation remains. Count/byte
retention and the in-memory save-degradation policy stay shared with metadata
edits. Native custom_field_history_tests covers these paths and temporary KDBX
reopen/restore/undo; service controls cover exact text/protection, parked origins,
no-op/error replies and closed-origin refusal. Independent KeePassLib 2.59
controls cover field value/protection/empty/no-op/retention semantics; candidate
rollback, dirty/revision preservation and native links are SecPivot behavior.

Times retain KDBX second precision; same-second divergence is a separate
merge boundary, not a monotonic timestamp guarantee.

Group content edits (`rename_group`, `set_group_icon`, `update_group_meta`,
and `update_group_autotype`) likewise refresh `Times.last_modification` on
actual normalized changes, including root metadata and Auto-Type settings.
Equal values keep the group time. Auto-Type enabled omission intentionally
restores inheritance as the dialog requests; the sequence keeps its separate
omitted/empty behavior. This does not change group expansion or move timestamps.

Favorite toggles refresh the entry's second-precision modification time and
return its exact formatted time and computed total size in the Favorite
MutationDelta (`modified: String`, `size: u64`). The renderer patches favorite,
modified and size together, preserving immutable untouched tree nodes. The demo
fallback refreshes its local entry time; native size comes from the backend.
The existing dirty/revision and no-extra-history behavior stays intact.

Group tags in native merge use the pinned crate's actual Group Created/Updated
log events. keepass 0.13.22 omits tags in both branches; source-only group tags
are cleared only in the temporary source clone to avoid its immediate equal-time
check on incompletely copied new groups. After successful merge, surviving source
winners receive their original remote tags, including an empty set. Existing
same-time divergence remains an error; local winners, deletion and recycle-bin
exclusion keep their existing decisions. No vendored bytes are changed.

OTP encoding and rejection: codes follow RFC 6238/4226 published vectors, otpauth parameters honour algorithm/digits/period with documented defaults when absent, and a present-but-unparsable parameter errors instead of silently falling back. Digits are bounded to 1..=9 because a 10-digit modulus exceeds the 31-bit dynamic truncation value and zero digits would emit an empty code — both are rejected rather than miscomputed (KeePass's KeeOtp does not guard this), which is the deliberate difference from the official client. Steam keeps five characters from its own alphabet and a 26-character Steam alphabet.\n\nKeyfile discovery scope: `keyfile_search::search` is supported on Windows, Linux, and macOS desktop, and returns `supported: false` on Android, iOS, and other targets before touching a root list. Windows enumerates eligible OS drives; Linux reads a bounded `/proc/self/mountinfo` and selects `/` plus local whole-volume roots while honoring removable detection (unknown removable state fails closed unless removable roots are enabled); macOS selects `/` and, when enabled, direct directories under `/Volumes`. All platforms cap roots/entries/results, list only regular `.key`/`.keyx` root entries without following symlinks or recursing, and report caps or unreadable discovery metadata as `incomplete`. Real Linux/macOS mounts remain device/workstation acceptance evidence.\n\nNewer KDBX features: `CapturedOpenFile::new` parses only the fixed 12-byte version header and flags a KDB4 minor above 1 as newer (older major versions never warn, matching KeePass's critical-version comparison); the confirmation gate then runs before admission. Preservation retains unknown KDBX XML element subtrees through the vendored parser and injects them into KDBX and PlainXml output; see `docs/UNKNOWN-KDBX-XML-PRESERVATION.md`. Database merge carries the winning group/current-entry sidecar and each retained history version's sidecar; SecPivot history restore and recycle-bin reconstruction copy them through `copy_preserved_xml_from`. Unknown attributes on modeled elements and descendants inside modeled KDBX3 inline `Binary` wrappers remain outside the retained contract because KDBX4 has no inline wrapper. Independent parser, save/reopen and official-library evidence remains delegated to the sole verifier.\n\nLastPass source fidelity: secure notes keep every NoteType-specific field and the untouched source note text in protected `LastPass Source Note` fields, the raw columns+cells survive in `LastPass Source Row`, and `groupParts` splits the source `group` on backslashes while dropping empty segments. Legacy Chrome-export XML entities are decoded only when `lastPassXmlEntities` is on and only with one ordered pass of `&lt;`→`<`, `&gt;`→`>` and `&amp;`→`&`, so `&amp;lt;` stays `&lt;` and unrelated forms such as `&quot;`, `&#60;` and `&LT;` remain literal; the parsed input array is never mutated (tests/csv.test.mjs asserts raw equals the prior value).\n\nBitwarden source history and attachments are settled: a nonempty `passwordHistory` becomes a uniquely named protected `Bitwarden Password History` custom field (order, duplicates, empty passwords and optional dates preserved; no invented native versions), while attachment bytes are deliberately not imported because the JSON export carries only metadata and download URLs — the metadata and every unknown extension still survive inside the protected `Bitwarden Source Item` JSON, and creation/revision dates become the entry times. Bitwarden nonempty `passwordHistory` arrays are archived as a uniquely named,
protected `Bitwarden Password History` custom field. The source JSON preserves
order, duplicates, empty passwords, optional/null string dates and extra keys;
it does not invent complete native entry versions. Every record requires a
string password; invalid containers/records/date types reject the document
with the existing content-free indexed error. Missing/null/empty history adds
no field. Generic import custom-field IPC and native KDBX protection carry it.

The pinned keepass 0.13.22 package is locally patched for attachment ownership
and dense KDBX4 header references (see `src-tauri/vendor/KEEPASS_PATCH.md`).
Native merge prepares a shared attachment namespace in temporary database
clones before comparing entries or merging histories. Identity includes exact
bytes and the protection flag; SHA-256 only indexes equality candidates.
Created/Updated entry events select current binary references, then reverse
ownership is rebuilt after losing versions join history. Detached local recycle
bin entries restore every current/historical payload from the immutable local
input, with complete version-layout validation before copying maps. Missing
payloads reject the merge without publishing a partial database. The patched
Database methods are prepare_attachment_merge, complete_attachment_merge,
copy_entry_attachment_versions_from and rebuild_attachment_references.
Preparation rejects existing history/merge leases and leases all destination
binaries until actual winner ownership is installed. Entry removal respects
those leases and visits each binary ID once when multiple filenames share it.
The first-party merge wrapper owns both matched-entry histories for all current
modification times. Local-winner source snapshots and history-only unions
deduplicate by original optional timestamp plus content, including creation/expiration and canonical
binary references; distinct same-time versions remain restorable. Timestamp
buckets limit comparisons to candidate duplicates. Repeated unions preserve
version count, and descending time order keeps newest-first history indices.
Patched History::from_entries builds the sorted list once and strips nested
history trees instead of repeatedly moving the growing list with add_entry.
Current-content divergence at an identical timestamp still rejects the merge;
this is not a complete cross-client merge compatibility guarantee.
LocationChanged and PreviousParentGroup follow the selected move independently
of LastModificationTime, even when both copies already have the same parent.
Current/previous parents do not identify content versions or history duplicates.
Cycle-safe group staging restores source previous-parent provenance after the
final move. An opaque previous-parent UUID may refer to a removed group; the
resolved previous_parent() helper returning None does not imply the UUID is lost.
Different-parent moves with missing location times retain destination provenance
and warn; they never stamp an unapplied source move onto the destination.
Creation and expiration date/enabled are part of first-party version content. Older current
versions are captured in either merge direction, including expiration-only
changes. Actual Entry/Group Created/Updated outcomes copy the source winner's
creation, last modification, last access, expiry/enabled and usage count exactly,
including missing optional values. assign_content_times preserves the independently
merged LocationChanged; PreviousParentGroup remains owned by the relocation pass.
The source usage count replaces the older count rather than taking their maximum.
Bidirectional native/KDBX reopen/resync tests cover ordinary values, absent metadata,
opposing content/move winners, source-only creation and newer deletion controls.
Official KeePassLib 2.59 independently confirms populated metadata/move semantics;
missing-value behavior and full-client interoperability remain separate boundaries.
Equal-current-time creation/expiration conflict candidates are captured before winner
timestamps change; surviving divergent entries and groups (including the root) reject after native deletion
decisions and before database publication or any persistence. Deleted objects
are never re-created by this metadata completion step.
Group comparison includes optional creation, expiry date and enabled status;
access/usage and independent moves do not conflict. Bin contents remain excluded.
Native bidirectional/root/child controls, saved/reopened KDBX and the actual remote
merge worker verify refusal retains uploaded bytes, mirror, dirty state and revisions.
KeePassLib 2.59 confirms group content identity but assigns source properties at
equal times; SecPivot's refusal is its existing enhancement, not official behavior.

Tracked edits lease old binaries until the pre-edit snapshot is appended;
deletion affects only the addressed entry version. History count/size trimming,
single-version deletion and clear-all reindex references and reclaim only
affected orphans. Loading reconstructs all reverse references without sweeping
unreferenced header payloads. Serialization maps every current/history Binary
Ref to the exact header order and rejects missing data before publication.
The three history helpers now accept `EntryMut`, enabling ownership reindexing;
the normal IPC contract is unchanged. `restore_entry_version` replaces the whole
attachment set as well as fields/attributes. It resolves binary Values before
mutation, preserving protection flags, and records the pre-restore attachment
set for undo; normal history retention still applies. No binary bytes enter the
history DTO. External attachment imports now use the same EntryTrack snapshot,
last-modified update and count/size retention path as ordinary attachment edits.
The session-bound temp reader and IPC schema are unchanged.

History restore also assigns the snapshot's ordinary Times metadata while retaining
the current LocationChanged and parent provenance. It then records one fresh
modification/access timestamp and increments a known usage count with saturation;
missing creation/expiry/usage values stay absent. The original current Times remain
in the pre-restore undo snapshot. This mirrors official RestoreFromBackup followed
by the GUI's Touch(true,false) for ordinary populated values; absent/saturated count
handling is first-party preservation. Creation-only current differences retain the
losing version; identical-current-time creation divergence follows SecPivot's
explicit conflict refusal, rather than official source assignment at equality.
History creation differences, including missing vs concrete dates, identify versions;
access/usage/move bookkeeping still does not. Native bidirectional/reopened/resync,
refusal/unchanged-input and restore/undo controls plus an official library oracle
cover this boundary. History metadata display and actual GUI/client behavior remain
separate work.

Native history retention uses nonnegative count/size limits exactly: zero
retains no snapshots, and negative values are unlimited. An absent count keeps
the KeePass default of ten; an absent size uses KeePass's 6 MiB byte budget.
The size budget may remove even the newest snapshot when it cannot fit. Cleanup runs on the
existing tracked mutation paths, reindexing attachment owners after trimming;
setting metadata alone does not eagerly purge all entries. Restore undo is
therefore conditional on the configured budget.

Main-window `flash(message, kind = "success")` forwards the existing TipKind.
IO/group/favicon/editor notification seams accept `(message, kind?: TipKind)`;
explicit failure branches pass `"error"`, while normal completion retains the
success default. Kinds are assigned at the branch, never inferred from translated
text. The existing TipsHost danger palette renders errors; view/busy guards and
backend result contracts remain unchanged.

Favorite import metadata is optional on `ImportRow`, `io.ImportEntry`, and
`ImportEntryInput`; the mapper and bulk IPC preserve it. Bitwarden accepts only
boolean `favorite` when present. The native batch validates every group/payload
before setting the existing `SecPivot.Favorite=true` field at creation; false/
absent keep the non-favorite default. Browser creation mirrors it. Ordinary
entry edits have no favorite input and preserve the current flag.
CSV recognizes an explicit Favorite header, including reordered columns. It
accepts case-insensitive true/false and numeric 1/0, with an empty cell meaning
unspecified; invalid cells fail the whole conversion with localized content-free
feedback. Legacy positional rows have no inferred favorite field. Own CSV
exports retain their header and true/false output; XML/1PIF behavior is unchanged.

## Config contract

Malformed config recovery reports only serde_json's category, line and column,
plus the existing backup/default-start status. Do not format the full parser
error: type errors can embed credential-field input values. Recovery retains
the corrupt file and loads defaults; valid input and masked IPC are unchanged.
The native regression requires isolated child fixtures to execute with logging
off and on: both keep stderr silent; enabled cases inspect the actual local log
for typed diagnostics and omitted input values. Disabled cases create no Logs
directory. The immutable module probe remains historical evidence of the earlier
stderr contract, not proof of the current optional local logging behavior.

`config.rs` persists `conf/config.json` under the data root resolved by `config::resolve_data_dir`: portable mode (a `portable.flag` marker or a legacy `conf/config.json` beside the executable) keeps everything next to the executable so the folder travels as one unit; otherwise the per-user app-data dir is used (installed builds must not write into `Program Files`). The `app_info` command exposes `{ portable, configPath, dataDir }` to the About panel. The Rust `AppConfig` serde shape mirrors the frontend `AppSettings` (`src/lib/types/settings.ts`):

| Rust field       | TypeScript                     | Notes                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| ---------------- | ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `general`        | `GeneralSettings`              | `language`, `theme`, `themeColors`, `customThemes[{name,colors}]` (named multi-theme presets edited in General → Appearance; names dedupe with ` N` suffixes on both sides, empty name falls back to `自定义 N`; legacy `customPresets: ThemeColors[]` migrates into named `自定义 N` themes; editing a saved theme writes only its stored copy — 应用 copies it into the live `themeColors`), `density{entryRowHeight,groupGap,groupPaddingY,groupIndent,groupRadius,showGroupIcon,showGroupChevron}` (entry row height applied via `--entry-row-height`, default 30px, clamped 24–72; group values shape the group tree), `showGroupSeparators` (subgroup separator lines, default on) and `groupSeparatorColor` (hex, empty = theme muted text), `alternatingRowColors` / `groupTreeLines` / `showFullPathInTitle` / `copyUrlsInsteadOfOpening` (KeePass display prefs, all default off: zebra rows via stable virtual-row parity, group-tree connector lines, full vault path in the window title, click-URL-copies through the sensitive copy path), `showDescriptions`, `fontSizes{base,secondary,cardTitle,cardPreview}`, `windowEffect`, `windowOpacity`, `alwaysOnTop` (default false; KeePass Interface option, applied live via the `set_always_on_top` Tauri command), `rememberLastDatabase`, `recentFilesMax` (default12, integer0–100;0 disables), `recentFiles` (trimmed/exact-deduped/capped on both sides with orphan display names removed; capacity and clear development97–99 pending verification), `windowWidth`/`windowHeight` (remembered main-window size, clamped 560–2560 / 420–1600), `panelWidths{group,detail,urlCol}` (drag-resized main panes, clamped 140–320 / 260–640 / 30–400; `urlCol` floor = header chars × 10px + 10px), `iconOnlyButtons` (toolbar buttons render without text labels), `toolbarOverflowMenu` (legacy, kept for migration; now `toolbarItems` controls per-item visibility), `toolbarItems{newEntry,save,saveAs,lock,toggleDetail,securityReport,similarPasswords,hibpCheck,importMenu,exportMenu,expiredEntries,clearHistory,dbSettings,appSettings,windowMinimize,windowMaximize,windowClose}` (each bool: `true`=show directly on toolbar/window chrome, `false`=collect into More menu or hide for window buttons; defaults `newEntry/save/lock` always `true`, desktop `saveAs/toggleDetail/securityReport/exportMenu/appSettings=true` others `false`, window buttons all `true`; on mobile `saveAs/toggleDetail/securityReport/exportMenu/appSettings=false`; old configs without `toolbarItems` derive initial values from legacy `toolbarOverflowMenu`), `toolbarOrder: ToolbarRightId[]` (ordered ids for the right toolbar group: `toggleDetail/securityReport/similarPasswords/hibpCheck/expiredEntries/clearHistory/importMenu/exportMenu/dbSettings/appSettings`; drag/Up/Down reorders, unknown ids dropped, missing ids appended; empty restores default order), `toolbarSeparators: ToolbarRightId[]` (subset of `toolbarOrder` ids after which a vertical `toolbar-divider` is rendered; filtered to current order, deduped; used by `AppToolbar` right group (legacy)), `toolbarFullOrder: ToolbarButtonId[]` (global ordered ids for all 18 toolbar buttons including `newEntry,save,saveAs,lock,.,moreMenu,windowMinimize,Maximize,Close`; drag/Up/Down reorders, unknown dropped, missing appended; empty restores default full order), `toolbarSides: Record<ToolbarButtonId,'left' | 'right'>`(per-button side assignment for full order; defaults first4 left, rest right;`moreMenu`always visible and sortable),`toolbarFullSeparators: ToolbarButtonId[]`(subset of`toolbarFullOrder`ids after which a divider is rendered within same side group),`showDetailOnSelect: boolean`(whether clicking an entry auto-shows detail panel; default`true`; `eye/eye-off`toolbar button toggles this, detail panel follows`showDetailOnSelect`+ selectionVersion), `focusSearchOnType: boolean`(type-to-search: typing a printable character that matches no app shortcut focuses the main-window search box and seeds that character; default`true`),`entryColumns[{id,visible,width}]`(array order = display order; drag header to reorder, resize divider to resize width – order and widths both persist, unknown/custom ids survive, widths clamp 30–400, title keeps`0`auto sentinel),`globalAutoTypeShortcut`(global auto-type hotkey, accelerator syntax like`Ctrl+Shift+A`, empty = disabled; passed verbatim, no clamp), `savedSearches[{name,query{text,field,regex,exclude,onlyExpired,onlyFavorites,tags,requireQualityCheck}}]`(named advanced-search queries; name trimmed, empty falls back to 未命名搜索 and duplicates get` N`suffixes on both sides; invalid`field`falls back to`all`) |
| `security`       | `SecuritySettings`             | `autoLockMinutes`, `clipboardClearSeconds`, `minimizeToTray` (default `true`; when on, closing the main window hides it to the system tray — tray "退出" is the way out; tray left-click toggles the window, menu offers Show/Lock/Quit), `lockOnMinimizeToTray` (default `false`; KeePass Security option, when on hiding to the tray emits the existing `tray-lock` event so the renderer closes every vault; UI disabled unless `minimizeToTray` is on), `clearOnLock`, `lockAfterAction`, `lockOnFocusLoss`, `defaultExpireDays` (KeePass "new entries expire after N days", default `0` = never; clamped 0–3650 on both sides, prefilled by the entry editor in create mode), `autoSaveOnClose` (KeePass AceCloseDb, default off; native close/lock/exit saves or prompts, aborting on cancellation/failure), `autoSaveAfterEdit` (KeePass Options → Advanced → Start and Exit; default off, the editor triggers the page's guarded `vault.save()` after a successful entry edit/create; a failed persist leaves the vault dirty), `repeatPasswordOnlyWhenHidden` (KeePass AceUI, default on; shared local/remote create and master-change repetition), `minimizeAfterLocking` (KeePass `MinimizeAfterLocking`, default **on**: `lockVault` minimizes the main window best-effort after sessions close), `showExpiredOnOpen` (KeePass `AceOpenDb.ShowExpiredEntries`, default **on**: gates the post-open expired-entries flash), `expirySoonDays` (KeePass `ExpirySoonDays`, default 7, clamped 0–365: entries expiring within the window join the reminder line — this is the real consumer that made `expirySoonDays` implementable), `rememberPassword` (Windows Hello credential store), `screenCaptureGuard` (default `false`; when on, the main window is excluded from screenshots/recordings via `WDA_EXCLUDEFROMCAPTURE` while a vault is open — see `security-model.md` for the `WDA_MONITOR` black-screen pitfall)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `database`       | `DatabaseDefaults`             | `kdf` (`Argon2id`/`Argon2`/`Aes`), `cipher` (`Aes256`/`ChaCha20`), `compression` (`None`/`Gzip`), `generator{length,includeUpper,includeLower,includeDigits,includeSymbols,excludeSimilar,excludeAmbiguous,customCharset?,excludeChars?,requiredChars?,pattern?}`, `generatorProfiles[]` (same generator shape plus optional `name`; names normalized unique and lengths clamped 8–128), `fileExtension` (no leading dot)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `remoteProfiles` | `RemoteProfile[]`              | Named remote configurations, each `{ name, settings }`. `settings` is a single-transport discriminated shape: S3 = `{kind:"s3",endpoint,region,bucket,accessKey,secretKey,prefix,backupCount,backupTemplate}`; WebDAV = `{kind:"webdav",endpoint,accessKey,secretKey,prefix,backupCount,backupTemplate}`. A profile never carries both transports' effective fields; WebDAV normalization clears/omits `region` and `bucket`. Windows persists `accessKey`/`secretKey` with DPAPI as `dpapi1:<base64>`. Normalization keeps at least one profile per transport, defaults both to `config_1`, converts names to safe path segments, and deduplicates only within the same transport using `_N` suffixes. Thus `s3/config_1` and `webdav/config_1` coexist. Local mirrors live at `Storage/remote/<kind>/<sanitized name>`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `activeRemote`   | `RemoteProfilePath` (`string`) | Canonical `<kind>/<name>` path used by the settings UI and remote commands, e.g. `s3/config_1` or `webdav/config_1`; invalid paths normalize to the first S3 profile.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `bridge`         | `BridgeSettings`               | `enabled` (default `false`; starts/stops the loopback server via `set_config` and at startup). No secrets are ever persisted in this section.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `rpc`            | `RpcSettings`                  | `enabled` (default `false`; starts/stops the KeePassRPC loopback server via `set_config` and at startup, mirroring `bridge`); `keepSessionAfterLock` (default `true`; during the all-tabs lock path, retains only the backend-active session's SRP keys and transfers them to the next successfully unlocked vault; closing a tab and discarded parked sessions always wipe their keys); `matchByRegistrableDomain` (default `false`; when set, the Domain-tier URL match compares registrable domains via the pinned complete static PSL (ICANN/PRIVATE/wildcard/exception) instead of strict host/subdomain, so sibling hosts under one domain — e.g. `account.aliyun.com` / `passport.aliyun.com` under `aliyun.com` — both match an entry). Startup and every `set_config` synchronize this mode through `VaultSessions` to the active session, all parked sessions and every subsequently opened session. `sessionTimeoutSecs` (default `0` = never expire) is the SRP session-key lifetime in seconds, counted from the most recent vault unlock — every unlock restarts the countdown, and a lapsed key set is wiped lazily at the next `rpc_key` lookup so Kee must re-authorize with a fresh side-channel password. Startup and every `set_config` synchronize this timeout through `VaultSessions` like the match mode. No secrets are ever persisted in this section.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |

- `get_config() -> AppConfig`: read + normalize; returns defaults on first run. Remote credentials arrive **masked** (`accessKey`/`secretKey` blanked); presence is queryable via `remote_secret_present` without revealing values.
- `set_config(config: AppConfig) -> AppConfig`: normalize + atomic save; returns the normalized value **masked** (never a read-back oracle). Empty incoming credentials mean "keep the stored ones" (placeholder-keep merge by `<kind>/<name>` path); clearing happens by deleting the profile. Renaming a profile orphans its stored credentials (new identity) and the UI asks for re-entry.
- `remote_secret_present(profile: String) -> { accessKey: bool, secretKey: bool }`: presence flags for the placeholder UI.

Frontend normalization lives in `services/settings.ts::normalizeSettings`; the backend must apply the same range/default rules so the round-trip is idempotent. New settings fields require both sides plus tests.

> **Pitfall — serde silently drops unknown fields.** The Rust `AppConfig` structs have no `deny_unknown_fields`, so a frontend field missing from the Rust serde shape is quietly discarded on `set_config`, written to disk, and returned as absent — the UI keeps it in memory via the fallback, but it **resets on the next launch**. Symptom: "my settings don't stick after restart", especially per-sub-item values while a parent toggle (e.g. `toolbarItems`) persists. Every new settings field must be mirrored in: TypeScript type + defaults + `normalizeSettings` (frontend), Rust serde struct + `Default` + `normalize_config` clamp (backend), and this table. The regression test `density_survives_deserialize_write_reload` guards the round-trip.

> **Pitfall — the read side: missing fields must not crash load.** Deserialization is strict by default: a required field absent from an existing `config.json` (old version, manual edit) makes `ConfigStore::load` fail, which propagates from the setup hook and **panics the app on startup**. Settings structs therefore use container-level `#[serde(default)]` (every struct also impls `Default`), while `AppConfig` applies `#[serde(default)]` per field. When adding a field, keep the matching `Default` impl current and add a load test. Guarded by `old_config_without_density_loads_with_defaults` and `empty_config_object_loads_with_defaults`.

`ThemeColors` mirrors the frontend `ThemeColors` key-for-key and now includes `linkColor` (defaults: dark `#1e90ff`, light `#0066cc`; accent defaults dark `#8bc34a`/light `#689f38`, selection dark `#808080`/light `#757575`; normalized via `valid_hex`, missing keys fall back to the dark preset). A new theme color must be added on both sides (frontend `types/theme.ts` + `utils/theme.ts` map + `app.css` root default + settings picker in `GeneralSettingsPanel.svelte`, Rust `ThemeColors` struct + `dark()`/`light()` + `normalize_colors`) and covered by a round-trip test like `link_color_survives_deserialize_write_reload_and_old_configs_default`.

## Vault IPC contract

The vault session is held in backend managed state and returned to the frontend as serialized `VaultState`.

### Shared types (Rust serde ↔ `src/lib/types/vault.ts`)

| Type         | Fields                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `VaultEntry` | `uuid`, `groupUuid`, `title`, `username`, `password?` (browser demo only, never in the Tauri runtime), `hasPassword: bool` (non-empty password flag; drives the masked entry-list placeholder and in-place click-to-reveal), `url`, `notes`, `totp?`, `icon?`, `created?`, `modified?`, `tags?`, `overrideUrl?` (KeePass `OverrideURL`, matching-only), `foregroundColor?` (`#RRGGBB` KeePass `ForegroundColor`), `favorite: bool`, `qualityCheck: bool`, `customData: CustomDataEntry[]`, `customFields: CustomField[]`, `attachments: AttachmentInfo[]` |

KeePass's `OverrideURL` field is honored for matching only: `helpers::entry_primary_url` returns `OverrideURL` when set (non-empty) and falls back to `URL`; it feeds `entry_match_urls` (bridge/RPC/auto-type URL lists and title scoring) and the host-tier match in `kprpc_matches_url`. The DTO `url` field, the `{URL}` auto-type placeholder, CSV export, and all write paths still use the literal `URL` field — OverrideURL is a read-side matching override, never surfaced as the display URL. It is editable via `update_entry_flags` (empty string clears it, trimmed on write); `VaultEntry.overrideUrl` exposes the current value for the editor, and `VaultEntry.qualityCheck`/`foregroundColor` are likewise writable through `update_entry_flags`.

KeePass per-entry `QualityCheck` is exposed as `qualityCheck` (KDBX default `true`) and is writable through `update_entry_flags`; ordinary field edits preserve it. An entry with `qualityCheck == false` is excluded from the security report's `empty` and `weak` findings (KeePass opts the entry out of password-quality evaluation) while still counting toward `total` and still participating in `duplicates` (password reuse is a separate concern). Entries created by SecPivot keep the crate default of `true` unless the editor or explicit import quality metadata changes it.

KDBX `CustomData` maps at all three levels (entry, group, database-meta) are projected into read-only-value `CustomDataEntry[]` (`{ key, value?, binary?, modified? }`, sorted by key; string values are plaintext, binary values base64) on `VaultEntry.customData`, `VaultGroup.customData`, and `VaultState.metaCustomData`. Ordinary field/group edits preserve this plugin metadata; `write_fields`/`apply_patch_fields`/`sync_custom_fields` never replace `custom_data`. The206 group-property contract additionally permits explicit selected-key deletion through `customDataRemove`; it preserves all unselected raw items, and its acceptance is queued. Existing unchanged-edit fidelity is covered by `custom_data_round_trips_through_edit_and_save` and `foreign_attributes_survive_edits_and_flags_round_trip`, which seed entry/group CustomData plus foreign OverrideURL/colors/quality/group metadata and assert save/reopen preservation (no real second KeePass client runs in CI).

The database meta name and description (`DatabaseName`/`DatabaseDescription`) are exposed on `VaultState.databaseName?`/`databaseDescription?` (KDBX `None` reads as absent) and are editable via `update_db_meta` — each arg is a tri-state: present string (including empty) sets the KDBX meta field, omitted leaves it untouched; an empty string clears the field. Both setters also refresh the corresponding `..._changed` KDBX meta timestamp. Like entry edits, this marks the vault dirty and bumps the revision, so the frontend must refresh `VaultState` afterwards (the command returns it).
| `VaultGroup` | `uuid`, `parentUuid` (null for root), `name`, `icon?`, `enableSearching: bool` (effective nearest-explicit search setting; only raw null inherits, root default true; active list searches, auto-type matching and `{REF:...}` use it; browsing still shows entries), `searchingSetting: bool | null` (original KDBX flag; always present in native JSON, optional only for legacy demo compatibility; `update_group_meta` accepts an explicit boolean or preserves the setting on omission; unchanged dialog toggle is omitted), `notes?`, `tags?` (comma-separated; writable via `update_group_meta`), `isExpanded: bool`, `customData: CustomDataEntry[]`, `children: VaultGroup[]`, `entries: VaultEntry[]` |
| `VaultState` | `path`, `fileName`, `root: VaultGroup`, `dirty: bool`, `readOnly: bool` (true after 3 consecutive save failures; the write path refuses until a successful save/save-as resets it), `modifiedAt`, `revision: u64` (monotonic session edit revision), `customIcons?` (authoritative `Record<uuid, dataUrl>` on open/create/full refresh; omitted on mutation results), `databaseName?`, `databaseDescription?`, `entryTemplatesGroup?` (KDBX `Meta.EntryTemplatesGroup` uuid; the group whose direct entries prefill new entries via the editor's template selector), `metaCustomData: CustomDataEntry[]` |
| `VaultOpenResult` | `sessionId: String`, `state: VaultState` — returned by the four open/create commands; the renderer keeps `sessionId` so later commands can address that session (tabs) |
| `SessionInfo` | `sessionId: String`, `fileName: String`, `path: String`, `dirty: bool` — one open session for the tab bar (active first, then parked in park order) |
| `AttachmentPreview` | `kind: "text"|"image"|"binary"`, `data: String` (utf8 text or `data:` image URL), `size: usize`, `truncated: bool` (2 MiB preview cap) — in-memory attachment preview, never written to disk |
| `TempAttachmentRef` | `token: String`, `path: String`, `name: String`, `sessionId: String` — attachment extracted to `<system temp>/secpivot-attachments/<random token>/`; `sessionId` binds import-back to the originating vault and `token` removes the file via `cleanup_attachment_temp` |
| `DatabaseSettings` | `kdf: "Aes"|"Argon2"|"Argon2id"`, `kdfParameters: KdfParameters`, `cipher: "Aes256"|"Twofish"|"ChaCha20"`, `compression: "None"|"Gzip"`, `historyMaxItems: number|null`, `historyMaxSize: number|null`, `recycleBinEnabled: bool`, `entryTemplatesGroup: string|null` — read-only view of the open database's storage settings |
| `DatabaseSettingsPatch` | Partial write: `kdf?: "Aes"|"Argon2"|"Argon2id"`, `kdfParameters?: KdfParameters`, `cipher?: "Aes256"|"ChaCha20"`, `compression?: "None"|"Gzip"` (present values re-encrypt), `historyMaxItems?: number|null`, `historyMaxSize?: number|null`, `recycleBinEnabled?: boolean|null`, `entryTemplatesGroup?: string|null` (invalid UUID rejected) — omitted fields are kept, explicit `null` resets to KeePass defaults. `Twofish` is read-compatible through `DatabaseSettings` but is not a writable patch value. |
| `SecurityReport` | `total: number`, `empty: string[]`, `weak: WeakEntry[]`, `duplicates: DuplicatePasswords[]` (server-side analysis; no passwords leave the session) |
| `MutationDelta` | Tagged union: `{ kind: "favorite", revision, uuid, favorite, modified: String, size: u64 }` or `{ kind: "groupsExpanded", revision, groups: Record<uuid, boolean> }`. Returned by small mutations instead of a rebuilt tree; the renderer applies it to its cached `VaultState` |
| `HistoryVersion` | `index`, `selectionToken`, `times: HistoryTimes`, `currentTimes: HistoryTimes`, `modified?`, `title`, `username`, `url`, `notes`, `expires?`, `hasTotp`, `hasWebsiteRules`, `icon?`, `customIcon?`, `tags?`, `color?`, `favorite`, `qualityCheck`, `customData: CustomDataEntry[]`, `customFields: CustomField[]`, `attachments: AttachmentInfo[]`, `diff: HistoryDiff` (token-bound indexes into the entry's history, newest first; both time projections are captured in the same native read) |
| `HistoryDiff` / `HistoryItemChange` | Backend-computed per-field difference between one snapshot and the entry's current state (`entries.rs::history_diff`): booleans `created`, `title`, `username`, `password`, `url`, `notes`, `expires`, `hasTotp`, `icon`, `color`, `tags`, `favorite`, `qualityCheck`, `websiteRules`, `linkedFields` plus item lists `customFields`/`customData`/`attachments` of `{ name, change: "added"\|"removed"\|"modified" }`. Creation and raw expiry/enabled flags retain optional identity; bookkeeping is excluded. Computed backend-side so password/protected custom values take part without serialization. Managed website/link policies have dedicated booleans and remain excluded from custom-field lists with KPRPC JSON |
| `EntryStorage` | `fields`, `attachments`, `history`, `total` (byte sizes; `total = fields + attachments + history`) |

`WeakEntry` = `{ uuid, bits }`; `DuplicatePasswords` = `{ count, uuids }`; `SimilarPasswordGroup` = `{ entries: SimilarEntry[] }` where `SimilarEntry` = `{ uuid, title, username }` — similar-password clusters (at most two edits apart), passwords never included.

**Multi-session registry (tabs):** `src-tauri/src/vault/sessions.rs::VaultSessions` (managed state) parks every non-active session under a stable generated `sessionId` (`s1`, `s2`, …); the backend-active session always lives in the app's `Mutex<VaultSession>`. Opening/creating a vault parks the previous active session under its existing id and activates the new one, so several databases stay decrypted in memory at once. Every renderer-originated session command captures and sends `sessionId`; command wrappers route through `VaultSessions::with_session_mut` instead of assuming the backend-active slot (omission remains a compatibility fallback only). The frontend keeps a `VaultState`/custom-icon cache per session, rejects lower-revision late snapshots and every response from before a whole-session replacement (remote download epoch), and publishes results only while that id is still visible. Service methods return that actually committed cache state when a late raw response is rejected, and tab-list refresh retains a renderer active id only while the backend still lists it. Composite operations explicitly reuse their starting id, extracted attachment tokens are owner-bound in the backend store (not merely trusted from the renderer), TOTP cache keys include the session id, and session-scoped dialogs, menus, mobile drawers, selections, loaded secrets, status notices, and sensitive export choices are cleared on a tab change. The group tree is keyed by the session that owns the published `VaultState`, not merely the earlier active-id notification, so identical copied databases cannot reuse expansion, rename, or context-menu component state. Page-level long operations additionally capture a visible-session epoch: returning A after A→B starts a new epoch, so the first A view cannot reopen reports or clear `busy`/form-saving flags belonging to the new A view; latest-operation tokens also prevent older same-view completions from clearing a newer activity. Delayed expiry notices use the same epoch and are deduplicated by `sessionId:path`, preventing a previous tab from flashing after a switch while still allowing the browser demo's fixed `browser` id to open another path. The entry editor awaits the parent's complete create/edit/autotype/flags promise, blocks cancel/re-submit until it settles, and the parent applies close/selection/toast results only to the captured visible epoch. Native file dialogs capture that epoch before opening: import actions discard stale picker/read/parser results before any database write, and save-as discards a stale chosen path before `save_vault_as`; once an import starts, every group-creation iteration and the final batch insert explicitly reuse the original session id. `set_active_session` is idempotent and each complete frontend switch attempt (including an uncached tab's snapshot validation) is synchronously enqueued before any wait; validation failure therefore cannot leave the renderer restored to one tab while a previously queued backend swap later activates another, and rapid A→B→A requests finish in click order. Every renderer topology operation (`open`/`create`, remote open/create, close/close-tab/close-all, and tab switch) shares that same queue, so its backend registry mutation and matching frontend publish finish atomically in invocation order. Bridge/RPC/global-hotkey access remains intentionally limited to the backend-active session. Long prepare/persist/complete commands (`save_vault`, `save_vault_as`, `change_master_key`, `download_favicons`) carry the originating id through every phase; favicon progress and Auto-Type picker events also carry the owner id and are ignored by other tabs. `close_all_vaults` closes every session (the lock path), closing active promotes the last parked session, and the screen-capture guard stays on while any session remains open. Frontend behavior tests cover switch/topology ordering, invalid-active fallback, visible-epoch invalidation, failure and stale-state rejection, while the backend regression duplicates one KDBX so both tabs have identical entry UUIDs and proves an addressed mutation changes only the named session.

`CustomField` (in `VaultEntry`/`HistoryVersion`/`EntryInput`) = `{ name, value, protected: bool }`. In the Tauri runtime a protected field's snapshot `value` is **always empty** — the real value never leaves the session and is resolved on demand via `get_custom_field_value` (reveal, copy, and editor prefill); the `protected` flag itself is always serialized. Writes go through `update_custom_field` (one value at a time, protected flag carried by the caller so an inline edit never downgrades a protected field). Unprotected fields carry their value in the snapshot as before. The browser demo fallback keeps protected values inline for its local simulation only.

`EntryPatch` (batch edit payload) = optional `title`, `username`, `password`, `url`, `notes`, `totp` (empty string clears the seed), `expires` (empty string clears the expiry), `icon`, `customIcon` (existing catalog UUID, mutually exclusive with `icon`/`clearIcon`, preserving each raw fallback), `color` (empty string clears the tag), `tags` (empty string clears the tags) plus boolean `clearExpires` / `clearIcon` / `clearColor`. An absent field leaves every target entry untouched — passwords are never fetched or re-sent for unchanged fields. camelCase both sides (`clearExpires` ↔ `clear_expires`). `write_fields`/`apply_patch_fields` only touch `BackgroundColor` (the `color` tag) — the KDBX `ForegroundColor` attribute is preserved by field edits and managed separately via `update_entry_flags`, so entries created in another KeePass client keep their foreground color unless the user changes it.

`EntryInput` (`add_entry`/`update_entry` payload) = full-field rewrite via a `VaultState` snapshot; icon is a tri-state: `icon` a number → set that built-in index; `icon: null` → reset to the KeePass default icon; `icon` omitted → **keep the entry's current icon** so custom favicon icons survive content-only edits. `tags` is a tri-state string like `color`: present string → parse comma-separated tags (trimmed, empties dropped); empty string → clear all tags; `tags` omitted → **keep the entry's current tags** so non-tag edits never disturb them. (The editor tracks an `iconTouched` flag: untouched icons are never sent, and custom-favicon entries show the web icon as the first option in the icon picker.)

Tags on `VaultEntry` are exposed as a single comma-separated string (`tags: string | null`, matching KeePass's `Entry.tags` storage in the `keepass` crate); the entry-list search in `+page.svelte` matches `[title, username, url, notes, tags]`.

The root group is the virtual top-level (uuid `"root"`); it is not persisted as a KeePass group — its `children` map to top-level groups and its `entries` map to the DB root group entries.

### Commands

| Command                            | Args                                                                                               | Result                           | Notes                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ---------------------------------- | -------------------------------------------------------------------------------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `open_vault`                       | `path: String, password: VaultPassword (JSON string), keyfile: Option<String>`                     | `VaultOpenResult`                | Opens KDBX with password and/or keyfile key; parks the previous active session. Non-KeePass files fail fast with a header-probe message (KDBX/KDB/unknown + size) so the user sees "not a KeePass database" instead of a generic parse error; KDB (1.x) files are detected but not openable; key errors report "wrong password/keyfile", parse errors append an XML-recovery hint ("export XML in KeePass and import")                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `create_vault`                     | `path, password: VaultPassword (JSON string), kdf, cipher, compression, keyfile: Option<String>`   | `VaultOpenResult`                | Creates empty vault and saves; keyfile attaches as a second factor                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `close_vault`                      | `sessionId: Option<String>`                                                                        | `()`                             | Closes the addressed session (default active); zeroizes password/keyfile plus bridge/RPC session keys; promotes the last parked session when the active one closes. RPC key retention applies only to `close_all_vaults` lock, never ordinary tab close                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `close_all_vaults`                 | –                                                                                                  | `()`                             | Closes every open session (active + parked) and zeroizes secrets; used by the toolbar lock, idle auto-lock and lock-after-action; the frontend keeps `remembered` so the lock screen can offer a quick reopen                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `update_group_meta`                | `uuid, notes: Option<String>, tags: Option<String>, enableSearching: Option<bool>`                 | `VaultState`                     | `notes`/`tags` absent = keep, empty string = clear, non-empty = set (trimmed / comma-split); `enableSearching` absent = keep, present = set; root group (`"root"`) accepted                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `preview_attachment`               | `uuid, name: String`                                                                               | `AttachmentPreview`              | In-memory preview: text attachments become utf8, raster images become `data:` URLs, everything else reports as binary; payloads capped at 2 MiB (truncated flag), full size reported; nothing is written to disk                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `open_attachment_temp`             | `uuid, name: String`                                                                               | `TempAttachmentRef`              | Writes the attachment into a random, registered directory under the system temp and returns its path + token; the frontend confirms explicitly before opening it in the system viewer                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `cleanup_attachment_temp`          | `token: String`                                                                                    | `()`                             | Removes the token's temporary directory (idempotent for unknown tokens); `close_all_vaults` also discards every registered temp file on lock                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `import_attachment_from_temp`      | `uuid, name, token: String`                                                                        | `VaultState`                     | Replaces the entry attachment's bytes with the registered temp file's content (64 MiB cap), records the pre-edit snapshot with the normal history limits, updates last modification and discards the temp file — only files created by `open_attachment_temp` can be imported, never an arbitrary path                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `add_attachments`                  | `uuid: String, attachments: AttachmentInput[]`                                                     | `VaultState`                     | Adds (or replaces by name) new attachment payloads to an entry without rewriting its fields (detail-pane drag-and-drop flow). All payloads are decoded up-front so bad base64 aborts the whole mutation; existing attachments not named by a payload are kept untouched; a history snapshot is recorded like `update_entry` and the vault is left dirty                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `get_vault_state`                  | `sessionId: Option<String>`                                                                        | `Option<VaultState>`             | null when no session; the active session's own id resolves to the active session (the frontend always addresses the current tab by id); errors on an unknown sessionId                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `set_active_session`               | `sessionId: String`                                                                                | `VaultState`                     | Switches the active slot to the parked session with that id (parking the previous active); returns the newly active state; errors on unknown/active ids                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `list_sessions`                    | –                                                                                                  | `Vec<SessionInfo>`               | All open sessions for the tab bar: active first, then parked in park order, with server-side dirty flags                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `get_database_settings`            | `sessionId?: String`                                                                               | `Option<DatabaseSettings>`       | null when no session; reads exact KDF costs/cipher/compression from `Database.config` and history/recycle flags from `Meta`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `update_database_settings`         | `sessionId?: String, patch: DatabaseSettingsPatch`                                                 | `VaultState`                     | Partial write of history caps / recycle-bin flag / templates-group UUID (`null` resets). Metadata-only patches stay as cheap in-lock mutations. Present KDF parameters/algorithm, cipher or compression applies the whole patch to a clone, then performs KDF/serialization/local-or-remote persistence on the blocking pool before completing against the captured session id, so validation/persistence failure cannot partially change live metadata and tab switches cannot redirect completion. If a newer edit lands during the rewrite, completion copies only the requested persisted settings onto the live database and keeps the newer edit dirty for the next save; otherwise it adopts the persisted snapshot as clean. Empty patches are no-ops. Existing Twofish databases remain readable and retain Twofish when storage settings are omitted; an explicit cipher rewrite accepts only AES-256 or ChaCha20.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `save_vault`                       | `sessionId?: String, force: bool`                                                                  | `VaultState`                     | Persists the addressed session DB and resets its dirty flag; the stable id binds prepare/completion across a concurrent tab switch. For remote vaults the backend first re-reads the remote object and compares its SHA-256 to the hash captured at open/last save — a mismatch refuses the write with a `REMOTE_CHANGED`-prefixed error (remote/local sizes included) so the UI can offer 覆盖远程/下载远程/保留本地; `force: true` skips the conflict check (explicit overwrite); conflicts never count toward the read-only save-failure counter                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `change_master_key`                | `sessionId?: String, password: String, keyfile: Option<String>, expiryToken?: String`              | `VaultState`                     | Re-encrypts and persists the addressed session with the new password/keyfile, then adopts those credentials in memory. The stable id binds prepare/completion across a concurrent tab switch; credentials not adopted on an error path are explicitly zeroized                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `upload_vault_to_remote`           | `sessionId?: String, profile: String, key: String, mode: String, overwrite: bool`                  | `VaultState`                     | Upload the addressed open database to the resolved remote profile and adopt that target in the same session, so later saves go to the transport. `mode` is `"memory"` (remote only) or `"local"` (remote plus local mirror); a transport is built only from `ConfigStore` credentials (the renderer sends only the canonical profile path and flushes settings first). Before any write, a missing `overwrite` answer probes the object with `RemoteStorage::exists` (S3/WebDAV use HEAD; unresolved transport errors remain errors) and refuses with the `REMOTE_EXISTS\n<key>` sentinel so the dialog can require explicit replacement. The prepare/persist/complete phases never hold the session mutex across transport I/O; the completion keeps edits landed during the upload dirty, advances the revision, and records the persisted hash as the new conflict base. The change journal is checked before preparation and reset on adoption, mirroring save-as.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `refresh_remote_vault`             | `sessionId?: String`                                                                               | `VaultState`                     | Captures the addressed remote session, downloads/decrypts/mirrors on the blocking pool without holding the session lock, then replaces that same session and advances its sync base hash. It intentionally discards edits present at prepare time after the user's confirmation, but rejects completion if a newer edit lands while the download runs; tab switches cannot redirect completion                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `merge_remote_vault`               | `sessionId?: String`                                                                               | `VaultState`                     | Captures the addressed session, then downloads, merges and uploads on the blocking pool without holding the session lock. Merge uses entry/group UUID + last-modified (`merge_databases`, recycle-bin excluded, histories unioned both ways — the losing side's current state is pushed into history) and the downloaded bytes as conflict base, so a racing remote write still surfaces `REMOTE_CHANGED`. Completion returns to the originating session id and rejects adoption if a newer local edit landed while I/O ran (the uploaded snapshot remains remote and the local edit stays dirty for the next sync). Same-timestamp divergence errors with 「同一时间戳」; non-`REMOTE_CHANGED` persistence failures count toward read-only degradation                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `save_vault_as`                    | `sessionId?: String, path: String`                                                                 | `VaultState`                     | Save As for the addressed session: persists the DB (same master key) to a new local path, then switches that session target to it (later saves go there); a remote session becomes local — S3 never receives post-save-as saves; failure leaves the session untouched                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `add_entry`                        | `input: EntryInput`                                                                                | `VaultState`                     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `update_entry`                     | `uuid, input: EntryInput`                                                                          | `VaultState`                     | Full-field rewrite (attachment payloads decoded up-front; bad base64 aborts before anything is written)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `update_entry_flags`               | `uuid, overrideUrl: Option<String>, qualityCheck: Option<bool>, foregroundColor: Option<String>`   | `VaultState`                     | Sets matching/quality/foreground flags without rewriting stored fields: `overrideUrl`/`foregroundColor` absent = keep, empty string = clear, non-empty = set (trimmed/`#RRGGBB`); `qualityCheck` absent = keep, present = set                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `update_entries`                   | `uuids: String[], patch: EntryPatch`                                                               | `VaultState`                     | Batch edit: applies one partial patch to every uuid in a single transaction (see `EntryPatch` below); all uuids validated first — an unknown/malformed uuid aborts the whole batch with no entry touched, history recorded, or dirty change; empty list is a no-op                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `update_custom_field`              | `uuid, name: String, value: String, protected: bool`                                               | `VaultState`                     | Single custom field write (detail inline editor): sets the KDBX protected-string flag exactly as passed, detaches an explicitly edited alias and refreshes dependent values. Effective final field/protection changes get one complete backup; no-ops keep publication and snapshot errors roll back. Unrelated fields stay untouched; trimmed reserved/standard or blank names reject                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `delete_entry`                     | `uuid`                                                                                             | `VaultState`                     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `toggle_favorite`                  | `uuid`                                                                                             | `MutationDelta`                  | Flips the pinned marker and returns `{ kind: "favorite", revision, uuid, favorite, modified: String, size: u64 }` without rebuilding/serializing the tree                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `auto_type`                        | `uuid, sessionId?, sequence?, requestId?`                                                          | `()`                             | Prepares saved/manual or token-bound selected sequence in the native session, minimizes, and synchronously returns replay errors                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `autotype_pick`                    | `uuid, sessionId, requestId`                                                                       | `()`                             | Consumes and revalidates native matching request, minimizes and starts replay worker                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `totp_code`                        | `uuid`, `sessionId`                                                                                | `OtpCodeResult`                  | `{code:TotpCode,state:VaultState                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | null}`. HOTP publishes masked dirty state atomically before the service returns the code; snapshot failure restores counter/metadata. TOTP/Steam return state:null. |
| `add_group`                        | `input: GroupInput`                                                                                | `VaultState`                     | parentUuid null → root                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `rename_group`                     | `uuid, name`                                                                                       | `VaultState`                     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `set_group_expanded`               | `uuid, expanded: bool`                                                                             | `MutationDelta`                  | Persists `Group.is_expanded` to the KDBX; returns `{ kind: "groupsExpanded", revision, groups: { uuid: expanded } }` without rebuilding the tree                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `set_groups_expanded`              | `uuids: String[], expanded: bool`                                                                  | `MutationDelta`                  | Persists all requested `Group.is_expanded` flags in one transaction; every UUID is validated before the first write, an unknown UUID aborts the full batch, and an empty list is a no-op. Returns `{ kind: "groupsExpanded", revision, groups }` without rebuilding the tree. The browser fallback mirrors the same validate-first behavior                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `update_db_meta`                   | `name?: String, description?: String`                                                              | `VaultState`                     | Edits KDBX `DatabaseName`/`DatabaseDescription` (empty string clears, omitted arg leaves untouched); refreshes the `..._changed` meta timestamps; vault left dirty                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `update_entry_autotype`            | `uuid: String, input: EntryAutoTypeInput`                                                          | `VaultState`                     | Replacement of exposed entry Auto-Type settings; retains native DataTransferObfuscation (`enabled` default true, `defaultSequence?` empty clears, `associations` replaces the window list); vault left dirty                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `update_group_autotype`            | `uuid: String, input: GroupAutoTypeInput`                                                          | `VaultState`                     | Group Auto-Type update (`enabled` true/false sets, absent/null inherits; `defaultSequence` absent keeps, empty clears); root group addressable via `"root"`; vault left dirty                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `delete_group`                     | `uuid`                                                                                             | `VaultState`                     | Recycle the subtree; permanent removal records deletion times for every descendant                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `get_entry_password`               | `uuid`                                                                                             | `String`                         | On-demand password fetch; never included in `VaultState`/`VaultEntry`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `copy_entries_exchange`            | `uuids: Vec<String>, encrypt: bool`                                                                | `usize`                          | Complete selected-entry PlainXml with captured order, current/history/resources and fresh default metadata is framed as flags+gzip with optional current-user DPAPI. Native-kind/protection/nested-history extensions preserve local semantics. Same-transaction native publication/wipe ownership returns the copied count; the plaintext document never crosses IPC. Format selection and actual client interchange remain pending.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `paste_entries_exchange`           | `groupUuid: String`                                                                                | `PasteEntriesResult`             | Native entry paste admits complete official PlainXml or positively identified legacy SecPivot XML, then imports a flat selection under fresh UUIDs with current/history fields, times, binaries, icons and in-selection references. One candidate publishes `{ uuids, state }` with rollback. Destination settings/deletion intent are retained; no wrapper group or source archive is imported. Actual clipboard interoperability and legacy writer migration remain pending.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `clipboard_schedule_exchange_wipe` | `seconds: u64`                                                                                     | `()`                             | Backend safety net for the entry-exchange payload: zeroizes a temporary read of the bytes before scheduling and retains only a zeroizing SHA-256 fingerprint in the shared latest-deadline worker; empties the clipboard after `seconds` if its bytes still match, sharing the text wipe's pending slot and generation so either schedule supersedes the other. Required because the payload is a binary format the text wipe cannot see, and both variants carry plaintext field values                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `get_entry_totp`                   | `uuid`                                                                                             | `Option<String>`                 | On-demand TOTP seed fetch; `None` = no seed; never included in `VaultState`/`VaultEntry`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `get_custom_field_value`           | `uuid: String, name: String`                                                                       | `Option<String>`                 | On-demand custom-field value fetch (protected or not); `None` = field missing or a reserved standard column. Protected custom-field values never appear in `VaultState`/`VaultEntry` — reveal/copy/edit prefill resolve them here, mirroring `get_entry_password`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `get_entry_history`                | `sessionId: String, uuid: String`                                                                  | `HistoryVersion[]`               | Lists masked snapshots newest first, including selectionToken and native diff flags. History selections are valid only for the originating database lifetime and revision.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `restore_entry_version`            | `sessionId: String, uuid: String, index: usize, selectionToken: String`                            | `VaultState`                     | Validates the retained selection before restoring the complete record and attachments, preserving protection flags. Pre-restore content enters undo history subject to retention. Stale selections reject without mutation.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `delete_entry_history`             | `sessionId: String, uuid: String, index: usize, selectionToken: String`                            | `VaultState`                     | Validates the retained selection before deleting that snapshot; current state is unchanged. Stale selections reject without mutation. Out-of-range current selections report missing history.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `get_entry_storage`                | `uuid: String`                                                                                     | `EntryStorage`                   | Byte-size breakdown of everything the entry stores, in-memory sizes so protected values count like any other field: `EntryStorage = { fields, attachments, history, total }` where `total = fields + attachments + history`; `history` covers all snapshots' fields + attachment data (dangling attachment refs skipped)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `security_report`                  | –                                                                                                  | `SecurityReport`                 | Server-side scan for empty/weak/duplicate passwords; no passwords cross into the report. Entries with KeePass `QualityCheck == false` are excluded from the `empty`/`weak` findings but still counted and still checked for duplicates                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `download_favicons`                | `sessionId?: String, uuids?: String[]`                                                             | `FaviconReport`                  | KeePass "Download Favicons": for each host tries `https://<host>/favicon.ico` then `/favicon.png`, then reads the site's https page for the `<link rel="icon">` it declares (the way the built-in KeePass downloader finds most real icons), then repeats both passes over http for sites without TLS; every candidate must come back as magic-sniffed image bytes (ICO/PNG/JPEG/GIF/BMP/WebP/SVG) so a 200-with-HTML soft-404 is not stored as a trash icon. 20 s timeout per request, concurrent per host (configurable `favicon.concurrency`, default 8), a 512 KiB cap enforced while streaming (an oversized or endless body is aborted without buffering it fully; an announced `Content-Length` over the cap is rejected before the transfer) and the fetched bytes are stored as a database custom icon on the addressed session. The stable id is retained across network fetch and optional auto-save, so switching tabs cannot apply results to another database. The change marks that session dirty; only when `favicon.autoSave` is enabled (default off) is it persisted immediately, via the prepare/persist/complete split off the async worker (`save_vault` pattern) so a manual save is otherwise required; returns `{ attempted, downloaded }` (`attempted` = distinct hosts, `downloaded` = fetched+stored). Emits `favicon-progress` (`{ sessionId, done, total }`) after each host finishes, and the renderer ignores progress belonging to another tab. On Windows the requests follow the **WinINET system proxy** (Internet Settings registry, same source as KeePass/.NET — env-var-only proxies let these downloads fail where KeePass succeeds), applied to both https and the http fallback. `uuids` (multi-select context menu) restricts jobs to those entries only — icons go to them alone, never their same-host siblings; URL-less/unknown uuids are skipped. Frontend refreshes the addressed session cache and only publishes it when that tab is visible. Non-http(s) URLs are skipped |
| `cancel_favicons`                  | `sessionId?: String`                                                                               | `()`                             | Cooperative session-scoped cancel for the in-flight `download_favicons`: fires only when `sessionId` owns the current run, setting the shared `AtomicBool` flag and `Notify::notify_waiters()`, aborting queued semaphore waits and in-flight favicon fetches (`{scheme}://<host>/...` candidates, so https, http, icon and page reads all abort promptly) without waiting for the 20 s timeout; a cancel from any other tab is ignored. The caller (`FaviconProgressDialog` “结束等待”) then receives the partial `FaviconReport` from the aborted run                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `export_csv`                       | `path: String`                                                                                     | `()`                             | Writes RFC 4180 CSV (UTF-8 BOM) to a user-picked path; passwords/TOTP resolved server-side from the session                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `export_xml`                       | `path: String`                                                                                     | `()`                             | Writes a KeePass 2.x XML file (nested groups with UUID+name, standard string fields, `otp` seed, custom fields) to a user-picked path; passwords and protected custom fields use the official PlainXml convention: escaped plaintext with `ProtectInMemory="True"`; payload built under the lock, file written outside it. The browser fallback builds the same format via `buildKeePassXml` (`src/lib/utils/kdbx-xml.ts`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `export_emergency_sheet`           | `path: String, includePasswords: bool`                                                             | `()`                             | Writes a self-contained, print-friendly HTML emergency sheet (grouped tables, HTML-escaped, offline). `includePasswords` embeds plaintext passwords and adds a visible warning — the UI only sets it after an explicit user choice; passwords are resolved server-side                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `read_text_file`                   | `path: String, fileName?: String`                                                                  | `String`                         | Reads UTF-8 CSV/XML/JSON/1PIF from a selected filesystem path or Android document URI via the bounded file adapter (8 MiB streaming cap). URI format uses the provider display name; filesystem format uses the actual extension. These are format filters, not path authorization. The frontend discards stale picker results before reading and stale read/parser results before import; parsed entries are bulk inserted with the originating session id.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `parse_bitwarden_json`             | `text: String`                                                                                     | `Vec<ImportRow>`                 | Plaintext types 1–8 map to rows with optional qualityCheck, folders, at most one default-mode login URI, TOTP and unique custom fields. Explicit URI modes/multiple destinations fail the entire parse. Typed values are protected; unknown types/malformed known fields reject the parse. Encryption flags are validated before mapping.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `import_entries`                   | `sessionId?: String, inputs: ImportEntryInput[]`                                                   | `VaultState`                     | Flat EntryInput fields plus optional qualityCheck; validates all groups/attachments before inserting the batch and applies quality metadata at creation. Absent flag keeps the KeePass default.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `parse_1pif`                       | `text: String`                                                                                     | `Result<Vec<ImportRow>, String>` | Compatibility JSON-line parser for standard secureContents and Windows overview/details records, with optional UUID separators. 8MiB and whole-document line-number errors; repeated keys reject. Credentials/notes/OTP and one explicit/fallback primary URL map to entry fields; every website occurrence retains protected URL/Label/Source/Metadata, and the raw complete Source Item remains protected with collision-safe names. Source-only history stays archived; folder hierarchy/attachments reject. The current menu uses import_1pif_file; 1PUX has its own native route.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `import_1pif_file`                 | `sessionId: String, path: String, fileName?: String, targetGroupUuid?: String, progress?: Channel` | `OnePifImportResult`             | Native bounded UTF-8/8MiB file reader and complete row parser; origin lifetime/target admission before I/O and at one atomic flat entry publication. Returns masked state and item count only; keeps destination metadata, no automatic save. See `docs/ONEPIF-NATIVE-IMPORT.md`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `similar_passwords`                | –                                                                                                  | `Vec<SimilarPasswordGroup>`      | Server-side analysis: clusters entries whose non-empty passwords are at most two edits apart (Levenshtein with early exit); exact duplicates excluded, recycle bin skipped, analysis capped at 2000 entries; passwords never cross IPC                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `clear_all_history`                | –                                                                                                  | `HistoryCleanResult`             | Clears the stored history of every entry (current state kept) and returns `{ cleared, state }`; marks the vault dirty                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `expired_entries`                  | –                                                                                                  | `Vec<ExpiredEntry>`              | Lists entries whose expiry is in the past (`ExpiredEntry` = `{ uuid, title, username, url, expires }`, no secrets), sorted by expiry; recycle bin excluded                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `check_hibp`                       | `sessionId?: String, uuids?: String[]`                                                             | `Vec<BreachFinding>`             | HIBP k-anonymity check: only the first 5 hex chars of each password's SHA-1 are sent to `api.pwnedpasswords.com`; the full hash and password never leave the session; strict opt-in (the UI shows a privacy screen and requires an explicit start); selected uuids or every non-recycle-bin entry; `BreachFinding` = `{ uuid, title, username, count }` sorted by count desc. Emits `hibp-progress` (`{ sessionId, done, total }`) per distinct 5-char prefix and supports `cancel_hibp` cooperative session-scoped cancel (mirrors `cancel_favicons`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `cancel_hibp`                      | `sessionId?: String`                                                                               | `()`                             | Cooperative session-scoped cancel for the in-flight `check_hibp`: fires only when `sessionId` owns the current run, setting the shared `AtomicBool` flag and `Notify::notify_waiters()`, aborting the per-prefix `GET {HIBP_RANGE_URL}{prefix}` loop without waiting for the 15 s timeout; a cancel from any other tab is ignored. The caller (`HibpCheckDialog` “结束等待”) receives the partial findings collected so far                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `remember_credential`              | `path: String, password: String`                                                                   | `()`                             | Stores the master password in the OS credential store (Windows Credential Manager via `keyring`), keyed per vault path; refuses empty passwords                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `get_saved_credential`             | `path: String`                                                                                     | `Option<String>`                 | Returns the stored master password for a vault path, if any (used by the Windows Hello unlock button)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `clear_saved_credential`           | `path: String`                                                                                     | `()`                             | Removes the stored master password for a vault path; the frontend calls it on lock when `rememberPassword` is disabled; idempotent when absent                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `s3_list_objects`                  | `profile: String`                                                                                  | `Vec<RemoteObject>`              | `profile` is a canonical `<kind>/<name>` path. Lists **all** objects under that profile's `prefix`, `.kdbx` first then key descending (no `.kdbx`-only filter; opening a non-database file fails at parse with a clear error); `RemoteObject = { key, size, modified? }` (camelCase)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `open_remote_vault`                | `profile, key, password: VaultPassword (JSON string), keyfile: Option<String>, mode: String`       | `VaultOpenResult`                | Downloads `key` from the profile's storage (S3 or WebDAV per `kind`) and opens it; `mode` = `"memory"` (upload back only) or `"local"` (also mirror locally); display path becomes `s3://<key>` (kept for both transports). Keys need not end in `.kdbx` — whether the object is a database is decided by the KDBX parse (`无法打开数据库: …` otherwise)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `create_remote_vault`              | `profile, key, password: VaultPassword (JSON string), kdf, cipher, compression, keyfile, mode`     | `VaultOpenResult`                | Creates an empty vault and uploads it to the profile's storage immediately; same `mode` semantics as open. Any non-empty object key is accepted (leading `/` trimmed)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |

`profile` is the canonical path stored in `activeRemote` (`s3/config_1`, `webdav/config_1`, etc.). The backend resolves the matching settings — including decrypted credentials — from `ConfigStore`, so S3 keys / WebDAV credentials never cross the IPC for these commands. Unknown paths fail instead of silently selecting another profile. The frontend must `flush()` settings before invoking so edits are persisted first.
| `bridge_status` | – | `{ running, port }` | Whether the loopback server is listening; `port` is always 19455 |
| `bridge_clients` | – | `Vec<String>` | Authorized client ids of the open session (never keys); errors when the vault is locked |
| `bridge_remove_client` | `id: String` | `Vec<String>` | Deauthorizes one client, returns the remaining list; errors on unknown id |
| `bridge_approve` | `token: String, allowed: bool` | `()` | Answers a pending associate approval; errors `审批已过期或不存在` for unknown/expired tokens |
| `rpc_status` | – | `{ running, port }` | Whether the KeePassRPC loopback server is listening; `port` is always 12546 |
| `rpc_sessions` | – | `Vec<{ id, username, peer, connectedAtMs, authenticated }>` | Live KeePassRPC browser connections (identity/peer only — never keys); empty while the server is stopped |
| `rpc_close_session` | `id: number` | `()` | Force-closes one live connection by shutting down its socket; errors `会话不存在或已断开` for unknown/already-gone ids |

Every mutating command keeps the frontend `vault` store in sync with the backend session. Entry/group CRUD and db-meta mutations return a **light snapshot**: `customIcons` is omitted so favicon image bytes are not re-transmitted on every small edit. Favorite and group-expansion mutations go further and return a `MutationDelta` (revision + affected ids) that the renderer applies to its cached `VaultState` — no tree is rebuilt or serialized for those small changes. `VaultState.customIcons` is authoritative only on open/create/full refresh (`open_vault`/`create_vault`/`get_vault_state`/save paths, including an explicit empty map); `src/lib/services/vault.ts` keeps a module-level icon cache, replaces it whenever an authoritative snapshot arrives, and merges it back into every light mutation result. `favorite` is always present on `VaultEntry` and is persisted as a custom field `SecPivot.Favorite = "true"` (absent when not pinned); the browser fallback mirrors the same boolean on the demo state. `totp_code` computes the entry's one-time password from its OTP seed field (see the OTP field contract below) via the pure primitives in `src-tauri/src/crypto/otp.rs` (RFC 6238 TOTP, RFC 4226 HOTP, Steam Guard). The frontend `TotpWidget`/`EntryTotpBadge` count down locally and refetch at each period boundary; HOTP kinds fetch once and show a static code (their counter only advances when a code is requested).

**Auto-Type frontend contract:** The TypeScript `VaultEntry.autoType?` expects the KDBX `Entry/AutoType` (`enabled`, `defaultSequence?`, `associations: { window, sequence }[]`) and `VaultGroup.autoType?` mirrors the group flags (`enabled?`, `defaultSequence?`); both are absent when the object stores nothing (group absent = inherit). `update_entry_autotype` replaces the exposed entry settings and preserves its native DataTransferObfuscation; `update_group_autotype` replaces the enabled choice (true/false sets, absent/null restores inheritance); its `defaultSequence` is partial (absent keeps, empty clears). The entry editor's 自动填充 tab supplies this config to the required-session `save_entry` transaction together with content, flags, attachments and any website-rule patch. The one result supplies the exact saved UUID and masked state; selection applies only to the captured visible epoch. Standalone `update_entry_autotype` remains available to other callers. The group context menu's 自动填充设置 dialog writes via `update_group_autotype` with an inherit/enable/disable choice plus default sequence. Resolution order for a global-hotkey run is: entry disable or the nearest explicit ancestor enable flag controls admission; otherwise the first matching association wins, then the entry default, nearest ancestor default and enabled official default. Filters use exact literal, `*` wildcard or bounded regex with the configured dash policy. `resolve_autotype_sequence_for_window` exposes this server-side. When several entries match or selection is forced, the backend emits `autotype-pick-request` with `AutoTypePickRequest { sessionId, requestId, candidates }` (each candidate has `{ sessionId, uuid, title, username }`, best first, recycle bin excluded, capped at8). Forced selection includes zero candidates. It remembers the focused title in that session; the renderer calls `autotype_pick` with origin, uuid and requestId, and native preparation consumes/revalidates the pending request against current config before credentials. Replay executes in the native session. Current configuration sequences are serialized in ordinary native entry/group snapshots; selected-history property pairs require explicit viewing. Ordinary snapshots mask passwords and protected custom values; explicit value/copy APIs retain their existing session guards. Native VaultEntry/VaultGroup fields explicitly serialize as `autoType`; container camelCase cannot split the Rust identifier `autotype`. Full, cached and light snapshots share that spelling. Missing configurations/optional members retain their omissions, false enabled flags and explicit empty sequences stay distinct. `tests/fixtures/autotype-snapshots.json` is compared against actual native snapshot projections; only unrelated fields and the root display name are normalized. The production service and complete compiled entry/group editor scripts consume the same projections, covering edit saves, ordered template associations, default/inherited states and group replacement. Native wire-to-input edit/group/template creation and temporary KDBX reopen cover persistence; existing entry obfuscation is retained, while new template-derived entries use the existing None default. This does not establish native WebView or real client interoperability.

**OTP field contract** (`vault/otp_fields.rs`, `vault/helpers.rs`, `crypto/otp.rs`): official split HmacOtp-/TimeOtp- secrets use first-nonempty UTF8/Hex/Base32/Base64 precedence and selected-kind parameters. Native HOTP precedes legacy HOTP/Steam, then native TOTP precedes legacy TOTP; explicit advanced actions select their requested kind independently. Legacy HmacOtp uses `<Base32>[:<digits>][:<counter>]`; TimeOtp/otp retain existing URI/Base32 TOTP parsing and SteamOtp/steam retain Steam semantics. Native HOTP writes HmacOtp-Counter only, legacy HOTP rewrites its own field, preserving protection/history. Known OTP seed fields are masked in ordinary/history DTOs regardless of stored protection; explicit editor/reveal access remains. Invalid selected seeds/parameters and counter overflow reject. Official Hex/Base32/error/counter behavior has deliberate differences documented in KEEPASS-OPTIONS-GAP.md; no complete client parity is claimed.

`auto_type` follows the KeePass sequence syntax (implemented in `src-tauri/src/platform/autotype.rs`): placeholders `{USERNAME}` `{PASSWORD}` `{TITLE}` `{URL}` `{NOTES}`, special keys `{TAB}` `{ENTER}` `{SPACE}` `{BACKSPACE}` `{DELETE}` `{ESC}` `{UP}` `{DOWN}` `{LEFT}` `{RIGHT}` `{HOME}` `{END}` `{PAGEUP}` `{PAGEDOWN}`, `{{`/`}}` escapes, and literal text. Parsing is pure and unit-tested; keystrokes are replayed via `enigo` 0.6 (`Keyboard::text`/`key`) after a 300 ms grace period. auto_type synchronously returns parsing/replay errors; global matching and autotype_pick replay on a spawned thread and log only gated failure templates. The browser fallback rejects `autoType` with a dedicated message.

Global auto-type hotkey (`general.globalAutoTypeShortcut`): `src-tauri/src/lib.rs` registers the accelerator via `tauri-plugin-global-shortcut` at startup and re-registers on every `set_config` through `register_global_hotkeys`, which takes a `&[(&str, HotkeyKind)]` set — `AutoType`, `Tcato`, and (since the KeePass hotkey batch) `ShowWindow` (`keyboard.showWindowGlobal`, empty disables; the handler unminimizes/shows/focuses the main window, KeePass default Ctrl+Alt+K). `unregister_all` runs first so re-registration is idempotent; failures log, never fatal. On press, `src-tauri/src/platform/focus.rs` reads the foreground window title (Win32 `GetForegroundWindow`/`GetWindowTextW`, Windows-only, returns `None` elsewhere) and `VaultSession::autotype_match` picks the best entry: URL host contained in the window title scores 2, entry title contained scores 1; the recycle bin subtree is skipped. `VaultSession::resolve_autotype_sequence` then resolves the sequence in KeePass order: the entry's `AutoType.default_sequence`, else the nearest ancestor group's `default_autotype_sequence` (walking up), else the fixed default `{USERNAME}{TAB}{PASSWORD}{ENTER}`. `AutoType.enabled=false` on the entry or `enable_autotype=false` on an ancestor group disables auto-type for that entry (skipped silently). Candidate matching, pending-picker state and replay context are prepared under a short vault lock; Tauri event emission, main-window show/focus operations and keyboard replay happen only after the lock is released. The winner is replayed on a background thread. No match (or locked vault) logs and returns silently.

Field references: `VaultSession::expand_autotype_sequence` resolves `{REF:<Field>@<SearchIn>:<Text>}` (case-insensitive names, substring matching, `I` tolerates missing dashes, `O` matches custom string names) against the whole database except the recycle bin before parsing; unresolved refs abort with `字段引用未找到匹配条目`. `<Field>` accepts the standard codes (`T`/`U`/`P`/`A`/`N`/`I`) **or any non-empty custom string field name** (KeePass `{REF:PIN@T:Bank}` style, matched case-insensitively against the matched entry's custom fields; a bare `O` target stays invalid to avoid ambiguity). Used by the `auto_type` command; the pure parser lives in `autotype.rs::expand_refs` (unit-tested) with the per-entry resolution in `vault.rs`.

TCATO overlay (two-channel auto-type, Windows-oriented): `open_tcato_overlay(uuid)` creates an always-on-top 360×190 window (label `tcato`) that loads the same SPA with a `#/tcato` hash — `src/routes/+page.svelte` renders `TcatoOverlay.svelte` in that mode. The overlay window is set `WS_EX_NOACTIVATE` so clicking its buttons does not steal focus; reopening an existing overlay only re-shows it (no `set_focus`) so the target application keeps keyboard focus; `focus::send_text_to_foreground` injects via `WM_CHAR` (not visible to keyboard hooks, skipping the overlay itself to the next visible window if it is foreground) and rejects empty channels. A second global hotkey (`keyboard.tcatoSummonGlobal`, empty disables) summons the overlay for the entry uniquely matching the foreground window; zero matches summon nothing, several matches open the overlay in pick mode (candidate list, chosen entry re-enters through `open_tcato_overlay`). Each successful inject records the foreground window title per entry (in-memory, cleared on lock) and `tcato_state()` reports it as `lastWindow`. The overlay offers three inject channels — username, password, and the current TOTP code (`tcato_send`); the TOTP channel resolves the live code server-side (HOTP counters advance with detail-widget semantics and mark the vault dirty). The overlay holds only the entry UUID + sessionId (`TcatoTarget` state) and `tcato_state()` exposes `title` + `username` + `hasPassword`/`hasUsername`/`hasTotp` (never the password); recycle-bin entries are rejected (`回收站中的条目不可填充`). `tcato_send(channel)` reads the field from the vault session and injects it; non-Windows falls back to simulated typing. `close_tcato_overlay()` and window `CloseRequested` clear the target and emit `tcato-overlay-close`; vault `close`/`close_all` and tab switch (`set_active_session` when the target session differs, plus frontend `activeId` subscription) also close the overlay and re-arm the focus-loss lock. No real-window runtime evidence exists in this environment; the channel resolution is code-reviewed only.

Keyfile support (`open_vault`/`create_vault` `keyfile` arg): the user picks the keyfile path via the dialog; the backend reads the file bytes, builds the composite `DatabaseKey` (`with_keyfile`), and keeps the raw bytes in the session for re-save, clearing them on `close_vault`. Keyfile formats (XML `<Key><Data>`, 32/64-byte binary, hex) are parsed by the `keepass` crate at key-element time. A passwordless vault is allowed only when a keyfile is present. The browser fallback ignores keyfiles (demo data only).

### Remote vaults (S3 / WebDAV)

`src-tauri/src/remote/` (mod + s3 + webdav + memory + local + backup + tests) defines the `RemoteStorage` trait (`list`/`get`/`put`) with three implementations: `S3Storage` (self-implemented AWS SigV4 over the shared blocking reqwest/rustls client, path-style URLs for custom endpoints such as MinIO; no rust-s3 dependency), `WebDavStorage` (reqwest blocking + PROPFIND multistatus parsing via quick-xml; Basic auth from `accessKey`/`secretKey`, skipped when the username is empty), and `MemoryStorage` (Arc<RwLock<HashMap>>) used by offline tests. `make_storage(cfg)` dispatches on `cfg.kind` (`"s3"`/`"webdav"`); the vault session retains `Arc<dyn RemoteStorage>` with the transport's resolved secondary credentials for subsequent saves until close/reopen. A remote session also holds `RemoteMode` (`InMemory` = upload back only; `SaveLocal` = also mirror locally) and `backup_count`. The display path is `s3://<key>` (kept for both transports); remote paths are excluded from recent files and the lock-screen reopen flow (they need the remote browser, not a local open).

- **S3 endpoint must be an absolute http(s) URL**: `S3Storage::new` rejects scheme-less or non-http(s) endpoints at construction with a clear settings-time message (`S3 服务地址无效`). SigV4 signs the `host` header from the endpoint and every request is sent path-style to `{endpoint}/{bucket}/{key}`, so a bare host (`localhost:9000`) or an opaque `scheme:rest` string would otherwise panic in `host_header` (now a `Result` that errors instead of panicking) or fail with a cryptic reqwest error.
- **WebDAV listing robustness** (compat with real cloud-drive gateways, e.g. 123pan/Nextcloud): `list()` PROPFINDs the collection with a **trailing slash** (`Depth: 1`) — several servers otherwise return only the collection itself, giving an empty list. `parse_multistatus` matches element names case-insensitively and classifies a `<response>` as a file by absence of the collection `resourcetype` (and trailing `/`), **not** by the presence of `getcontentlength` — many gateways omit it (returning a 404 propstat), and requiring it silently dropped every file. A 200 body that is not a multistatus surfaces an actionable error ("不是有效的 multistatus") instead of an empty list.

- **Local mirror layout**: `local_storage_dir(app, profile_path)` → `<data_dir>/Storage/remote/<kind>/<sanitized name>` (data root from `ConfigStore`: portable = beside the executable, installed = app-data dir). The canonical path already separates S3 and WebDAV namespaces; the name segment keeps letters/digits (Unicode-aware) plus `-`/`_`, with other characters normalized to `_`. Saving writes `{name}.kdbx`, rotates the previous file to `{stem}.{timestamp}.{ext}.bak` (chrono `%Y%m%d%H%M%S%.3f`), and prunes to `backupCount` (0 disables). Backups whose generated stamp collides with an existing file (two saves in the same millisecond) get a `_1`/`_2`/… suffix so a rename never silently overwrites a previous backup; the `_N` suffix sorts after the plain stamp so lexicographic pruning still keeps the chronologically newest.
- **Credential resolution and transport lifetime**: list/open/create build a transport from the settings resolved by canonical profile path in `ConfigStore`; the frontend sends only that non-secret path. An open remote session retains its transport for save/refresh/merge jobs, so changing a profile does not automatically replace credentials in that already-open transport. Close/reopen resolves the profile again. These secondary credentials are distinct from the vault master key.
- **Save to remote (adopt current vault)**: `upload_vault_to_remote` is the local→remote counterpart of `save_vault_as`. It prepares the current session database with the same master key and a zero conflict base (the caller already resolved replacement), writes it to the selected profile/key on the blocking pool, then adopts the remote target and persisted hash under the originating session id. The renderer passes the explicitly selected canonical profile, composes the directory prefix and file name into one normalized object key, and adopts that profile as `activeRemote` only after success; it keeps the dialog on `REMOTE_EXISTS\n<key>` until the exact key is explicitly confirmed for replacement, yields a fresh failure only for transport/config errors, and clears the remembered local quick-reopen path because the adopted session cannot be unlocked from the lock screen. Concurrent edits keep the session dirty; the dialog carries its own visible-session/epoch/busy guards rather than sharing the global save operation.
- **Conflict guard**: opening/creating a remote vault records the SHA-256 of the downloaded (or just-uploaded) bytes as the session's sync base hash (`RemoteTarget.base_hash`). Every remote write (`save`, master-key change, storage re-encrypt) re-reads the remote object first and refuses to overwrite when the hash differs, returning `REMOTE_CHANGED`-prefixed errors with remote/local byte sizes; a successful write advances the base hash. Conflicts are not counted as save failures (read-only degradation only applies to genuine persistence errors).
- **`save()` on a remote session** serializes the DB, `put`s it back to the storage, and — in `SaveLocal` mode — additionally writes the local mirror + rotates backups.
- **Bounded timeouts and S3 pagination**: the shared blocking reqwest client uses a 15 s connect timeout. S3 listing follows `IsTruncated` / `NextContinuationToken` within one 30 s deadline; get/put use 120 s request timeouts. The continuation token is an opaque XML-decoded string, encoded once for the signed query. Keys preserve spaces, Unicode, entities and CDATA. Missing/cyclic tokens, invalid XML and failed later pages return errors rather than partial lists. Listing is capped at 100 pages, 10,000 objects, 8 MiB per response and 64 MiB total; users can narrow the prefix on overflow. WebDAV uses 30 s / 120 s per-request timeouts. Failures surface as `S3 列表请求超时…` / `WebDAV 列表请求失败…` (etc.) instead of a UI stuck on "正在加载…".
- **Blocking off the async workers**: the transports block (S3 `block_on`s its own runtime; reqwest blocking `wait::enter`s), which panics on tokio worker threads — the command future aborts and the invoke never resolves (UI stuck on "正在加载…", refresh disabled, no error). Async commands therefore hop to the blocking pool first: `s3_list_objects` delegates to `remote::list_objects_async`; local and remote open/create wrap `prepare_local_open`/`prepare_local_create`/`prepare_remote_open`/`prepare_remote_create`; save, save-as, master-key change, refresh and merge use `prepare_*` → `spawn_blocking(persist_*)` → stable-session `complete_*`. The reqwest blocking client is process-wide (`shared_blocking_client`, built on a dedicated init thread) because the client owns a tokio runtime that must never be built or dropped from an async context. **If such a panic unwinds through a held `MutexGuard<VaultSession>`, the session mutex is poisoned and every later command fails with "数据库锁已损坏"** — never perform remote transport/KDF work under the session lock.
- The transports are covered by offline `MemoryStorage` tests (open/save round-trip, mirror + rotation, invalid key/mode, create→save→reopen, close) **plus** HTTP-level round trips against local mock servers (`s3_transport_round_trips_against_local_mock` — path-style signing, ListObjectsV2 XML parsing, get/put; `webdav_transport_round_trips_against_local_mock` — PROPFIND multistatus parse, collection/self filtering, get/put), bounded-timeout tests, and factory/parser unit tests. S3 additionally has live end-to-end evidence: `remote::tests::s3_transport_round_trips_against_live_s3_server` runs bucket create → put → list → get → delete object → delete bucket against a real local S3-compatible server (MinIO at `B:\Program\s3\minio`, `http://127.0.0.1:9000`, `rustfsadmin`/`rustfsadmin`, path-style) and skips itself when the server is down; the original rustfs local server cannot reach storage readiness on Windows (see `docs/PITFALLS.md`). WebDAV real-provider behavior (e.g. 123pan/Nextcloud) is still code-reviewed only.

### Browser bridge (KeePassHttp)

Split across `src-tauri/src/bridge/{types,crypto,dispatch}.rs` for the pure protocol (request/response types, per-field AES-256-CBC+PKCS7 encryption, verifier, response HMAC, request dispatch) and `src-tauri/src/bridge/server.rs` for the loopback HTTP server, lifecycle (`BridgeState` managed state, started/stopped by `sync_bridge` on startup and every `set_config`), and the associate approval board (`ApprovalBoard` + `bridge_approve` command). The `BridgeHost` trait (implemented by `VaultSession`) isolates session access so the protocol layer is unit-testable without sockets.

- **Transport**: one JSON POST per TCP connection to `127.0.0.1:19455`; headers capped at 16 KiB, body at 1 MiB, read timeout 10 s. The server holds no secrets — a locked vault answers with `{"Success":false,...}` and no auto-unlock.
- **Associate flow**: browser sends `associate`; the loopback server first caps unauthenticated association floods with a 60 s sliding-window limiter (`AssociateRateLimiter` in `server.rs`, max 5 per window) so any local process/page cannot repeatedly surface the approval prompt — excess requests get an immediate failure envelope without emitting the approval event. Under the vault mutex the server then rejects a locked vault, malformed 256-bit key, or bad verifier, and captures the stable backend-active `sessionId`. It then registers a one-shot approval token, emits the Tauri event `bridge-associate-request` (payload `AssociateRequest { token, id }`, never key material) to the frontend `BridgeApprovalPrompt` (mounted in `+layout.svelte`), and waits up to 120 s for `bridge_approve` **outside** the vault mutex. The token is removed after allow, deny, or timeout, so a late response cannot revive an expired request. After approval the server reacquires the mutex and registers the key only if the captured session is still backend-active; a tab switch/close rejects the request instead of binding it to another vault. The pending AES key stays in a zeroizing backend-only object throughout the wait. On approval the client gets `{ Id, Key, Hash, Verifier, Success }`; keys are held in the session (`bridge_keys`) and wiped by `close_vault`. Re-associate with a known id refreshes that client's key.
- **Matching and writes**: `get-logins` uses `url_host` host-equal-or-subdomain matching against entry URLs (same rule family as auto-type; the recycle bin subtree is skipped); entries carry `Uuid` (hex), `Login`/`Password`/`Url`/`SubmitUrl` encrypted, `Name`, `Realm` (empty), and `Totp?` when present. `set-login` updates only a referenced entry's changed username/password (the submitted page URL is not allowed to overwrite its canonical URL), creates a KeePass history snapshot for a real change, or creates a new entry titled by the URL host. A real mutation marks the session dirty, and every successful request emits `browser-vault-changed` so the desktop publishes the entry and dirty tab immediately. This mirrors KeePassHttp's `CreateBackup` + `UpdateUI` behavior; it deliberately does not force a database save, so the normal visible save/lock workflow remains authoritative. `get-logins-count` counts matches without payloads. `generate-password` returns a fresh 20-char password (upper/lower/digits/symbols, one per category — mirrors the app's `DEFAULT_DATABASE_SETTINGS.generator`) in the plaintext `Password` response field: it is newly generated for the browser to fill a form, not a vault secret, so it is not field-encrypted (still HMAC-authenticated via the response envelope).
- **`db_hash`**: SHA1 of (root group uuid ‖ recycle-bin group uuid) rendered as 40 lowercase hex chars — it changes whenever the vault structure changes, so browsers re-ask on identity changes.
- **Verifier/HMAC**: per KeePassHttp, the request `Verifier` = AES-256-CBC(key, iv = request nonce bytes) encrypting the base64 string of those nonce bytes — the server decrypts it and compares against `base64(nonce)`. Every response carries a fresh random `Nonce` (used as the AES-CBC IV for its encrypted fields) and `Hmac` = HMAC-SHA256(key, response `Nonce` bytes ‖ response `Verifier` ciphertext bytes); a fresh `Verifier` is likewise derived under the new nonce. Both sides validate accordingly. Tests cover NIST SP 800-38A block 1, RFC 4231 case 2, tamper rejection, and encrypted round-trips (offline; no real-browser E2E evidence in this environment).

Outside Tauri, `services/vault.ts` simulates the same commands on `demo-vault.ts` data persisted to `localStorage`. An open demo uses the synthetic `browser` session id, assigned before publishing the first snapshot (refresh/open/create); close and lock clear it before publishing null. The internal getter and tab stores thus agree and template/view guards can execute normally. It is a UI-development surface only and must never be used as evidence for desktop KDBX behavior.

### KeePassRPC bridge (Kee 4.x)

Split across `src-tauri/src/rpc/{mod,dto,srp,keys,dispatch}.rs` (pure protocol: SRP-6a math, key-auth challenge/response, AES-256-CBC + SHA-1 MAC frame crypto, v1 JSON-RPC method dispatch) and `src-tauri/src/rpc/server/{mod,handshake,tests}.rs` (loopback WebSocket server on `127.0.0.1:12546`, `RpcState` lifecycle started/stopped by `sync_rpc` on startup and every `set_config`, per-connection handshake state machine). The `RpcHost` trait (implemented by `VaultSession`, keys in `rpc_keys`, wiped on tab close and conditionally retained across the all-tabs lock as described above) isolates session access so the protocol layer is unit-testable without sockets.

- **Transport**: WebSocket upgrade required; valid handshakes to paths other than `/` and plain HTTP availability probes get 404 with CORS. Upgrade detection preserves fresh bounded peek snapshots, waits for the real header terminator and limits only the head to 64 KiB within a 30 s observation deadline. The initial logical read timeout is 30 s; after WebSocket upgrade it becomes 300 s per read, including setup messages. This is not a total SRP setup deadline. Payload cap 1 MiB.
- **SRP-6a setup**: client sends `{protocol:"setup", srp:{stage:"identifyToServer", I, A}}`; the server generates a one-time side-channel password (8 random bytes as 16 lowercase hex chars, 120 s TTL), emits the Tauri event `rpc-side-channel-request` (payload `SideChannelRequest { requestId, password, expiresInSecs }` — shown in the desktop UI only via `RpcSideChannelPrompt` in `+layout.svelte`, never logged or persisted) and replies `identifyToClient {s, B, securityLevel}` with `features`. The proof exchange (`proofToServer` M / `proofToClient` M2) follows SRP-6a (1024-bit group); on success the derived session key (K = H(S)) is registered under the client username via `register_rpc_key` and mirrored per-connection. Error envelope codes: `AUTH_FAILED` (wrong password or vault locked), `AUTH_EXPIRED` (side-channel password expired).
- **Stored-key setup** (`key:{username}` → `key:{sc}` → `key:{cc,cr}` → `key:{sr}`): both challenge and proof require the same current host key under the captured username; revoked, expired or rotated challenges answer `AUTH_RESTART`. `rpc.keepSessionAfterLock` retains backend-active keys across the all-tabs lock, so stored-key authentication can still succeed while locked; data requests remain locked. Ordinary tab close always wipes its keys. `cr`/`sr` = SHA-256 over `"1"|secret|sc|cc` / `"0"|secret|sc|cc`.
- **JSON-RPC frames**: `{protocol:"jsonrpc", jsonrpc:{message,iv,hmac}}` with AES-256-CBC (fresh IV) and the protocol's naive MAC `base64(SHA-1(SHA-1(key)||ct||iv))`. Read-only methods (GetAllDatabases, FindLogins, GetPasswordProfiles, GeneratePassword) dispatch under a short `VaultSession` lock. `AddLogin`/`UpdateLogin` instead decode and validate once, capture the backend-active `sessionId`, then run prepare → KDF/serialization/storage persist → complete; only prepare/complete hold the session/registry locks, and all blocking persistence runs outside them. Responses are JSON-RPC 2.0 with numeric `id` echo. Tampered frames or a key wiped by lock close the connection without a reply.
- **Write path** (`AddLogin`/`UpdateLogin`, mirroring KeePassRPC `KeePassRPCService.JSONRPC.cs` + `MergeEntries`/`MergeInNewURLs`): `AddLogin [EntryDTO, parentUUID, dbFileName]` creates an entry (uuid server-generated) under the parent group (empty/unresolvable → root; a parent inside the recycle bin is skipped); `UpdateLogin [EntryDTO, oldLoginUUID, urlMergeMode, dbFileName]` requires non-empty `oldLoginUUID`/`dbFileName` and updates in place with a history snapshot (the plugin's `CreateBackup`), rejecting entries in the recycle bin. Field mapping follows `setPwEntryFromEntry`: first `FFTpassword` → `Password`, all `FFTusername` → `UserName` (last wins), remaining fields → custom strings named `displayName` (fallback `name`); `uRLs[0]` → `URL`, extra URLs space-joined into the same field so the read path sees every URL. URL merging (`merge_urls`) implements all five `urlMergeMode` modes (1 merge-new-first, 2 delete-old-primary-then-merge, 3 keep-old-append-new, 4 unchanged, 5 whole-list replace; unknown → 4); the server offers `KPRPC_FEATURE_ENTRY_URL_REPLACEMENT` so Kee sends mode 5. The prepare phase mutates only a cloned database and pre-generates a stable UUID for adds; a persist failure therefore leaves the live session unchanged. A process-local persistence gate serializes every runtime transaction that writes a vault or local mirror (create, remote open/refresh mirroring, save/re-encrypt/change-key/save-as, remote merge, favicon auto-save and RPC) from prepare through completion without holding the session lock, preventing two successful stale snapshots from overwriting each other on disk. Completion is bound to the captured originating session even after a tab switch. If other in-memory edits arrived meanwhile, the RPC operation is replayed onto the current database and the session stays dirty so both changes reach the next save; for a concurrent edit of the same entry, the later RPC fields win and the UI intermediate state remains in KeePass history. If the originating tab closes or a concurrent delete makes replay impossible after persistence, the protocol still returns the DTO captured from the successfully persisted snapshot rather than reporting a false failure. Responses are the updated entry DTO with an embedded `db` summary. Errors: `-32001` "oldLoginUUID could not be resolved to an existing entry.", `-32002` "Entry is in the Recycle Bin.", `-32600` for the plugin's `ArgumentException` mirrors. (Deviation: extra fields are stored as KDBX strings rather than the plugin's private "KPRPC JSON" config. Protected versioned ownership now cleans only omitted unchanged RPC-created fields; legacy/user-modified/linked/managed fields are retained. See docs/RPC-ADDITIONAL-FIELD-OWNERSHIP.md for the prepared native retirement/replay contract.)
- **Authorization admission**: the socket's cached key is revalidated against the current host before read dispatch and, after the persistence gate, before `AddLogin`/`UpdateLogin` preparation. Missing/expired/rotated keys close the data path. A pending SRP proof additionally requires the original stable `VaultSessions` id and an open host, so it cannot authorize a new tab or a lock/reopen session. An already admitted storage write still completes and adopts its durable result even if authorization expires afterward.
- **Locked vault**: new SRP and late SRP proofs are refused (`AUTH_FAILED`). Absent stored keys require `AUTH_RESTART`; configured retained keys may authenticate, but JSON-RPC data requests answer `Vault is locked`. The bridge never serves vault data while locked and never auto-unlocks.
- Offline verification only: protocol state machines are tested with the extension's own `SRPc` math (JS-mirror client) and raw-socket WS handshake/framing smoke tests; no real Kee 4.x E2E evidence exists in this environment.

## Serialization rules

- KDBX entry/group uuids are rendered as hex strings; group UUIDs are stable for the session.
- `password` never enters `VaultState` or the Tauri `VaultEntry` payload; reveal, copy, edit-prefill, CSV export, and the security report resolve entry passwords server-side (`get_entry_password`, `export_csv`, `security_report`). The browser fallback keeps demo passwords in `VaultEntry.password` for its local simulation. Entry passwords never enter config, logs, or error strings.
- Protected custom fields follow the same rule as passwords: their `value` is always empty in the Tauri `VaultEntry` snapshot (only the `protected` flag travels), and reveal/copy/editor-prefill resolve the value server-side via `get_custom_field_value`. The editor fetches protected values on demand before saving and gates the save button until they settle, so saving an edit never overwrites a protected value with an empty string. CSV export and the history payload keep protected values server-side (export is explicit user action; history restore is index-based and never displays the value in the UI).
- `modifiedAt` is refreshed and `revision` incremented on every mutation; mutation snapshots expose the new revision so the renderer can order/merge results and detect stale responses.

## Cross-cutting gates

- `clipboard_clear_if_matches({ fingerprint })` takes a 32-byte SHA-256 array
  and returns `boolean | null`: Windows
  compares and clears under one clipboard lock; null means no native bridge.
  Its temporary expected fingerprint is zeroized. The renderer holds only a
  zeroed-on-release digest with per-copy object identity; zero seconds retains
  no ownership. `clipboard_clear` returns true on native success and false when
  the renderer must clear. Zero-second text/exchange schedules cancel earlier
  generations rather than silently leaving a previous timer armed. Text and
  binary schedules use one worker/one pending slot; cancel releases pending
  state synchronously without starting a worker when none exists.

- Command names, arg names, serde casing (camelCase), error strings, and tests must stay aligned across `invoke` calls and Rust handlers.
- A new mutation requires: Rust handler + test, frontend `vault.ts` method, UI wiring, and this reference update.

Structured-import `ImportRow.customFields` uses the same `CustomField` shape as
entry writes, including `protected`. The real `io.ts` row mapping and batch IPC
retain that flag. `parse_1pif` and `parse_bitwarden_json` zeroize their incoming command text on return and
returns errors directly; parser DTOs omit `Debug` so accidental debugging cannot
print imported secrets. Native 1Password export/client runtime is not verified.

`vault::parse_1pux_archive(&[u8]) -> Result<OnePuxArchive, String>` is a native
reader, not an IPC command or import mutation. Its borrowed `attributes`, `data`
and exact-path `files` accessors expose no serialization/Debug implementation.
Only version 3 with an accounts array is accepted. Metadata is parsed without
duplicate JSON keys. Raw central-directory count/names are checked before the
ZIP library builds its map; duplicate/overlapping/encrypted/special members,
unsafe UTF-8 paths, unsupported codecs and malformed/CRC-damaged data reject.
Stored/deflate and small single-disk ZIP64 are supported. Limits are 64 MiB
compressed, 8192 members, 8 MiB per metadata JSON, 64 MiB per binary and 256 MiB
total expanded bytes, with declared and bounded actual-read checks. These are
byte ceilings, not a guarantee about aggregate parser heap use. Empty binary
files and safe nested files/directories remain native memory only. Source item
mapping, document identity binding and atomic import are provided by the native
plan/transaction below; native picker IPC is described after that API;
`parse_1pif` still accepts only legacy 1PIF. No TODO completion follows from this
reader stage or synthetic fixtures.

`prepare_1pux_import(&[u8]) -> Result<OnePuxImport, String>` owns the native
account/vault/item plan without Debug/Serialize. `counts()` returns only
`OnePuxCounts` (accounts/vaults/items/archived/attachments/unreferencedFiles).
Distinct source identities remain separate even for equal names or item UUIDs
in different vaults; names bypass the slash/trim group resolver. Duplicate IDs
within their source scope reject. Active items belong to the source vault;
archived items go to its new `归档` child. Password/OTP, every section value,
unknown metadata and source item/password-history JSON remain protected. A
single-key typed string section value stores the exact inner string (including
empty values and whitespace), so the secret getter/copy path remains usable.
Compound, numeric and multi-key values retain protected JSON; original typing
and attributes remain in Source Item in both cases.
A guarded username remains a protected custom field; conflicting type aliases or
duplicate designations reject. Non-login quality checking defaults off.
Native tags follow the existing KeePass reader's trimming; exact tags/URLs and
all typed/history data also remain in protected source JSON. Source history
archiving does not create native History snapshots or dynamic URL matching.

The primary 1PUX URL retains its existing overview.url/first-record fallback.
Every overview.urls record also becomes protected custom fields named
`1Password Website N URL` and `1Password Website N Label`, in source order.
Empty/duplicate/raw strings remain distinct and exact; labels never become
field keys or match rules. Both values consume the existing aggregate text/field
budget, and the shared allocator preserves collisions with source section fields.
Source Item retains the full original records, including unknown attributes.
Only the primary display URL participates in existing legacy behavior; these
additional fields do not broaden automatic website matching. Official 1Password autofill behavior is per website:
site scope (PSL plus vendor-related-site rules), exact host including port,
or Never (ignore that field). SecPivot's existing KPRPC accuracy is entry-wide
and blockedURLs vetoes the entry, so those fields are not interchangeable with
per-website policies. The public 1PUX specification only documents label/url,
not export encoding of these behavior settings; no mapping is claimed yet.

`ValidatedWebsiteRules` is a native API re-exported by `vault` from
`website_rules.rs`.
Its independent schema is `{version:1|2,rules:[{url,mode}]}`. Version1 retains
`site`, `host`, `exact`, `never`; version2 additionally accepts `prefix`, `regex`.
Unknown versions and version1 pattern modes reject. Construction/from_json rejects
unknown/duplicate members, unsupported versions/modes and any invalid rule;
it exposes immutable config/as_json/matches only. Limits are 128 rules, 4096
bytes per URL and 64 KiB total encoded JSON (also checked before parsing).
HTTP(S) absolute URLs have no raw whitespace/control/backslashes or userinfo.
Site uses the pinned PSL without vendor-related-site aliases or a global mode;
Host uses canonical host plus explicitly written numeric port (omitted and
explicit default ports stay distinct); Exact retains complete original bytes;
Never ignores only that rule. Empty/all-Never sets match nothing.
Prefix compares case-sensitive complete URL text with starts_with, without
an implicit host boundary. Regex takes a nonempty ECMAScript expression instead
of a URL and executes new RegExp(pattern,'i').test(request); input still must
pass the strict HTTP(S) request gate. The pinned rquickjs0.14.0/QuickJS-NG wrapper
preserves non-u UTF-16, lookaround, backreferences and JS case semantics rather
than approximating them with the legacy Rust regex engine. Each fresh runtime
has8MiB memory,256KiB stack,4096-byte pattern/input and25ms interrupt ceilings;
matching shares a100ms deadline across regex rows. Invalid/interrupted/exhausted
calls never authorize. These are limits, not exact timing or total-heap guarantees.
The constructor validates regex syntax before mutation. The editor upgrades
pattern drafts to version2 and retains loaded/template version2 on later edits;
history displays the two new modes. RPC lists omit Regex/Never so expressions
cannot become launch URLs. The read/write command envelope is unchanged.
Node32-case oracle and native Bridge/RPC, KDBX and complete XML round trips are
synthetic evidence. Bitwarden's native six-mode/default/equivalent-domain mapping
is implemented separately by the protected v2 source profiles described above;
ordinary native Prefix/Regex modes do not substitute for those source semantics.
`VaultSession::get_entry_website_rules(uuid)` returns Option<WebsiteRuleSet>;
`set_entry_website_rules(uuid, Option<WebsiteRuleSet>)` validates an open/writable
target, tracks bounded history in a candidate database and publishes one light
snapshot/revision. Snapshot failure restores data, dirty/revision/time and cache;
unchanged protected JSON keeps history/revision. None removes the field and
explicitly restores legacy behavior; an empty set remains an explicit no-match.
The protected `SecPivot.WebsiteRules` field is reserved: normal full/batch/custom
edits preserve it, ordinary/current/history wire snapshots hide it. Full history
restore and native entry exchange retain the field and protection. Native XML
export writes it explicitly; creation/import validates all supplied policy fields
before insertion, rejects duplicates or invalid members for the whole batch, and
stores valid policies protected even if the incoming field was ordinary.

Bridge and RPC URL lookup use native rules as the sole positive policy when the
field exists, retaining KPRPC blocked URL/regex vetoes. Legacy primary/alt/positive
regex rules do not widen it. Malformed native policy or nonempty OverrideURL
conflict yields no URL match/list; setter and flag writes reject this coexistence.
Native Bridge rules require the page URL and any nonempty submit URL to match;
an allowed submit alone cannot authorize another page. Legacy submit OR remains.
RPC DTO URL lists contain only allowed native URL rules; Regex/Never are omitted.
RPC URL mutations that change the effective list reject before persistence;
credential-only writes preserve the policy and original display URL. RPC custom
fields cannot create/overwrite the managed field. UUID/text/username queries are
explicit manual reads and retain their existing behavior. Window-title heuristic
auto-type skips native-policy entries because titles cannot prove HTTP URL identity;
manual auto-type remains separate. Entries without the field retain legacy behavior.

Synthetic tests exercise real native Bridge/RPC trait adapters, KDBX persistence,
history, XML field extraction/import and in-memory entry-exchange documents.
`commands/website_rules.rs` registers `get_entry_website_rules({sessionId,uuid})`
and `set_entry_website_rules({sessionId,request:{uuid,rules}})` on desktop/mobile.
Both require a String session ID and always resolve that explicit origin. The
write envelope denies unknown fields; `rules` must be present, with null restoring
legacy and `{version:1,rules:[]}` retaining explicit no-match. The required nullable
wrapper first deserializes Value through deserialize_any; using a transparent
Option would let missing fields become None. Invalid structural rule contents
produce a fixed error before native semantic validation/publication.
Current/history DTOs expose `hasWebsiteRules` only, including for malformed foreign
policies; managed rule content remains excluded from their custom-field arrays.
`vault.getEntryWebsiteRules(uuid)` captures session/lifetime and rejects reads
after close or remote replacement. `setEntryWebsiteRules(uuid,rules)` rejects
undefined before IPC and uses the existing epoch-guarded state commit. Browser
preview rejects both methods explicitly; `callInSession` binds parked origins.
These real-service/native orchestration tests use synthetic seams. The frontend
editor uses save_entry and history uses the selection-bound rule reader. Complete native XML imports now validate and preserve current/history policies; other source-format mapping and real WebView/client/provider execution remain pending.

Attachment association accepts exactly one full `files/<documentId>__<fileName>`
or triple-underscore path; missing/ambiguous identities, conflicting same-name
attachments and size mismatch reject before mutation. Empty files and repeated
same-item references retain one protected attachment. Each binary copy counts
toward a 256 MiB plan ceiling (including shared references); plans also cap 64 MiB
text, 65536 fields, 8192 groups/items, 512 section fields and 128 files per item.
An import metadata entry holds protected export.attributes/export.data JSON and
exact-path protected unreferenced binaries, retaining unknown parent/avatar data.

`VaultSession::import_1pux_for_lifetime(plan, target, lifetime)` validates the
original admitted non-nil database lifetime and an open/writable existing target
before cloning or publishing. The synchronous `import_1pux` adapter is test-only
and captures the current lifetime before delegating to this complete body.
Groups/items/binaries publish once with one dirty/revision advance. Final snapshot errors restore
the previous database, dirty/revision/time, cache and pending file-reload
candidate. Successful publication still invalidates an older reload candidate.
It returns masked VaultState,
not import rows or binary bytes. Native synthetic tests cover save/reopen and
failure rollback. The API is exposed through the native command below.

`import_1pux_file({ sessionId, path, fileName?, targetGroupUuid?, progress? })` requires a
stable originating session ID and returns `{ state: VaultState, counts:
OnePuxCounts }` in camelCase. `commands/import.rs` validates session/writability/
target before I/O, reads at most 64 MiB into Zeroizing input in spawn_blocking,
prepares outside the session lock under one process-wide try-acquired parser
permit, then resolves the same ID/target and captured native lifetime again
for publication. Busy admission rejects before file I/O; the owned permit releases
on preparation success, error or unwind, including an abandoned async waiter. Local extensions cannot be overridden by fileName; document
URIs require the provider display name. Errors/join failures omit input contents.
Tab switching can complete into the parked origin; closing it rejects completion.
The source worker can outlive a close until it returns; no immediate worker
cancellation or I/O latency guarantee is claimed.

`vault.ts::importOnePux` captures the invocation session and publication epoch;
`io.ts::importOnePux` owns the picker/busy/latest-operation flow and calls it via
callInSession. The new `import-1pux` menu route captures the page view and selected
group before the existing desktop dialog or Android SAF. A stale/cancelled/
superseded picker never invokes import, and old completions cannot publish
feedback/busy state into a newer view. No archive bytes/rows/base64 attachments
go through the renderer; it receives masked state and counts only. Existing
1PIF remains a separate route. Browser demo rejects 1PUX before native picking.
Synthetic Node tests exercise production page/service paths and native worker/
registry tests exercise admission and stable completion; actual 1Password client
exports, desktop IPC/runtime dialog and Android provider execution still need
separate evidence.

`settings.ts::removeRemoteProfile` preserves the one-profile-per-transport
invariant before any credential-presence or persistence side effect. A missing
path, final profile or repeated removal leaves the existing stores and queue
unchanged. Successful deletion removes only that identity, preserves other
presence hints and chooses a same-protocol replacement when the active profile
was removed. Synthetic masked set_config tests exercise both protocols; they
do not establish actual provider or stored-credential deletion behavior.

Bitwarden imports accept plaintext only. Before reading items, the parser
validates `encrypted` and `passwordProtected`: true rejects with a plaintext
export instruction, present non-booleans reject as invalid, and false/absent
preserve legacy plaintext compatibility. Account-encrypted exports have the
same items envelope and must never be treated as decrypted credentials. Native
client exports still need separate verification; legacy linked fields are snapshots,
native multi-URI profiles are described above. This boundary does not implement
decryption. Bitwarden custom
labels use a source prefix and unique suffixes through `import/fields.rs` so
reserved/blank/duplicate labels retain their values without becoming native OTP
or plugin configuration. Missing/null labels use `Field`. 1PIF uses the same
allocator with its existing `1Password` prefix. KDBX save/reopen tests exercise
value/protection retention and native OTP/URL semantics.

`utils/clipboard.ts` serializes same-renderer writes/conditional clears and drains
already-started writes before an explicit clear. New copy/clear operations
invalidate previous ownership synchronously; stale queued text copies are skipped.
The queue starts idle work synchronously and recovers from rejection. It does not
order native binary-copy commands or other windows/processes. `lockVault` starts
`clearClipboard` and `vault.closeAll` together; closing/zeroizing sessions no
longer waits for platform clipboard completion. No IPC schema changes.

`copyText(text, afterCopy?)` retains its Promise<void> API; the optional hook
runs only for a completed current generation, including zero-second schedules
and unavailable renderer Web Crypto. `copySensitive` binds the lock hook to a
continuous active-id + vault-path view with temporary nonsecret observers. It
keeps them until `vault.closeAll(whenCurrent?)` revalidates that predicate inside
the topology queue. The Tauri `close_all_vaults` schema is unchanged. Explicit
lock remains unconditional; stale copy follow-ups do not invoke backend close.

Registrable-domain matching uses pinned `psl` 2.1.249 and `psl-types` rather than a
manual suffix subset. Private hosted tenants (github.io/blogspot.com/etc.),
wildcards and exceptions retain their true registrable boundaries. IP literals
and hosts with no registrable domain compare using their full host identities.
Only Domain accuracy with matchByRegistrableDomain enabled uses this lookup;
default/explicit Hostname/Exact rules and existing blocked/regex lists are unchanged.
The list is built into the binary: credential matching performs no network reads.
Review snapshot dependency updates with tenant, wildcard, exception and IP tests.

`util::url_host(&str) -> Option<String>` extracts the actual destination through
the existing url crate: userinfo is excluded, domains use canonical ASCII IDNA,
and IP literals use normalized addresses (IPv6 without brackets). Bare host:port
and protocol-relative URLs remain valid. Invalid authorities, internal whitespace
and ambiguous bare userinfo return None; there is no new DTO/IPC/dependency.
`util::url_authority` supplies that host plus an optional explicit numeric port.
Hostname (`blockDomainOnlyMatch`) compares both, including explicitly written
default ports; an omitted port stays None and no scheme default is invented.
Domain deliberately retains its looser host/site scope across different ports.
`match-url.ts` uses WHATWG URL validation and retains the same explicit port for
Hostname suggestions, canonical ASCII IDNA and bracketed IPv6 for URL rules.
The shared strict-JSON corpus under `tests/fixtures/url-authorities.json` covers
both parsers and actual suggested alt rules after synthetic KDBX reopen.
No public DTO/IPC/config/dependency changes are involved.

KPRPC `blockHostnameOnlyMatch` selects Exact: after host validation, the complete
URL strings must be identical, including scheme/path case/query/fragment/port.
Bridge preserves request and submit-URL case before calling the shared matcher;
only destination-host extraction performs case normalization.
Explicit regex allow and blocked lists retain their existing priority. The
renderer `match-url.ts::shortestMatchable` returns the original trimmed URL for
Exact suggestions; it never removes query/fragment or invents a scheme. There is
no new setting or IPC. Tests cover both host adapters after KDBX reopen and the
frontend suggestion value; native extension interoperability remains unverified.

`DatabaseSettingsPatch` uses `dto::de_nullable_patch` for historyMaxItems,
historyMaxSize, recycleBinEnabled and entryTemplatesGroup. Wire absence means
keep, explicit JSON null means reset, and a typed value means set. The generic
deserializer preserves outer Some for present null without accepting wrong
value types. Metadata-only and re-encryption paths consume the same DTO; normal
kdf/cipher/compression option semantics and the icon deserializer are unchanged.
Native wire/save/reopen regressions cover the boundary; constructing Some(None)
in Rust alone is not proof of the JSON IPC reset contract.

`general.escapeAction` maps MainWindow.EscAction to none/lock/minimize/
minimizeToTray/exit and defaults to lock in TS/Rust. Strict TS and native
normalization reject unknown values; old configs use the container default.
The desktop-only `perform_window_action` command receives the calling
WebviewWindow and a camelCase WindowAction enum, rejects non-main windows,
and accepts only minimize/minimizeToTray/exit. Lock uses the existing manual
lock/closeAll path. Explicit exit calls app.exit(0), preserving ExitRequested
and its native save/discard/cancel gate. Tray transitions share
minimize_main_to_tray with the close button, require a live tray/main window,
read lockOnMinimizeToTray at transition time, and restore visibility if the
lock event cannot be emitted. No credential or vault DTO is added.

# Tray preferences and native paths (verified25–30 subset)

GeneralSettings persists traySingleClickDefault/trayGrayIcon/trayShowOnlyIfTrayed
with false defaults and strict booleans. Native malformed fields use false; TS
normalization retains explicit fallback preferences for malformed partial input.
The non-serde TrayPreferences shape belongs to config/store.rs, outside the
settings-wire scanner; ConfigStore's narrow getter is available on every desktop
target and copies only those three flags, while tray_settings chooses platform-
specific native effects. tray_preferences_supported requires a live Windows tray. Appearance Window uses
the existing shared cards and disables unsupported desktop controls.

Windows-only Auto-Type focus, replay and clipboard helpers keep their platform-specific code on Linux with `cfg_attr(not(target_os = "windows"), allow(dead_code))`, so Clippy `-D warnings` can exercise the shared desktop cfg without treating defined-but-unused Windows hooks as portable dead code.

Windows click selection consumes exactly left-up or left-double according to
current flags. Grayscale preserves alpha and dimensions. A500ms observer admits
one queued main-thread reread; only successful native changes enter its cache.
prepare_hide reserves/displays recovery access; finish_hide releases it after
success or refusal. Existing startup, close, Show/Lock/Quit and lock-emit recovery
use this boundary. Native input and OS visibility are separate runtime evidence.

platform/autotype/paths.rs resolves DB_PATH/DIR/NAME/BASENAME/EXT,DOCDIR,APPDIR,
ENV_DIRSEP and Windows ENV_PROGRAMFILES_X86 as terminal literals. It borrows the
originating session.path, never storage credentials or a remote local mirror.
UrlUtil lexical directories omit the last separator, including Windows roots;
missing database paths yield empty values. Each compilation lazily captures its
executable directory and only ProgramFiles(x86), with Shell ProgramFiles fallback.
Controls, invalid Unicode and values over64KiB refuse; non-Windows ProgramFiles
refuses. No file, provider, generic environment, command or new IPC is introduced.
The existing windows-sys0.59 Shell feature is enabled; both locks stay unchanged.

Fixed25–30 composite evidence covers885 frontend tests (883/885 initially;673 affected checks pass with35 unchanged dependency-closure files retained),1316 native tests (1315/1316 initially; the original100ms URI oracle passes alone),ACL2,20 complete-production synthetic tray/path controls,132 real KeePassLib lexical projections and6 actual-component theme/width previews. Type/build/contracts, relevant fixtures and Clippy pass. Retained failures are not represented as a single green verify. Real Windows/WebView/tray/system-folder/input, Android/provider, full SprEngine and process erasure remain unverified.

## Screen-reader preference and observation

GeneralSettings.optimizeForScreenReader / native optimize_for_screen_reader defaults false. The TS normalizer accepts only boolean and preserves the caller fallback for missing/malformed input; native container defaults preserve older configs. It follows the existing general settings save/reload path. screen_reader_active accepts the injected main WebviewWindow only, returns Result<Option<bool>,String>, and reads one Windows SPI_GETSCREENREADER BOOL with flags0. Null means unsupported/failed observation, not false. No detected state is persisted. services/accessibility.ts combines the saved manual preference OR last successful observation while subscribed. These67–69 changes are developed, not yet batch-verified.

# Newer KDBX opening (70–72 development, unverified)

general.showDbOpenUnkVerDialog defaults true in TS/Rust, normalizes only actual
booleans with the caller fallback, and saves through the existing settings path.
Local and remote opening flush settings strictly before sending credentials.
The IPC argument/result shapes remain unchanged. open_file.rs captures owned
encrypted bytes and classifies the fixed version header before any keyfile/KDF
work. Only KDBX4 minor>1 needs approval; unsupported versions/signatures still
fail independently. AuthorizedOpenFile has private fields and is consumed by
prepare_local_open_captured / prepare_remote_open_captured without another read.
Internal prepare_* wrappers refuse newer versions instead of silently bypassing
the native policy. This admission does not normalize the stored database version,
add save support or force a read-only session. The locked writer accepts4.1 only.

commands/vault_open.rs owns native confirmation and OpenGuard. Session-end
signals are now platform-independent; active replacement/close/switch invalidates
an origin even after A→B→A. The command owner separately invalidates abandoned
work while worker views retain no credentials. Admission repeats after parse,
before mirror write and under the active mutex before adoption. A remote worker
owns its persistence permit through completion, returning it with its result so
the adoption phase stays serialized. No permit spans the user confirmation.
An already-started mirror write cannot be recalled by cancellation; the gate
stays owned through that write. A native dialog already shown can remain until
the user dismisses it after caller cancellation; its state contains no secrets.

VAULT_OPEN_CANCELLED: is recognized as a string or Error message by the shared
renderer helper. Welcome/LockScreen refund the attempt and show no password-error
feedback. DialogActivity counts overlapping modal lifetimes and moves its lease
into actual callbacks/workers, retaining the existing boolean focus-lock event.
Windows uses MessageBoxW with MB_DEFBUTTON2 because the installed dialog plugin
does not expose a default button. Non-Windows uses explicit decline/open/cancel
actions; platform default-focus behavior is still unverified.

This is development evidence only. Config round-trip, real disposable KDBX,
caller/worker abort, exact-byte mirror, existing credential fixtures, UI previews,
actual IPC/Windows/WebView/provider and full client semantics remain unverified.
Batches73–75 now connect external reload/remote refresh/merge to the same
version policy. Their new integration remains unverified; see the update below.

## Version-gated refresh, merge and reload (73–75 development, unverified)

reload_changed_vault now injects AppHandle; refresh_remote_vault and
merge_remote_vault inject AppHandle and ConfigStore. Renderer argument names
remain unchanged. services/vault.ts captures session ID/epoch before strict
flush(true), rechecks the epoch, then invokes. FileReloadResult.status gains
versionDeclined, a non-error automatic-reload refusal with no candidate token.
Only the exact native newer-version-declined result is remembered; cancellation
and dialog failure remain VAULT_OPEN_CANCELLED without password feedback.
Remote UI cancellation restores its captured conflict choice on the current view.

RemoteRead holds storage/key only. CapturedOpenFile is authorized before
prepare_remote_refresh/merge or prepare_file_reload_authorized copies secrets.
The captured bytes are parsed once and reused for the mirror/conflict base;
existing conditional-write conflict probes may read remote bytes independently.
Successful merge completion uses lifetime admission and the existing
complete_remote_merge stale-revision policy, acknowledging its uploaded base
without replacing newer edits. All new contract and runtime evidence is pending.

## Command URL confirmation development (76–78)

general.showCmdUriConfirmDialog maps UI.ShowCmdUriConfirmDialog with a true default in TypeScript and Rust. Existing open_entry_url is now async with the same uuid/sessionId arguments and {handled} result. URL_OPEN_CANCELLED is a silent terminal result. The service captures session/epoch and optional current-view admission before flush(true), then checks both before IPC and after its reply. The native command captures a resolved OperationOrigin and an active-end OpenOrigin; changes to source/lifetime/base or active ownership and URL policies refuse launch. compare only destination policy fields, not unrelated Auto-Type settings. The platform compile_entry_url compatibility wrapper keeps CompiledUrl unchanged; compile_entry_url_reviewed additionally returns optional field-independent executable metadata. All76–78 execution, old-config persistence and cross-platform evidence remain pending.

## Export post actions development (79–81)

database.exportPostOpen/exportPostShow map the official false defaults in TS/Rust, with strict TS boolean/caller fallback after raw spreads and native bool serde/container defaults. ConfigStore.export_post_preferences reads only two saved flags. Existing export_csv/export_xml/export_emergency_sheet become async with unchanged renderer arguments and a camelCase {postActionFailed:boolean} reply. services/vault.exportText owns strict settings flush, source epoch and optional view admission; EXPORT_CANCELLED is terminal and silent. A failed optional action does not turn a successful write into export failure. Tests/load/save/restart and current-body checks are pending.

## Scoped XML export (85–87 development, pending unified verification)

`database.exportParentGroups` is a strict persisted TS/Rust boolean, default
false. ConfigStore::export_parent_groups reads only this scalar. `export_xml`
accepts optional `XmlExportScope` tagged All/Group/Entries with camelCase names
and unknown-field refusal; omitted scope retains existing whole-database calls.
`vault.exportText` accepts scope only for XML, snapshots the UUID array before
any await and strictly flushes current settings before native admission.
`vault/scoped_export.rs` validates the scope and calls the vendor subset/PlainXml
APIs. All/root reuse complete export; subsets retain required current/history
resources and metadata with out-of-scope bookkeeping removed. See
`docs/SCOPED-XML-EXPORT.md` for exact scope, data and platform limits.

Scoped85–87 combined contract/config/native/frontend verification is complete
with retained failures and four test-only repairs. The exact receipt and limits
are in docs/SCOPED-XML-EXPORT-VERIFICATION.md; broader runtime/client TODOs stay open.
Group-properties201 development adds group-properties.ts DTO/patch copying and
GroupPropertiesDialog, with a keyed source/revision-bound draft in +page.svelte.
vault.getGroupProperties/updateGroupProperties are native-only; the page keeps
the existing reduced browser form. Requests capture explicit ID/epoch, token and
revision, flush settings strictly before mutation and reject old owners before
publication. UI sends only edited literal fields; untouched raw tags/dormant or
subsecond expiry survive. Canonical UTC and edited local calendar validation
refuse normalized dates. Full contract/visual acceptance remains delegated after
183–196; see docs/GROUP-PROPERTIES.md. No broad TODO is checked.

Auto-Type217 development (unverified): fixed official special keys now include
Insert/Clear/locks/system/menu keys, F1–F24, keypad digits/operators and official
PGUP/PGDN/BKSP/BS/DEL/INS aliases alongside existing names. Key execution uses
fallible platform mapping; complete planning and replay preflight refuse names
unavailable on that platform before input. No IPC/settings/KDBX schema change.
See docs/AUTO-TYPE-SPECIAL-KEYS.md for exact mappings and acceptance limits.

Group-previous-parent253–254 development adds optional VaultGroup.previousParentUuid / previous_parent_uuid, projecting existing nonsecret KDBX provenance and mapping the actual root to the virtual root. move_group_previous_parent({sessionId,uuid,expectedRevision,token})->EntryQuickEditResult takes no destination argument, re-resolves native provenance, shares writable origin/worker/persistence admission and returns changed1/exact next revision. The service checks expected parent/provenance and source publication/epoch before commit; browser cross-parent moves record their old parent. New raw/proxy page guards retain newer selection/reveal. Product/formatting/native/KDBX/official/actual-component acceptance is pending; see docs/GROUP-PREVIOUS-PARENT.md.

Group-search-menu255–256 development adds no IPC/config/KDBX schema. GroupSearchContext carries root, raw saved-search array, locale/capability, copied supported queries and fixed action IDs. onsearch(uuid,id,context) binds exact current source/catalog; page opens the existing captured group dialog or applies the existing supported profile. Group-source drafts retain root identity across native prevalidation, while dialog profile save remains allowed. Root tree selection stays null for an explicit root browse scope. Raw settings and page proxies are compared only at their respective boundaries. See docs/GROUP-SEARCH-MENU.md; later combined acceptance remains pending.

captures the existing topology generation before awaiting its offer and adds
equality to original admitted. All epoch/active/revision/caller, complete scope,
origin/delta/count/status and publication checks remain; no IPC or UI contract
changes. The original offer/ABA mutation failure and strict fixture are retained.
See docs/GROUP-SUBTREE-ACTIVITY-REPAIR.md; affected verification is delegated.

> Historical fixed 240–244 behavioral acceptance (2026-12-03) is recorded in
> docs/GROUP-TRANSFORM-REORDER-240-244-VERIFICATION.md. Its frozen evidence covers
> 1282 distinct frontend cases, 1498 exercised native cases plus two provider
> default opt-outs, ACL2, 20 command groups and 24 actual UI scenes/50 PNGs.
> The original full verify remains RED; the sole product build predates the
> later service activity and mover rollback repairs. Four missing fixture paths
> are integrated as exact sealed additions without replaying production changes.
> Current 245–256 combination verification, formatting and the final integration
> build remain assigned to the next unified milestone. Existing later development
> and TODO bytes are preserved; native WebView/OS/IME/provider/client limits remain.

> Bounded245–256 acceptance (2026-12-03) uses fixed ec0643cf/tree508dd1ba
> plus reviewed repairs, including integrated240. Later257+ source is excluded.
> The sole full verify stays RED;29 canonical stages were attempted,28 have
> final/supporting-source PASS and the sole historical build predates the
> subtree/ContextMenu repairs. Their final combination build is deferred.
> Coverage is1310 frontend,1507 fully exercised non-provider native plus ACL2,
> complete command24, official46 vectors/365 assertions, helper24/32 and
> actual-component16 scenes/50 passing PNGs with four manual inspections.
> Original v8 callback-absence timeouts retain RED/input/trace sources. Only
> two failed scenes rerun after real settings flush/tick; both controlled late
> ACK retirement oracles pass. Production guards and TODO bytes are retained.
> See docs/GROUP-BATCH-245-256-VERIFICATION.md for source mapping and limits.

Frozen245–256 subtree activity repair (bounded acceptance recorded): setGroupSubtreeExpanded
captures the existing topology generation before awaiting its offer and adds
equality to original admitted. All epoch/active/revision/caller, complete scope,
origin/delta/count/status and publication checks remain; no IPC or UI contract
changes. The original offer/ABA mutation failure and strict fixture are retained.
See docs/GROUP-SUBTREE-ACTIVITY-REPAIR.md. The affected63-file588-case continuation includes the original strict offer/ABA failure and passes; final build remains deferred.

Group-export257–258 development adds optional onexport(uuid,format,sourceRoot), exact xml|kdbx menu leaves and a separate Node exportSourceRoot. Page group drafts keep an optional sourceCurrent closure binding raw vault publication and page-root identity without raw/proxy comparison; existing session/view/epoch checks remain. Both export dialogs accept optional initialScope all|group, default all; group requests start at group with no unrelated selected entries. Existing XML/KDBX IPC, settings and schema are unchanged. See docs/GROUP-EXPORT-MENU.md; assembled acceptance is pending and separate from frozen245–256.

Export activity guard259 (static discovery, unverified): vault.exportText and
vault.exportKdbx also capture the existing topologyRevision before any await and
require that generation in their original admitted predicates. Initial,
strict-flush and native-reply checks retain epoch, active ID and caller guards;
scope copying, explicit session addressing, return contract and KDBX outputKey
finally cleanup are unchanged. No IPC/config/native/UI contract changes. This
later257–259 scope is excluded from frozen245–256 acceptance. See
docs/GROUP-EXPORT-ACTIVITY-GUARD.md; direct export verification remains pending.

Development260 exposes optional VaultEntry.previousParentUuid from native KDBX provenance, with the actual root mapped to root. move_entries_previous_parent({sessionId, uuids, expectedRevision, token}) returns EntryQuickEditResult after one complete candidate, derives destinations natively and reuses entry_quick_edit_offer authorization. Nonempty deduplicated selections are capped at10,000, metadata membership at100,000 groups/current entries; all targets must qualify. Source/target recycle bins refuse. See docs/ENTRY-PREVIOUS-PARENT.md; product/KDBX/command acceptance is pending.

Development261–262 wires entry-previous-parent.ts, vault.moveEntriesPreviousParent(uuids, revision, whenCurrent?) and the exact entry-move-previous-parent Page leaf to native260. It captures raw publication/epoch/topology and requires offer, strict settings flush, exact writable next-revision/changed reply plus complete unchanged group/unselected ownership and planned outgoing provenance. Captured menu IDs and independent raw-source/Page-proxy closure survive menu close without reading later selection. Browser/mobile refuse. See docs/ENTRY-PREVIOUS-PARENT-INTEGRATION.md; unified257–262 acceptance is pending.

Entry-database-order263–264 is local display state only: no persisted settings, native command, Vault DTO or content mutation. Exact toggle-database-order carries captured raw-source closure plus Page-root/view/epoch/mode; column/direction are retained for restoring sorted display. EntryTable now accepts sortCol:string|null. Saved order retains current filter/group/entry sequence and selection/search behavior. See docs/ENTRY-DATABASE-ORDER.md; delegated verification remains pending.

Entry-rearrange265 development adds source-bound native reorder_entries and EntryReorder, exact stable top/up/down/bottom algorithms and clean boundary no-ops. Native parent/order are never supplied by renderer; raw complete-tree ownership precedes candidate cloning and existing complete publication/rollback. The already patched group.rs provides raw Group::parent_id and bounded GroupMut::reorder_entries; only that provenance section/hash is reconstructed. Root performs static review/integration, the sole verifier owns all product/formatting/native/KDBX/official checks in the next combined batch. No TODO is closed. See docs/ENTRY-REARRANGE.md.

Entry-rearrange266–267 integration adds EntryReorder and metadata-only entry-reorder.ts, vault.reorderEntries(uuids,movement,revision,whenCurrent), exact returned complete-order/provenance validation, source/view/epoch/revision/mode-bound Page menu capture and enabled ancestor/direct-leaf dispatch. Sorted mode asks for deactivation and returns before IPC; accepted database order needs another action. Existing exclusive pending/disposal/view cleanup is shared with previous-parent. Current selection/browse/search are preserved at exact-publication completion. The compact entry-rearrange cascade replaces262 standalone previous-parent with four fixed directions plus its independent separated leaf. Product/formatter/actual-render/native/KDBX/official acceptance is delegated with257–267; no TODO is closed. See docs/ENTRY-REARRANGE-INTEGRATION.md and docs/ENTRY-REARRANGE-LAYOUT.md.

Entry-rearrange nil-bin compatibility: official PwDatabase initializes RecycleBinUuid to PwUuid.Zero and its KDBX writer emits the value; vendor XML conversion preserves Some(nil). New native reorder treats only the nil identity as absent before validating a configured bin, so ordinary entries in a database without an assigned bin remain eligible. It does not change shared helpers, metadata, actual-bin/source guards or candidate publication. This static development correction and the nil/absent/nonnil-missing/native/KDBX vectors remain delegated with257–267. See docs/ENTRY-REARRANGE.md; no TODO is closed.

Entry-move-group268 development adds commands/entry_move_group.rs and vault/entry_move_group.rs, connecting move_entries_to_group({sessionId,uuids,groupUuid,expectedRevision,token})->EntryQuickEditResult. It reuses source offer/writable origin/worker/persistence and existing raw parent access, validates complete bounded metadata, skips same-parent members and appends effective moves in captured row order with old-parent provenance and one location time. Root is supported; bin/source refusal and nil-unassigned compatibility are explicit. One candidate publishes once; all-no-op retains dirty/revision. Product/formatter/native/KDBX/official acceptance is delegated with the later combined batch; no TODO is closed. See docs/ENTRY-MOVE-GROUP.md.

Entry-move-group270 integration adds metadata-only entry-move-group.ts and vault.moveEntriesToGroup(uuids,groupUuid,revision,whenCurrent?). It deduplicates captured selection order, skips current-parent members, preserves remaining source order and appends effective moves to the exact target. Offer/strict-flush/IPC/reply bind raw publication/root/epoch/topology/writable revision; complete returned identity/parent/bin/group-provenance/child-order/entry-order and moved previous-parent checks precede publication. Target display names4KiB, full paths16KiB and total8MiB bound preparation; all targets remain searchable despite100-item display. Service/native/product/official acceptance remains delegated. See docs/ENTRY-MOVE-GROUP-INTEGRATION.md.

Entry-move-group271 Page adds the keyed captured chooser draft with copied targets and reactive local busy/error status. The exact enabled entry-rearrange/direct entry-move-to-group leaf repeats current root/raw source/view/epoch/revision admission. New chooser surface joins existing shortcut registry and view/disposal cleanup; idle stale sources retire, while all busy mutation boundaries independently refuse old owners. It shares the existing pending entry rearrangement slot, source-bound service/native transaction and exact raw-publication completion, refreshing current selected entry while retaining selection IDs/browse/search. Nine bilingual keys cover chooser,100-match display notice,empty names and preparation refusal. Page style bytes remain unchanged. Product/type/build/actual UI/native acceptance remains delegated. See docs/ENTRY-MOVE-GROUP-INTEGRATION.md.

Entry-parent-navigation272 shares metadata-only entry-parent-navigation.ts and captured Page owner across Ctrl+G, tree locate button and new273 Search/direct locate-entry-parent. Raw publication/root/entry UUID/revision/view/epoch are captured; exact parent/leaf authorization and busy/reload/close/surface guards precede navigation. Root maps to selectedGroup=null with explicitroot browse; readonly/bin/browser navigation is supported without IPC/data writes. Generation/source/selection/query/browse guards protect delayed reveal from newer work and disposal. Existing search/advanced query and entry selection remain; Page CSS unchanged. Product/actual UI/formatter acceptance remains delegated separately from frozen257–271. See docs/ENTRY-PARENT-NAVIGATION.md.

Group-menu settings ACK fixture boundary: updateGeneral(savedSearches) schedules120ms persistence; successful normalization publishes a new array/context and correctly retires an open captured menu. UI oracles that require an unchanged catalog must await the actual previewSettings.flush(true) plus Svelte tick, rather than two rAF alone. Two frozen245–256 failures pass that affected synchronization continuation and independently controlled held/released real synthetic set_config ACK retirement; production guards/old assertions and original RED traces stay intact. The precise v8 closing event remains untraced. Preparation-only record docs/GROUP-MENU-SETTINGS-ACK-FIXTURE-REPAIR.md is historical; executed hashes/limits are in docs/GROUP-BATCH-245-256-VERIFICATION.md. Root did no product rerun.

Expiry-find274 development adds vault/expiry_find.rs and the fixed main-only find_expiry_entries({sessionId,revision,requestId,range})->NativeAdvancedSearchResult{revision,entryIds} in commands/advanced_search.rs/lib.rs. Nine ranges use captured UTC AddDays/clamped calendar months then local target-day23:59:59, past<=now/future>now, inherited searching and exact current Title<TAN> exclusion; bin eligibility follows actual searching. Complete iterative bounded raw identity/parent/reachability checks return no partial IDs, no content/time/history/revision/save changes. The existing advanced-search caller/cancel slot and active-end/lifetime/revision guards are shared; Page will make filters exclusive. Local-time ambiguity/overflow refuses. Root performs static review/commits/cherry-pick only, sole verifier owns next batch after frozen257–273. See docs/ENTRY-EXPIRY-FIND.md; no TODO is closed.

Expiry-find275 integration adds typed utils/expiry-find.ts, strict complete ID copying/browser calendar demo and vault.findExpiry(range,revision,requestId,whenCurrent?). Raw publication/root/active epoch/topology/revision checks bracket IPC without any database write or settings mutation. Page captures raw filter owners in a closure across the toolbar proxy, then authorizes Search/expiry/directleaf before exclusive whole-database IDs; locally reactive pending/error status reuses toolbar filter/clear and EntryTable pending. Effect cleanup cancels exact retired requests, including explicit clears/new ranges; source/view/revision/busy/filter changes refuse old results and focus. New owners retain no previous-view chain. Explicit tree/search changes clear expiry; Ctrl+G parent reveal retains global results. Both date paths bound1–9999; JS ambiguity remains a browser-only difference. Page CSS bytes remain unchanged. See docs/ENTRY-EXPIRY-FIND.md;276 layout and later combined product/formatter/native/official/actual-UI acceptance remain pending outside frozen257–273.

Grouped-entry278 integration adds metadata-only utils/entry-grouped-menu.ts fixed path/unique enabled ancestor/directterminal authorization and captured Page Copy/Auto-Type admission. Entry menu captures raw vault/root/session/epoch/revision plus primary UUID, Set identity/version and copied IDs in a closure; replacements/member changes/user selection generations/busy/reload/close/disposal refuse old source. canCopyValues and canTcato supplement existing availability, advanced visibility/OTP/HOTP-readonly flags; terminal handlers/native workers/clipboard lifetimes stay the execution owners. Two localized copy/default-sequence labels and unchanged Page CSS preserve compact style. Layout277 owns menu-builder/doc; Root owns helper/Page/locales/sharedrefs, product/formatter/actual-component checks remain sole-verifier next batch after frozen257–273. See docs/ENTRY-GROUPED-MENU-ACTIONS.md; no TODO is closed. Browser copy uses current display-index primary/group membership, preserving opaque demo IDs without relaxing native mutation UUID gates.

EntryMenuInput277 adds optional canCopyValues=true and canTcato=isDesktop; copy leaves combine the new flag with prior value/platform availability, TCATO combines native availability with its independent flag. Fixed entry-copy-values and entry-autotype-menu parents disable iff all direct children disable; no IPC/config schema changes. See docs/ENTRY-CONTEXT-COMPACT-LAYOUT.md.

ExpiryFindMembership279 exposes only root and readonly entry→group ownership for complete result copying. Browser-only context accepts bounded nonempty/control-free opaque IDs and refuses duplicate/sparse/wrong-parent or oversized scopes; no DTO, command or native mutation contract changes. UTC/local day-end year overflow outside1–9999 refuses. See docs/ENTRY-EXPIRY-BROWSER-IDS.md.

EntryMetadataFindContext contains root plus independently nullable lastModified/large/historyCount reports; each report carries a fixed kind, readonly ID set and ordinal rank map. Exact whole-second UTC dates (missing/legacy unknown last), complete safe-integer sizes and complete native uint32 history counts sort descending with stable preorder ties. Modification/size include every current entry; historyCount includes only entries with positive counts, including recycled/search-disabled/expired/TAN entries. Missing/malformed counts disable only history lookup. No historical payloads, IPC, config or schema changes are needed. See docs/ENTRY-HISTORY-COUNT-FIND.md for the enhancement and separate official event-timeline boundary.

Metadata-find281 Page captures raw publication/root/session/epoch/revision and filter/report owners in closures; view owners copy only IDs/ranks and retain no prior view chain. Busy/reload/close/source/filter changes retire results, missing rows refuse whole mapping and late focus cannot override navigation. Opening writes no config/database; report overrides list grouping/favorite/column/database sort locally. See docs/ENTRY-METADATA-FIND-VIEW.md.

ToolbarMenuInput282 adds canFindLastModified=false, canFindLargeEntries=false and selectedEntryReport=null (lastModified|large|null). Exact leaves combine canSearch/busy with their own capabilities and check only their kind; readonly metadata availability is independent. No IPC/config schema change.

Duplicate-password-find287 development adds vault/duplicate_password_find.rs and main-only find_duplicate_passwords({sessionId,revision,requestId})->DuplicatePasswordFindResult{revision,groups}. Complete iterative raw identity/parent/reachability checks precede password reads; inherited searching admits current entries including searching-enabled bin descendants, empty expanded values are excluded, TAN/quality/expiry are not extra filters. The existing bounded pure resolver supplies standard/custom/URL/REF expansion with its current bin-target safety and unsupported-placeholder limits; this is not full official NonActive Spr parity. SHA256 keys use stable boxed zeroizing allocations, values stay zeroizing and no hashes/passwords leave Rust. Groups descend by size with deterministic first-preorder ties, preserving member preorder. Shared caller-drop cancellation/active-end/lifetime/revision guards apply; no vault write. Native/product/formatter/official acceptance is deferred to the sole verifier after frozen274–286; no TODO is closed. See docs/DUPLICATE-PASSWORD-FIND.md.

Duplicate-password-find288 integration adds typed duplicate-password-find.ts and vault.findDuplicatePasswords(revision,requestId,whenCurrent?). Complete native UUID topology/searching/preorder capture validates revision, dense nonempty groups of at least2, descending size, deterministic first-member ties, ascending member preorder and global unique membership before publishing copied IDs. Raw service publication/root/epoch/topology/active/revision plus Page source/view/filter-owner guards bracket IPC. Page shares exclusive report/expiry/tag/search cleanup, request cancellation and optional focus ownership; a local raw reactive report getter publishes results and pending/error state without blocking development UI. Existing DisplayRow group separators carry only localized group number/count, preserve native group/member order and entry interactions; ordinary columns remain authoritative. Metadata report columns/temporary widths retain their own kinds; duplicate reports display no saved sort arrow. Browser preview has no password-comparison fallback. Page CSS is byte-identical. Product/formatter/native/actual UI/official verification is deferred after frozen274–286; no TODO is closed. See docs/DUPLICATE-PASSWORD-FIND.md.

Password-quality-find293 command find_password_quality({sessionId,revision,requestId})->{revision,model:"secpivot-pattern-v1",rows:[{entryId,quality}]} returns only metadata, integer0..4096, ascending with preorder ties. Entire raw topology/searching/quality-enabled/exact TAN/nonempty-expanded admission precedes output; no mutation or browser fallback. Active-end/lifetime/revision/caller cancellation and fixed shared budgets apply. Full official score/NonActive semantics remain open; see docs/PASSWORD-QUALITY-FIND.md.

Password-quality-find294 client model literal secpivot-pattern-v1 and rows(entryId,quality) align with native command; helper rejects sparse/duplicate/foreign/quality-optout/TAN/nonsearchable/model/revision/0..4096 score/order defects before returning copied Sets/Maps. Empty expanded entries may be absent and cannot be inferred from public metadata. Service returns fresh validated rows with exact source ownership; browser refuses. See docs/PASSWORD-QUALITY-FIND.md.

Password-quality-find295 menu input adds optional canFindPasswordQuality(defaultfalse) and selectedEntryReport quality. The direct Search/find-password-quality leaf shares !canSearch||busy||!capability with shield/check and exact selected state. Page must authorize the unique enabled ancestor/direct leaf from the captured source; see docs/PASSWORD-QUALITY-FIND-MENU.md.

Entry-filter-generation296 repair binds captured Find targets to an independent raw Page owner. Every actual input, group gesture, filter enter/clear/retirement and relevant browse/lifecycle transition replaces it; return to equal text/group/query values never reauthorizes old captured menus. Original exact source/root/session/epoch/revision and value comparisons remain. No IPC/schema changes. Runtime affected continuation remains pending; see docs/ENTRY-FILTER-GENERATION-REPAIR.md.

Password-quality-find297 Page accepts fixed-model strict copied quality rows only while its raw source/report/view/epoch/revision is current. Dedicated filter-owner renewal retires captured menus on entry, and async stale/refusal cannot publish rows. The report-only quality-estimate column is nonpersisted/nonsortable with local30..400 width; aggregate score cells never enter entropy/vault/config fields. Exact request retirement reuses cancel_advanced_search. See docs/PASSWORD-QUALITY-FIND.md.

Entry-table-narrow-layout298 readableAutoEntryGrid(columns,clientWidth) uses public column IDs only and returns null for empty/nonpositive/nonfinite width. Floors are display-only, independent of saved widths/cell values; constrained equal allocation preserves remaining space and existing34/70px fixed columns. EntryTableColumn.hint optional<=2048/nonblank/noASCII-control string appends to existing header action title; invalid/absent keeps original action. No config/vault/native schema change. See docs/ENTRY-TABLE-NARROW-COLUMN-LAYOUT.md.

Password-find-passive299 report expansion adds uppercase UUID and raw parent name/notes/dot path, excluding root ancestor except root-owned entries. Optional internal metadata context differentiates report NonActive development from ordinary Deref mode. Nil/cyclic/missing/100000-ancestor/64KiB path checks and shared recursion/cancel budgets reject entire reports. No DTO or state mutation. See docs/PASSWORD-FIND-PASSIVE-VALUES.md.

Password-find-passive300 supports report-only DT/DT_UTC(14), DB_PATH/DIR/NAME/BASENAME/EXT/DOCDIR and APPDIR/ENV_DIRSEP/Windows ENV_PROGRAMFILES_X86. Database projection is lexical and borrows current session.path until first zeroizing copy, without I/O/normalization/URL decode. One lazy captured instant supplies whole-finder date values; process paths cache lazily. Raw64KiB/shared budgets/cancel/recursion apply. NonWindows ProgramFiles token retains explicit refusal. No result/schema changes; see docs/PASSWORD-FIND-PASSIVE-VALUES.md.

Password-find-passive301 recognizes report-only %NAME% through bounded native per-key lazy lookup/cache, with literal missing/invalid names and recursive current-entry values. No environment/key/value DTO, persistence or renderer field is added. Native case/Unicode/refusal and cooperative capture limits are explicit in docs/PASSWORD-FIND-PASSIVE-VALUES.md.

Password-find-passive302 removes balanced {C:...} comments in report-only compile paths including recursive field/REF/metadata/environment values, without any result/schema/setting changes. Nested/Unicode/malformed text behavior and existing resolver limits are documented in docs/PASSWORD-FIND-PASSIVE-VALUES.md.

Password-find-passive304 expands report-only T-CONV with original-source delimiter ownership, recursive supplied parameters, raw/unknown identity and fewer-than-two removal. Shared pure case/Base64/hex/URI converter adds no command/result/schema/UI change. Malformed delimiter syntax and invalid Unicode decode refuse whole report; full official stage-order/culture differences stay explicit.

Password-find-passive305 recursively compiles original-source replacement parameters, supports omitted replacement and extra-parameter compilation, and refuses complete reports on malformed/unsupported/resource failure. Pure replacement shares existing .NET group-number translation and bounded syntax; native result/schema/settings remain unchanged.

Password-find-passive308 adds known BASE/BASE:* empty report values without copying the entry URL/password or adding DTO/context settings. Report constructors have no override parent string; native exact nesting/ordinary Deref evidence is queued after frozen287–307.

Password-report309 preserves duplicate/quality DTOs and error prefixes while sharing full raw-ID/parent/reachability/searching/preorder capture. Source checks remain caller-owned and no password is read before complete topology acceptance. See docs/PASSWORD-FIND-TOPOLOGY.md.

Similar-password310 IPC accepts fixed pairs/clusters mode plus sessionId/revision/requestId, returning revision/mode/pairs/clusters with only canonical IDs, f32 similarities, cluster centrality and exact above90/70/50 counts. Inactive result array stays empty. Equal/empty/TAN/searching rules, deterministic ties and whole-result resource refusal are documented in docs/SIMILAR-PASSWORD-FIND.md.

Similar-password311 adds typed metadata-only utils/similar-password-find.ts and vault.findSimilarPasswords(mode,revision,requestId,whenCurrent?). Raw source/session/epoch/topology/revision and optional Page ownership bracket IPC; complete public identity/search/TAN capture plus dense/order/f32/threshold/reciprocal-edge checks copy only explicit IDs and aggregates. Expanded emptiness/full centrality are not inferred from metadata. Menu/UI and delegated acceptance remain subsequent work outside frozen287–307; see docs/SIMILAR-PASSWORD-FIND.md.

Similar-report312 adds copied SimilarPasswordReport membership/rank and repeated pair/center/member DisplayRows with occurrence IDs and one source-owned aggregate reportValue. EntryTable uses occurrence identity for keys/ARIA/group labels, deduplicates UUID dereference queries and retains actual entry actions. Existing separator/cell CSS bytes stay unchanged; Page/menu/temporary-column and delegated assembled acceptance follow outside frozen287–307. See docs/SIMILAR-PASSWORD-FIND-ROWS.md.

Similar-report313 integrates layout sourcef69c9c47 using cherry-pick -x. Two fixed direct Search leaves follow quality and precede tags, with independent canFindSimilarPasswords=false default, checked/check icons and similarPairs/similarClusters selected kinds. Ten bilingual keys label pairs/clusters/status/threshold counts and the temporary similarity column/center. Existing ContextMenu primitives and CSS metrics stay unchanged; Root owns exact source-bound Page dispatch and repeated-row integration. Static layout/document review only, assembled actual UI/formatter/product acceptance remains sole-verifier outside frozen287–307. See docs/SIMILAR-PASSWORD-FIND-MENU.md.

Similar-report314 connects both exact native Search leaves to a captured Page report with source/view/epoch/revision/filter ownership, per-request cancellation, local reactive status and guarded publication/focus. Current unique entries feed repeated pair/overlapping-center/member rows; the existing110px temporary30–400 column shows localized two-decimal f32 percentages or center labels, without saved layout/sort changes. Cluster threshold counts and all members enhance the official center summary. Page CSS stays unchanged; assembled product/formatter/selection/actual-UI/official acceptance remains sole-verifier outside frozen287–307. See docs/SIMILAR-PASSWORD-FIND-VIEW.md; no TODO is closed.

Similar-report316 adds a complete bounded occurrence context and source-owned physical-range selection. EntryTable forwards row IDs through click/context/Enter/accessibility paths; Page captures report/context/selection identity and deduplicates actual UUIDs for Shift ranges, refusing stale anchors. Existing entry actions and CSS bytes remain; context group IDs prepare subsequent menu selection. Actual assembled/formatter/interaction evidence is delegated outside frozen287–307. See docs/SIMILAR-PASSWORD-OCCURRENCE-SELECTION.md; no TODO is closed.

Similar-report317 integrates layout source7396e221 using cherry-pick -x. Optional similarPasswordGroupCount defaults0; only safe integer2..2000 shows the unique direct select-similar-password-group leaf adjacent to duplicate-group selection, with existingcheck icon and bilingualcount. Selection has no writable/native requirement; Root supplies captured occurrence/source/selection plans. Existing CSS/primitives/metrics remain; product/actual-UI/formatter acceptance stays sole-verifier outside frozen287–307. See docs/SIMILAR-PASSWORD-GROUP-SELECTION-MENU.md.

Similar-report318 connects the exact clicked occurrence group to a closure-held entry-menu plan. Exact raw report/context/rows/source/view/epoch/revision plus menu generation and selection Set/version/primary are repeated before unique enabled direct-leaf admission. Other/manual/foreign menus retire the old generation; synchronous after-close dispatch remains valid. Complete2–2000 visible unique IDs select the current pair/cluster, retain primary and clear range anchors without write/IPC/secret reads. Page CSS is unchanged; combined actual-UI/formatter/ABA acceptance stays sole-verifier outside frozen287–307. See docs/SIMILAR-PASSWORD-GROUP-SELECTION.md.

Expiry-fixture319 integrates sole-verifier sourcee743db28 using cherry-pick -x: actual expiry lib tests and complete command/window injection retain nine native groups and old11+expiry7 command groups. Bounded274–286 execution is sealed separately; script/fixture dependencies for newer duplicate/quality/similarity command modules require the assigned independent repair before later assembled acceptance. Current development is not validated by old-source PASS. See docs/ENTRY-BATCH-274-286-VERIFICATION.md.

The current native-advanced-search fixture accepts the exact six-command
composition with duplicate/quality and seven-command composition with similarity.
It injects the complete actual command module and complete report DTO declarations,
retaining serde casing and fixed request/caller ownership. The original18 groups
remain unchanged; seven additional report groups use observed synthetic domain
seams. Counts are source preparation until sole-verifier execution. See
docs/NATIVE-ADVANCED-SEARCH-COMMAND-FIXTURE-REPAIR.md for source-bound limits.

Native file import progress uses repository-owned ImportProgress:CommandArg
for locked Tauri2.11.5. Its optional JavaScriptChannelId accepts missing/null
and binds valid IDs to the invoking WebView; invalid input returns fixed
IMPORT_PROGRESS_INVALID without reflection. It is the first native argument
to own cleanup when later decoding refuses. Option<Channel<T>> is not a
deserializable argument in this lock. See docs/NATIVE-IMPORT-PROGRESS-ARGUMENT.md;
actual generated-argument acceptance remains sole-verifier next308+ batch.

Toolbar menu grouping and default dividers (development): TS
`DEFAULT_TOOLBAR_SEPARATORS` is `toggleDetail`, `expiredEntries`,
`clearHistory`, `exportMenu`; `DEFAULT_TOOLBAR_FULL_ORDER` moves `clearHistory`
after `exportMenu`; `DEFAULT_TOOLBAR_FULL_SEPARATORS` is `saveAs`,
`toggleDetail`, `expiredEntries`, `exportMenu`, `dbSettings`, `appSettings`,
`moreMenu`. TS `normalizeToolbarFullSeparators` and Rust
`normalize_toolbar_full_separators` are pure sanitize/dedup filters. Frontend
`normalizeSettings` and Rust `normalize_config` migrate the untouched legacy
pair once: when the stored full order is missing/empty or is exactly the legacy
default order and the stored separator list is exactly `["saveAs"]`, both the
order and separators become the new grouped defaults (idempotent afterwards).
`toolbarDividerMigrationDone`/`toolbar_divider_migration_done` is the persisted
one-shot marker: old configs omit it and deserialize it as `false`, while every
normalized result writes `true`, so an explicit list that sanitizes to
`["saveAs"]` is not promoted on a later pass or restart.
Any other stored list — including explicit `["saveAs"]` with a current/custom
order, `[]`, or lists containing unknown, duplicate, or non-string entries —
stays explicit and is never overwritten; normalization filters those entries
without promoting the sanitized result to an untouched legacy default.
Missing/non-array frontend separator input yields `[]`. Rust
`default_toolbar_separators()`/`default_toolbar_full_separators()`
and the `GeneralSettings` default initializer match TS. `buildToolbarMenuItems`
canonical top-level order is now search/view → (folded new/save) toolbar-new-entry/toolbar-save →
save-as/save-to-remote → security-report/similar-passwords/hibp-check/expired-entries/large-entries/database-changes →
import/export → clear-history/custom-icons/database-maintenance → lock/db-settings/settings.
`groupToolbarMenuItems` derives `separatorBefore` from those groups after pin
filtering, and `toolbarOrder` remains API-compatible but no longer re-ranks
overflow items. `toolbarDividerMigrationDone` is the persisted one-shot marker;
legacy configs omit it and normalized results always write `true`. See
docs/SETTINGS-TOOLBAR-GROUPING.md.

KeePass proxy settings align `AceIntegration.ProxyType/ProxyAddress/ProxyPort/
ProxyAuthType/ProxyUserName/ProxyPassword` with
`AppConfig.integration.proxy` (`ProxySettings`): TS/Rust fields `mode`
(`none|system|manual`, default `system`), `address`, `port` (string),
`authType` (`none|default|manual|auto`, default `auto`), `userName`, and
`password` (masked over IPC). Rust `normalize_proxy_settings` lowercases/clamps
mode/auth identifiers, trims address/port/user, and preserves password bytes;
TS `normalizeProxySettings` matches. Persistence uses
`platform::remote_secret::{store,load}` with field key
`proxy-v1/<sha256(canonical data_dir)>/password`; `ConfigStore` decrypts on
load, encrypts on write, clears password in `get_masked`/`set` echo and
`withoutSecrets`, keeps the stored password when the incoming one is empty,
and resets unreadable state after save/clear. New commands
`proxy_secret_present() -> {saved,unreadable}` and `clear_proxy_secret()` are
registered; `proxy_settings()` is backend-only. `src-tauri/src/net.rs` owns
`ProxyPlan` (`Direct`, `System{auth}`, `Explicit{url,auth}`), `proxy_plan`,
`manual_proxy_url`, `resolve_proxy_auth`, Windows WinINET
`system_proxy_url`/`parse_proxy_server`, `apply_proxy_to_builder` and
`apply_proxy_to_blocking_builder`; plan Debug redacts the password and cache
keys use its SHA-256 digest. Favicon and HIBP clients and S3/WebDAV
`make_storage`/`list_objects_async`/`shared_blocking_client` consume the plan;
blocking clients are cached per plan key and leaked once to keep their runtime
alive. None disables proxies, manual invalid/empty address falls back to
system, Auto resolves to manual/default, manual nonempty credentials use Basic;
OS default credentials/NTLM and non-Windows explicit credentials on detected
system proxies are documented limitations. See docs/KEEPASS-PROXY-SETTINGS.md.
