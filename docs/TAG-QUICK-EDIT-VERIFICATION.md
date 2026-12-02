# Tag views, old history and entry quick edits verification

Scope: the assembled 166–182 source from baseline `70ee1c3ac6c39a0dcc7895e68956412592d16795` through repaired verifier HEAD `2ced7428177c2dc51c9c476984946fe4e50c4b45`, with synthetic verification fixtures. Later 183+ work is excluded. The 153–165 acceptance in `SEARCH-TAG-MENU-VERIFICATION.md` remains historical and unchanged.

Status: bounded composite acceptance is complete. All 28 canonical stages have passing current-source or reviewed dependency-closure evidence. Coverage includes 1,158 distinct frontend cases, 1,443 fully exercised non-provider native cases plus two Android ACL cases, eight complete-command cases, 47 KeePass specialized cases, 13 direct official comparisons plus 27 actual official policy vectors, and 20 actual-component scenes/140 PNGs with four manual inspections. The only complete `npm run verify` remains red; original failures and affected continuations stay separate. No broad TODO is checked.

## Frozen source and immutable evidence

Evidence root: `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification`.

| Snapshot                                      | Freeze SHA-256                                                     | Purpose                                                     |
| --------------------------------------------- | ------------------------------------------------------------------ | ----------------------------------------------------------- |
| `tag-quick-edit-166-182-gate-20261202-v1`     | `7f08a9c3ed239a1164b5d093f4cf1b5ac5d0e4041fb525b90861d0b3ea4db14c` | Initial 1,067-file source; the only complete verify attempt |
| `tag-quick-edit-166-182-affected-20261202-v1` | `65c0339ef35992418cad3e57d407688ad4a58061f9f2cc9bfda53d25ad9043f6` | Eight affected frontend fixture files and formatting        |
| `tag-quick-edit-166-182-affected-20261202-v2` | `5e0e396fb8b107348bad674909c4890f470ddf856a44893c6a0a865c3b9d0820` | Escape/menu pending-operation fixture roots                 |
| `tag-quick-edit-166-182-affected-20261202-v4` | `db683be93dd65aa15849e3f0b26ae71265a471fccc19928efab1f84d21bbbd62` | Repaired real-Tokio queued-command scheduling fixture       |

Each receipt identifies its command, exact snapshot, timestamps, exit status, output SHA-256, source drift, offline Cargo and default-off live credential/clipboard settings. Preparation-only versions are not passing product evidence. Successful coverage is reused only through matching source or an explicitly recorded dependency closure; failed and unvisited stages have separate continuations. There is no second complete `npm run verify`.

The assembled repair snapshot is `tag-quick-edit-166-182-affected-20261202-v5`, 1,071 source files, freeze SHA-256 `ce13d9fe346d2d7838b30c4f38ff8147a89499635fcd3bbdc5eb46d6a33b5536`. Source repair cherry-picks are `4f819fe9` (footer), `d6f7990b` (Clippy) and `2ced7428` (history indices). The verifier preserves the earlier two direct retention tests and rebuilds the actual mod.rs patch section/hash. All 60 original/current/reconstructed package files match; the other 50 upstream files and unaffected patch sections are byte-preserved.

## First failures and affected continuation

The single original verify log has SHA-256 `900e8bcfb230c95c464329e947c8f54c62943d8fd3dca87474bd2ea7700526b4`. Provenance, tldts, formatting, Svelte types, contracts and production Vite build passed before frontend stopped the gate. Frontend ran 1,158 cases: 1,134 passed and 24 obsolete fixtures failed.

Eight affected files then ran 68 tests: 61 passed and seven still lacked two pending-operation roots. The two corrected files subsequently passed all 29 cases. These overlap, rather than add to the distinct count: all 1,158 frontend cases have composite passing evidence for the corresponding source. The original failures remain intact.

All initially unvisited canonical stages were then attempted serially. The maintenance command fixture passed seven of eight before its queue oracle timed out. Saturating the only blocking thread before persistence acquisition prevented acquisition itself. The corrected synthetic runtime hook lets the actual async acquisition finish first, starts an acknowledged blocker, then queues the actual command worker behind it. The production command and gate bodies are unchanged. Affected-v4 passed all eight command cases; log SHA-256 `7e194052b0895f2d3099baf4a7d9db0cdf762691acee59fd0991f3188de4b852`.

The first ordinary native run passed 1,441, failed four and ignored three. Log SHA-256: `7f8f6a826657f9614457eb03c8edb6cfa1d32d3f52a628ad044da007cb8a2f8b`. Three failures were incorrect history-admission oracles: tracked prior versions and `History::from_entries` remove nested history containers. Tests now compare complete raw admitted Entry bodies after that boundary. They do not excuse changes made by maintenance.

The fourth native failure is real: custom-to-built-in icon selection leaves a historical custom-icon body but loses its reverse owner index. The existing assertion is retained and extended through later color/tag history insertion, explicit age removal and disposable KDBX reopen. The original Clippy stage also failed on the unused History import and five Tauri commands over the default argument-count threshold; its log SHA-256 is `caf253b8995bdf9e57a13d1de66e78e380ee06ab0dd42cd7622adb7911ee1883`. Affected-v5 now passes ordinary native tests (1,445 successful invocations, three ignored, plus two Android ACL tests) and all-target Clippy with `-D warnings`. Two of the 1,445 invocations are default opt-out live-credential entries, so 1,443 fully exercised non-provider native cases are claimed. Native log SHA-256: `2d855e48face5136dd1a09285d49f5b8aa3d5f7e566650b06a693b80ace6f975`; Clippy log SHA-256: `615bdb89974e3b29fd3416d565d94254ed06f303f7d8d2bac478647a29678086`. All eight maintenance-command cases and 47 specialized KeePass cases also pass against this repaired source.

## Frontend and command coverage

Complete actual handlers, services, menu builders and utilities are executed with explicit synthetic DOM/tick, IPC and publication boundaries:

- Context-menu late events: six groups covering retired captures, same-ID replacement, reorder, disabled ancestors, delayed focus and stale keyboard anchors.
- Tag views: seven groups covering inherited tags, zero counts, recycle/disabled/expired entries, history exclusion, authoritative empty arrays, resource/cycle bounds, one-million associations, root cache and action IDs.
- Own tag menu: five groups covering union/intersection, exact unsafe-tag removal, forged actions, bounds and New Tag draft parsing.
- Quick-edit admission: five groups covering all 69 built-in choices, color presets/strict RGB, UUID and image-data admission, per-image and aggregate limits.
- Batch service/page/menu: seven, seven and three groups covering copied scalar/nested choices, offers, strict configuration acknowledgement, origin/epoch/active owner, menu-row reuse, selection/filter precedence and stale draft/operation/focus retirement.
- Maintenance page: existing behavior plus explicit-day admission/forwarding.
- Eight native command groups extract complete current maintenance/tag/quick-edit command modules and the actual process-local persistence gate. Real Tokio caller abort, queued start, refusal and panic exercise permit ownership. Vault mutation/publication and the deterministic queue hook remain synthetic.

## Native transaction and dependency coverage

Nine synthetic first-party transaction groups cover tags, expiry, colors, all 69 icons/existing custom resources, invalid targets, publication rollback/pending reload, old-history age and metadata/no-op behavior. They use the actual VaultSession, tracked history, candidate publication, disposable local KDBX, save and reopen. No user vault, provider, shared clipboard or OS input is involved.

Two direct dependency retention groups exercise index/order/no-op membership, real nested depth 65 and retained live-owned buffer pointer identity. `History::from_entries` and the XML reader are separate flattening boundaries: these direct tests do not establish nested first-party age-maintenance KDBX round-trip fidelity. Untouched published KeePass package bytes remain protected by the package/patch provenance checks.

Other initially unvisited stages passed: KeePass 47 specialized cases; QuickXML 1,363 with four ignored; synthetic credential control flow 25; clipboard 17; entry focus 13; safety window eight; replay 30; OTP five; values 15; window 11; advanced-search command 11; publication 13; Android TLS four. Tray, list-lock, idle and options selectors retain their independent counts in immutable receipts. Counts across overlapping selectors are not summed as distinct coverage.

## Official policy comparisons

The frozen `official-v2/receipt.json` passes 13 direct local comparisons and 27 official policy vectors: 14 tag, six color, four expiry and three age vectors. Actual pinned KeePassLib assembly SHA-256: `fd8d1a905c61405530e2800c6945ac1c13ac0ccd8319231568019315c6e988b0`.

Complete official MainForm tag/color/expiry methods, ColorsEqual and DatabaseOperations OnBtnDelete execute with synthetic UI, selection and progress boundaries. Direct local comparisons execute the actual frontend tag index (six query/five count comparisons), all 69 icons and the preset colors. First-party native mutation outputs are tested separately by native KDBX transactions; the official policy vectors are not a second native execution.

Normalization, sorting/deduplication/literal separators, missing dates and independent built-in fallback under custom icons retain explicit differences. Full WinForms/.NET culture and complete cross-client parity remain open. The earlier missing-namespace compile refusal is retained as preparation failure.

## Actual-component visual evidence

Initial v3 automation passed 20 scenes and emitted 140 PNGs across five themes, two languages and widths 1,280/320. Actual frozen Layout, settings/bootstrap, tag/color/icon/old-history dialogs, ContextMenu/MenuItem and shared builders execute in headless Chrome with synthetic IPC. Cases cover input refusal, icon-grid arrows/Home/End, Standard reset, cancel, maintenance refusal/retry/results and nested-menu focus.

Manual inspection found a real failure in `ui-results-v3/light-en-320-color.png` (SHA-256 `6511c52384453374d667dcf0568094f5c8d30ab89a897656fa2706b350e3a80c`): the English Cancel button is clipped at the left of the 280px shell. The automation inspected shell/menu/note bounds but omitted footer buttons. Its 20-scene success therefore does not establish visual acceptance. The separate manual-failure receipt SHA-256 is `87aab93306ea006b75a7ecc4520647554cde81b7608ff13797930baf12af4344`.

The prepared affected geometry additionally checks every actual modal footer button against footer bounds, label overflow and all clipping ancestors. Earlier UI setup/duplicate-tag-oracle failures remain recorded. Full reactive main-page/native WebView, OS menu/input/IME, platform color-picker behavior, production CPU/queue and complete heap/process-memory claims remain unproved.

Affected visual continuation `ui-results-v5/receipt.json` passes all 20 scenes/140 PNGs on the repaired source, including every footer action's own bounds, label overflow and clipping ancestors. Four representative PNGs were manually inspected; receipt SHA-256 `ca4954353a6050525a4245e2302f7ba20ad4b922521264a67523c2c5cea828e2`. The former English 320px clipping is fixed by the shared footer's flex-wrap, retaining one row whenever space permits. The initial manual red receipt remains intact.

Affected UI v4 stopped before any scene because it started before the same batch's SvelteKit sync generated tsconfig. Its setup failure and full Vite/page errors remain frozen. UI v5 requires the already successful build receipt and generated tsconfig before startup; no additional product build was run, and product source/geometry assertions are unchanged.

## Composite closure and final documentation gate

The immutable seal is `tag-quick-edit-166-182-seal-20261202-v1/composite.json` under the evidence root. It identifies all 28 canonical stages, receipt/log hashes, each reused source closure and the original red evidence. Earlier successful frontend cases are retained only where their tested bodies are unchanged; the eight corrected files, two further corrected files and six shared ModalShell cases supply the affected evidence. Shared dependencies changed by the three repairs are covered by current v5 native/vendor/build/Clippy results. This is composed bounded evidence, not a second successful whole-gate run.

Every non-Markdown product, configuration, vendor and fixture file is compared to the 1,071-file v5 freeze before sealing and committing. The final Markdown-only snapshot and one final full formatting check are separate from product verification. No later 183–194 source belongs to this acceptance. Full native WebView/OS/IME/input/provider/system-picker behavior, complete WinForms/.NET culture, whole-process memory/CPU/queue limits and nested-history icon-path indexing remain unproved.
