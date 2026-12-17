# Retired verification evidence index

`.workbuddy/todo-verification/` held the per-batch acceptance snapshots:
frozen JSON ledgers, captured source trees, PNG layouts and oracle outputs.
It is git-ignored. The tree was deleted on 2026-12-13 after this index was
generated from the live directory, so the tables below are the surviving
record of what existed and how large it was.

## Totals at retirement

| Metric                             | Value    |
| ---------------------------------- | -------- |
| Top-level entries                  | 3664     |
| Directories                        | 455      |
| Loose files at top level           | 3209     |
| Files, recursive                   | 512,267  |
| Size                               | 42.2 GiB |
| Entries still cited by `docs/*.md` | 39       |

## What this changes for the docs

The 39 entries below are cited by acceptance documents under
`docs/`. Those documents stay authoritative as narrative records, but their
snapshot paths no longer resolve: a citation that used to open a frozen
artifact now corresponds to a row here. Byte-level re-verification of a
retired snapshot is impossible without regenerating it from the current tree.
Every entry not listed in the first table was unreferenced scratch output.

The ignored synthetic password-quality oracle emitter no longer requires its
retired batch directory to exist. If that directory is present it keeps the
original containment check; otherwise the explicit output must stay under the
repository's ignored `.workbuddy` directory. The output filename and refusal
checks are unchanged.

## Entries cited by docs

| Entry                                                        | Kind | Files |    MiB | Cited |
| ------------------------------------------------------------ | ---- | ----: | -----: | ----: |
| `entry-exchange-verification-gate-20261205-v1`               | dir  | 19583 |   2635 |     7 |
| `entry-icons-rpc-gate-20261204-v1`                           | dir  | 16695 | 2580.4 |     5 |
| `detail-toolbar-language-view-gate-20261204-v1`              | dir  | 17332 | 2579.6 |     3 |
| `local-font-families-gate-20261205-v1`                       | dir  | 16557 | 2567.8 |     3 |
| `entry-template-batch-layout-gate-20261204-v1`               | dir  | 14634 | 2554.9 |     2 |
| `columns-sorting-view-gate-20261204-v1`                      | dir  | 16445 | 2554.5 |     3 |
| `detail-layout-view-gate-20261204-v1`                        | dir  | 14467 | 2523.3 |     4 |
| `entry-history-icons-gate-20261205-v1`                       | dir  | 13001 | 2504.5 |     1 |
| `font-size-all-styles-gate-20261205-v1`                      | dir  | 11152 | 2402.9 |     1 |
| `entry-batch-history-events-gate-20261204-v1`                | dir  |  9837 | 2401.1 |     2 |
| `tag-quick-edit-166-182-gate-20261202-v1`                    | dir  |  6985 | 2286.5 |     3 |
| `import-icons-layout-verification-gate-20261205-v1`          | dir  | 11160 |  333.7 |     6 |
| `autotype-url-verification-gate-20261207-v1`                 | dir  |  7212 |  164.9 |     2 |
| `entry-batch-308-current-gate-20261204-v1`                   | dir  |  5893 |  144.1 |     3 |
| `atomic-import-icons-verification-gate-20261205-v1`          | dir  |  5068 |  136.7 |     1 |
| `lastpass-icons-verification-gate-20261205-v5`               | dir  |  3609 |   91.4 |     2 |
| `autotype-url-layout-verification-gate-20261207-v1`          | dir  |  3400 |   90.1 |     2 |
| `display-font-94-96-final-gate-20261202-v1`                  | dir  |  1153 |     83 |     1 |
| `batch-convergence-gate-20261208-v1`                         | dir  |  2683 |   64.9 |     4 |
| `entry-batch-287-307-gate-20261204-v1`                       | dir  |  2948 |   52.6 |     2 |
| `group-autotype-231-239-gate-20261203-v1`                    | dir  |  1716 |   35.4 |     3 |
| `entry-batch-274-286-gate-20261204-v1`                       | dir  |  1554 |   30.5 |     4 |
| `group-autotype-210-230-gate-20261203-v1`                    | dir  |  1484 |   28.6 |     3 |
| `entry-batch-257-273-gate-20261203-v1`                       | dir  |  1526 |   28.1 |     3 |
| `group-batch-245-256-affected-menu-20261203-v1`              | dir  |  1431 |   27.6 |     1 |
| `group-transform-reorder-240-244-affected-20261203-v2`       | dir  |  1460 |     26 |     2 |
| `group-batch-245-256-affected-20261203-v1`                   | dir  |  1382 |   23.3 |     1 |
| `advanced-search-103-129-final-gate-20261202-v1`             | dir  |  1191 |     20 |     1 |
| `group-autotype-210-230-affected-20261203-v1`                | dir  |  1194 |   17.3 |     1 |
| `entry-batch-287-307-native-affected-20261204-v2`            | dir  |  1310 |   17.2 |     1 |
| `entry-batch-274-286-affected-20261204-v4`                   | dir  |  1322 |   16.9 |     1 |
| `entry-batch-287-307-page-affected-20261204-v1`              | dir  |  1299 |   16.1 |     1 |
| `entry-batch-274-286-affected-20261204-v2`                   | dir  |  1274 |   15.8 |     1 |
| `group-transform-reorder-240-244-gate-20261203-v1`           | dir  |  1190 |   15.2 |     1 |
| `group-transform-reorder-240-244-aba-diagnostic-20261203-v1` | dir  |  1172 |     15 |     1 |
| `xml-official-source`                                        | dir  |  1263 |   10.9 |    13 |
| `entry-batch-official-287-307-20261204-v1`                   | dir  |    12 |    0.5 |     1 |
| `formal-requirement-gaps-20261205-v1`                        | dir  |     7 |    0.4 |     1 |
| `entry-batch-274-286-first-failure-index-20261204-v1.json`   | file |     1 |      0 |     1 |

## Largest retired entries

| Entry                                                  | Kind | Files |    MiB | Cited |
| ------------------------------------------------------ | ---- | ----: | -----: | ----: |
| `unified-43-84-final-gate-20261201-v1`                 | dir  |  9601 | 3590.9 |     0 |
| `entry-exchange-verification-gate-20261205-v1`         | dir  | 19583 |   2635 |     7 |
| `entry-icons-rpc-gate-20261204-v1`                     | dir  | 16695 | 2580.4 |     5 |
| `detail-toolbar-language-view-gate-20261204-v1`        | dir  | 17332 | 2579.6 |     3 |
| `local-font-families-gate-20261205-v1`                 | dir  | 16557 | 2567.8 |     3 |
| `entry-template-batch-layout-gate-20261204-v1`         | dir  | 14634 | 2554.9 |     2 |
| `columns-sorting-view-gate-20261204-v1`                | dir  | 16445 | 2554.5 |     3 |
| `detail-layout-view-gate-20261204-v1`                  | dir  | 14467 | 2523.3 |     4 |
| `entry-history-icons-gate-20261205-v1`                 | dir  | 13001 | 2504.5 |     1 |
| `font-size-all-styles-gate-20261205-v1`                | dir  | 11152 | 2402.9 |     1 |
| `entry-batch-history-events-gate-20261204-v1`          | dir  |  9837 | 2401.1 |     2 |
| `system-font-family-gate-20261205-v1`                  | dir  |  9805 | 2392.3 |     0 |
| `clipboard-privacy-gate-20261205-v2`                   | dir  |  9788 | 2391.8 |     0 |
| `tag-quick-edit-166-182-gate-20261202-v1`              | dir  |  6985 | 2286.5 |     3 |
| `search-tag-menu-153-165-gate-20261202-v2`             | dir  |  3131 |  781.7 |     0 |
| `import-icons-layout-verification-gate-20261205-v1`    | dir  | 11160 |  333.7 |     6 |
| `search-menu-regex-139-152-affected-20261202-v2`       | dir  |  1843 |  204.7 |     0 |
| `autotype-url-verification-gate-20261207-v1`           | dir  |  7212 |  164.9 |     2 |
| `entry-batch-308-current-gate-20261204-v1`             | dir  |  5893 |  144.1 |     3 |
| `atomic-import-icons-verification-gate-20261205-v1`    | dir  |  5068 |  136.7 |     1 |
| `escape-snapshot-v1`                                   | dir  |  3655 |  119.3 |     0 |
| `native-uri-locked-v1`                                 | dir  |  2767 |  112.3 |     0 |
| `continue-20261128-snapshot-v2`                        | dir  |  2780 |  108.5 |     0 |
| `continue-20261128-snapshot-v1`                        | dir  |  2782 |  108.5 |     0 |
| `lastpass-icons-verification-gate-20261205-v5`         | dir  |  3609 |   91.4 |     2 |
| `search-menu-regex-139-152-affected-20261202-v1`       | dir  |  1463 |   91.3 |     0 |
| `autotype-url-layout-verification-gate-20261207-v1`    | dir  |  3400 |   90.1 |     2 |
| `native-advanced-search-130-138-affected-20261202-v1`  | dir  |  1281 |   83.9 |     0 |
| `recent-text-97-102-final-gate-20261202-v1`            | dir  |  1155 |   83.8 |     0 |
| `display-font-94-96-final-gate-20261202-v1`            | dir  |  1153 |     83 |     1 |
| `encrypted-export-88-90-final-gate-20261201-v1`        | dir  |  1188 |   81.6 |     0 |
| `batch-convergence-gate-20261208-v1`                   | dir  |  2683 |   64.9 |     4 |
| `password-reference-91-93-original-native-20261202-v1` | dir  |     6 |   63.3 |     0 |
| `entry-batch-287-307-gate-20261204-v1`                 | dir  |  2948 |   52.6 |     2 |
| `group-properties-197-209-affected-20261202-v2`        | dir  |  1481 |     47 |     0 |
| `group-properties-dependencies-20261203-v1`            | dir  |   697 |   43.5 |     0 |
| `batches-43-60-integration-attempt-20261201-v1`        | dir  |   528 |   35.7 |     0 |
| `group-autotype-231-239-gate-20261203-v1`              | dir  |  1716 |   35.4 |     3 |
| `icon-management-183-196-affected-20261202-v3`         | dir  |  1648 |   31.2 |     0 |
| `entry-batch-274-286-gate-20261204-v1`                 | dir  |  1554 |   30.5 |     4 |

## Appendix: complete manifest

Every top-level entry with its recursive file count, byte size and citation
count, so nothing about the retired tree depends on memory.

```json
[
  {
    "name": "unified-43-84-final-gate-20261201-v1",
    "kind": "dir",
    "files": 9601,
    "bytes": 3765295271,
    "cited": 0
  },
  {
    "name": "entry-exchange-verification-gate-20261205-v1",
    "kind": "dir",
    "files": 19583,
    "bytes": 2763042625,
    "cited": 7
  },
  {
    "name": "entry-icons-rpc-gate-20261204-v1",
    "kind": "dir",
    "files": 16695,
    "bytes": 2705752377,
    "cited": 5
  },
  {
    "name": "detail-toolbar-language-view-gate-20261204-v1",
    "kind": "dir",
    "files": 17332,
    "bytes": 2704943279,
    "cited": 3
  },
  {
    "name": "local-font-families-gate-20261205-v1",
    "kind": "dir",
    "files": 16557,
    "bytes": 2692574143,
    "cited": 3
  },
  {
    "name": "entry-template-batch-layout-gate-20261204-v1",
    "kind": "dir",
    "files": 14634,
    "bytes": 2679049423,
    "cited": 2
  },
  {
    "name": "columns-sorting-view-gate-20261204-v1",
    "kind": "dir",
    "files": 16445,
    "bytes": 2678637317,
    "cited": 3
  },
  {
    "name": "detail-layout-view-gate-20261204-v1",
    "kind": "dir",
    "files": 14467,
    "bytes": 2645845155,
    "cited": 4
  },
  {
    "name": "entry-history-icons-gate-20261205-v1",
    "kind": "dir",
    "files": 13001,
    "bytes": 2626122149,
    "cited": 1
  },
  {
    "name": "font-size-all-styles-gate-20261205-v1",
    "kind": "dir",
    "files": 11152,
    "bytes": 2519636794,
    "cited": 1
  },
  {
    "name": "entry-batch-history-events-gate-20261204-v1",
    "kind": "dir",
    "files": 9837,
    "bytes": 2517696722,
    "cited": 2
  },
  {
    "name": "system-font-family-gate-20261205-v1",
    "kind": "dir",
    "files": 9805,
    "bytes": 2508548456,
    "cited": 0
  },
  {
    "name": "clipboard-privacy-gate-20261205-v2",
    "kind": "dir",
    "files": 9788,
    "bytes": 2508035784,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-166-182-gate-20261202-v1",
    "kind": "dir",
    "files": 6985,
    "bytes": 2397592818,
    "cited": 3
  },
  {
    "name": "search-tag-menu-153-165-gate-20261202-v2",
    "kind": "dir",
    "files": 3131,
    "bytes": 819673866,
    "cited": 0
  },
  {
    "name": "import-icons-layout-verification-gate-20261205-v1",
    "kind": "dir",
    "files": 11160,
    "bytes": 349865213,
    "cited": 6
  },
  {
    "name": "search-menu-regex-139-152-affected-20261202-v2",
    "kind": "dir",
    "files": 1843,
    "bytes": 214662632,
    "cited": 0
  },
  {
    "name": "autotype-url-verification-gate-20261207-v1",
    "kind": "dir",
    "files": 7212,
    "bytes": 172932507,
    "cited": 2
  },
  {
    "name": "entry-batch-308-current-gate-20261204-v1",
    "kind": "dir",
    "files": 5893,
    "bytes": 151114736,
    "cited": 3
  },
  {
    "name": "atomic-import-icons-verification-gate-20261205-v1",
    "kind": "dir",
    "files": 5068,
    "bytes": 143324579,
    "cited": 1
  },
  { "name": "escape-snapshot-v1", "kind": "dir", "files": 3655, "bytes": 125121206, "cited": 0 },
  { "name": "native-uri-locked-v1", "kind": "dir", "files": 2767, "bytes": 117803071, "cited": 0 },
  {
    "name": "continue-20261128-snapshot-v2",
    "kind": "dir",
    "files": 2780,
    "bytes": 113754578,
    "cited": 0
  },
  {
    "name": "continue-20261128-snapshot-v1",
    "kind": "dir",
    "files": 2782,
    "bytes": 113752075,
    "cited": 0
  },
  {
    "name": "lastpass-icons-verification-gate-20261205-v5",
    "kind": "dir",
    "files": 3609,
    "bytes": 95869072,
    "cited": 2
  },
  {
    "name": "search-menu-regex-139-152-affected-20261202-v1",
    "kind": "dir",
    "files": 1463,
    "bytes": 95786148,
    "cited": 0
  },
  {
    "name": "autotype-url-layout-verification-gate-20261207-v1",
    "kind": "dir",
    "files": 3400,
    "bytes": 94483287,
    "cited": 2
  },
  {
    "name": "native-advanced-search-130-138-affected-20261202-v1",
    "kind": "dir",
    "files": 1281,
    "bytes": 87931901,
    "cited": 0
  },
  {
    "name": "recent-text-97-102-final-gate-20261202-v1",
    "kind": "dir",
    "files": 1155,
    "bytes": 87913210,
    "cited": 0
  },
  {
    "name": "display-font-94-96-final-gate-20261202-v1",
    "kind": "dir",
    "files": 1153,
    "bytes": 87029455,
    "cited": 1
  },
  {
    "name": "encrypted-export-88-90-final-gate-20261201-v1",
    "kind": "dir",
    "files": 1188,
    "bytes": 85567276,
    "cited": 0
  },
  {
    "name": "batch-convergence-gate-20261208-v1",
    "kind": "dir",
    "files": 2683,
    "bytes": 68072168,
    "cited": 4
  },
  {
    "name": "password-reference-91-93-original-native-20261202-v1",
    "kind": "dir",
    "files": 6,
    "bytes": 66398249,
    "cited": 0
  },
  {
    "name": "entry-batch-287-307-gate-20261204-v1",
    "kind": "dir",
    "files": 2948,
    "bytes": 55111234,
    "cited": 2
  },
  {
    "name": "group-properties-197-209-affected-20261202-v2",
    "kind": "dir",
    "files": 1481,
    "bytes": 49298218,
    "cited": 0
  },
  {
    "name": "group-properties-dependencies-20261203-v1",
    "kind": "dir",
    "files": 697,
    "bytes": 45650042,
    "cited": 0
  },
  {
    "name": "batches-43-60-integration-attempt-20261201-v1",
    "kind": "dir",
    "files": 528,
    "bytes": 37461212,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-gate-20261203-v1",
    "kind": "dir",
    "files": 1716,
    "bytes": 37157865,
    "cited": 3
  },
  {
    "name": "icon-management-183-196-affected-20261202-v3",
    "kind": "dir",
    "files": 1648,
    "bytes": 32738486,
    "cited": 0
  },
  {
    "name": "entry-batch-274-286-gate-20261204-v1",
    "kind": "dir",
    "files": 1554,
    "bytes": 31960676,
    "cited": 4
  },
  {
    "name": "entry-batch-274-286-affected-20261204-v1",
    "kind": "dir",
    "files": 1450,
    "bytes": 31274132,
    "cited": 0
  },
  {
    "name": "group-autotype-210-230-gate-20261203-v1",
    "kind": "dir",
    "files": 1484,
    "bytes": 29999012,
    "cited": 3
  },
  {
    "name": "entry-batch-257-273-gate-20261203-v1",
    "kind": "dir",
    "files": 1526,
    "bytes": 29500064,
    "cited": 3
  },
  {
    "name": "group-batch-245-256-affected-menu-20261203-v1",
    "kind": "dir",
    "files": 1431,
    "bytes": 28935881,
    "cited": 1
  },
  {
    "name": "group-transform-reorder-240-244-affected-20261203-v2",
    "kind": "dir",
    "files": 1460,
    "bytes": 27272839,
    "cited": 2
  },
  {
    "name": "group-batch-245-256-gate-20261203-v1",
    "kind": "dir",
    "files": 1452,
    "bytes": 26805105,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-166-182-affected-20261202-v5",
    "kind": "dir",
    "files": 1450,
    "bytes": 26036130,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-affected-20261203-v1",
    "kind": "dir",
    "files": 1382,
    "bytes": 24440503,
    "cited": 1
  },
  {
    "name": "search-menu-regex-139-152-final-gate-20261202-v1",
    "kind": "dir",
    "files": 1154,
    "bytes": 22304559,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-affected-20261203-v3",
    "kind": "dir",
    "files": 1310,
    "bytes": 21080702,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-final-gate-20261202-v1",
    "kind": "dir",
    "files": 1191,
    "bytes": 21004510,
    "cited": 1
  },
  {
    "name": "native-advanced-search-130-138-final-gate-20261202-v1",
    "kind": "dir",
    "files": 1135,
    "bytes": 20935800,
    "cited": 0
  },
  {
    "name": "lastpass-icons-verification-gate-20261205-v4",
    "kind": "dir",
    "files": 2,
    "bytes": 20350257,
    "cited": 0
  },
  {
    "name": "lastpass-notes-groups-verification-gate-20261205-v3",
    "kind": "dir",
    "files": 2,
    "bytes": 20287451,
    "cited": 0
  },
  {
    "name": "lastpass-notes-groups-verification-gate-20261205-v2",
    "kind": "dir",
    "files": 2,
    "bytes": 20223345,
    "cited": 0
  },
  {
    "name": "lastpass-notes-groups-verification-gate-20261205-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 20202076,
    "cited": 0
  },
  {
    "name": "font-size-styles-root-integration-20261205-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 19967985,
    "cited": 0
  },
  {
    "name": "entry-exchange-complete-gate-20261205-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 19951295,
    "cited": 0
  },
  {
    "name": "entry-history-icons-root-integration-20261204-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 19899067,
    "cited": 0
  },
  {
    "name": "local-font-families-root-integration-20261205-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 19846648,
    "cited": 0
  },
  {
    "name": "clipboard-privacy-root-integration-20261205-v2",
    "kind": "dir",
    "files": 2,
    "bytes": 19804219,
    "cited": 0
  },
  {
    "name": "entry-template-batch-layout-root-integration-20261204-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 19797406,
    "cited": 0
  },
  {
    "name": "clipboard-privacy-root-integration-20261205-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 19783338,
    "cited": 0
  },
  {
    "name": "system-font-family-root-integration-20261205-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 19696874,
    "cited": 0
  },
  {
    "name": "entry-icons-rpc-root-integration-20261204-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 19688417,
    "cited": 0
  },
  {
    "name": "font-size-all-styles-root-integration-20261205-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 19603576,
    "cited": 0
  },
  {
    "name": "scoped-export-85-87-final-gate-20261201-v1",
    "kind": "dir",
    "files": 1190,
    "bytes": 19480511,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-affected-frontend-20261203-v1",
    "kind": "dir",
    "files": 1289,
    "bytes": 19381974,
    "cited": 0
  },
  {
    "name": "password-reference-91-93-final-gate-20261202-v1",
    "kind": "dir",
    "files": 1114,
    "bytes": 18785632,
    "cited": 0
  },
  {
    "name": "entry-batch-287-307-native-affected-20261204-v3",
    "kind": "dir",
    "files": 1314,
    "bytes": 18440841,
    "cited": 0
  },
  {
    "name": "unified-43-84-affected-closures-20261201-v1",
    "kind": "dir",
    "files": 1104,
    "bytes": 18405220,
    "cited": 0
  },
  {
    "name": "group-autotype-210-230-affected-20261203-v1",
    "kind": "dir",
    "files": 1194,
    "bytes": 18114898,
    "cited": 1
  },
  {
    "name": "entry-batch-287-307-native-affected-20261204-v2",
    "kind": "dir",
    "files": 1310,
    "bytes": 18034808,
    "cited": 1
  },
  {
    "name": "group-autotype-210-230-affected-20261203-v2",
    "kind": "dir",
    "files": 1191,
    "bytes": 17968425,
    "cited": 0
  },
  {
    "name": "entry-batch-274-286-acceptance-seal-20261204-v1",
    "kind": "dir",
    "files": 1323,
    "bytes": 17864852,
    "cited": 0
  },
  {
    "name": "entry-batch-274-286-affected-20261204-v4",
    "kind": "dir",
    "files": 1322,
    "bytes": 17753100,
    "cited": 1
  },
  {
    "name": "icon-management-183-196-seal-20261202-v1",
    "kind": "dir",
    "files": 1253,
    "bytes": 17606934,
    "cited": 0
  },
  {
    "name": "batches-43-60-gate-source-20261201-v3",
    "kind": "dir",
    "files": 1052,
    "bytes": 17472097,
    "cited": 0
  },
  {
    "name": "batches-43-60-gate-source-20261201-v2",
    "kind": "dir",
    "files": 1052,
    "bytes": 17471920,
    "cited": 0
  },
  {
    "name": "batches-43-60-gate-source-20261201-v1",
    "kind": "dir",
    "files": 1052,
    "bytes": 17469276,
    "cited": 0
  },
  {
    "name": "icon-management-183-196-affected-20261202-v4",
    "kind": "dir",
    "files": 1274,
    "bytes": 17426815,
    "cited": 0
  },
  {
    "name": "entry-batch-287-307-final-20261204-v2",
    "kind": "dir",
    "files": 1307,
    "bytes": 17406662,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-affected-native-20261203-v1",
    "kind": "dir",
    "files": 1258,
    "bytes": 17315412,
    "cited": 0
  },
  {
    "name": "batches-37-42-gate-source-20261201-v1",
    "kind": "dir",
    "files": 1026,
    "bytes": 17101143,
    "cited": 0
  },
  {
    "name": "native-advanced-search-130-138-affected-20261202-v2",
    "kind": "dir",
    "files": 1103,
    "bytes": 17026104,
    "cited": 0
  },
  {
    "name": "batches-31-36-gate-source-20261130-v2",
    "kind": "dir",
    "files": 1016,
    "bytes": 16957970,
    "cited": 0
  },
  {
    "name": "batches-31-36-gate-source-20261130-v1",
    "kind": "dir",
    "files": 1016,
    "bytes": 16944803,
    "cited": 0
  },
  {
    "name": "entry-batch-287-307-final-20261204-v1",
    "kind": "dir",
    "files": 1305,
    "bytes": 16909797,
    "cited": 0
  },
  {
    "name": "entry-batch-287-307-page-affected-20261204-v1",
    "kind": "dir",
    "files": 1299,
    "bytes": 16880450,
    "cited": 1
  },
  {
    "name": "entry-batch-287-307-page-affected-20261204-v2",
    "kind": "dir",
    "files": 1299,
    "bytes": 16878883,
    "cited": 0
  },
  {
    "name": "entry-batch-287-307-native-affected-20261204-v1",
    "kind": "dir",
    "files": 1298,
    "bytes": 16876380,
    "cited": 0
  },
  {
    "name": "batches-25-30-gate-source-20261130-v2",
    "kind": "dir",
    "files": 1002,
    "bytes": 16780429,
    "cited": 0
  },
  {
    "name": "scoped-export-85-87-affected-20261201-v1",
    "kind": "dir",
    "files": 1064,
    "bytes": 16735734,
    "cited": 0
  },
  {
    "name": "entry-batch-274-286-affected-20261204-v5",
    "kind": "dir",
    "files": 1275,
    "bytes": 16580828,
    "cited": 0
  },
  {
    "name": "entry-batch-274-286-affected-20261204-v2",
    "kind": "dir",
    "files": 1274,
    "bytes": 16578427,
    "cited": 1
  },
  {
    "name": "entry-batch-274-286-affected-20261204-v3",
    "kind": "dir",
    "files": 1273,
    "bytes": 16573852,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-snapshot-20261130-v2",
    "kind": "dir",
    "files": 972,
    "bytes": 16343008,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-affected-frontend-20261203-v1",
    "kind": "dir",
    "files": 1245,
    "bytes": 16315628,
    "cited": 0
  },
  {
    "name": "encrypted-export-88-90-affected-20261201-v1",
    "kind": "dir",
    "files": 1037,
    "bytes": 16293321,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-166-182-seal-20261202-v1",
    "kind": "dir",
    "files": 1142,
    "bytes": 16216641,
    "cited": 0
  },
  {
    "name": "password-reference-91-93-affected-20261202-v1",
    "kind": "dir",
    "files": 1038,
    "bytes": 16201202,
    "cited": 0
  },
  {
    "name": "icon-management-183-196-affected-20261202-v5",
    "kind": "dir",
    "files": 1266,
    "bytes": 16182490,
    "cited": 0
  },
  {
    "name": "icon-management-183-196-gate-20261202-v2",
    "kind": "dir",
    "files": 1253,
    "bytes": 16146359,
    "cited": 0
  },
  {
    "name": "group-properties-197-209-affected-20261203-v6",
    "kind": "dir",
    "files": 1128,
    "bytes": 16143104,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-gate-20261203-v1",
    "kind": "dir",
    "files": 1190,
    "bytes": 15901612,
    "cited": 1
  },
  {
    "name": "group-transform-reorder-240-244-affected-20261203-v1",
    "kind": "dir",
    "files": 1175,
    "bytes": 15888255,
    "cited": 0
  },
  {
    "name": "batches-25-30-gate-source-20261130-v3",
    "kind": "dir",
    "files": 994,
    "bytes": 15789029,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-aba-diagnostic-20261203-v1",
    "kind": "dir",
    "files": 1172,
    "bytes": 15685968,
    "cited": 1
  },
  {
    "name": "batches-19-24-gate-source-20261130-v1",
    "kind": "dir",
    "files": 987,
    "bytes": 15684862,
    "cited": 0
  },
  {
    "name": "entry-menu-check-snapshot-20261130-v1",
    "kind": "dir",
    "files": 922,
    "bytes": 15625334,
    "cited": 0
  },
  {
    "name": "entry-menu-green-snapshot-20261130-v1",
    "kind": "dir",
    "files": 922,
    "bytes": 15623438,
    "cited": 0
  },
  { "name": "locked-format", "kind": "dir", "files": 1029, "bytes": 15579808, "cited": 0 },
  {
    "name": "group-autotype-231-239-affected-20261203-v2",
    "kind": "dir",
    "files": 1159,
    "bytes": 15567208,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-affected-20261203-v1",
    "kind": "dir",
    "files": 1160,
    "bytes": 15563253,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-affected-20261203-v3",
    "kind": "dir",
    "files": 1159,
    "bytes": 15561776,
    "cited": 0
  },
  {
    "name": "batches-13-18-gate-source-20261130-v2",
    "kind": "dir",
    "files": 976,
    "bytes": 15548134,
    "cited": 0
  },
  {
    "name": "search-tag-menu-153-165-affected-20261202-v2",
    "kind": "dir",
    "files": 1073,
    "bytes": 15510870,
    "cited": 0
  },
  {
    "name": "search-tag-menu-153-165-affected-20261202-v1",
    "kind": "dir",
    "files": 1062,
    "bytes": 15348967,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-doc-close-20261202-v1",
    "kind": "dir",
    "files": 1018,
    "bytes": 15225786,
    "cited": 0
  },
  {
    "name": "deletion-policy-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 898,
    "bytes": 15202942,
    "cited": 0
  },
  {
    "name": "group-autotype-210-226-gate-20261203-v1",
    "kind": "dir",
    "files": 1121,
    "bytes": 15188750,
    "cited": 0
  },
  {
    "name": "group-properties-197-209-final-20261203-v1",
    "kind": "dir",
    "files": 1116,
    "bytes": 15167967,
    "cited": 0
  },
  {
    "name": "group-properties-197-209-gate-20261202-v1",
    "kind": "dir",
    "files": 1127,
    "bytes": 15165868,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-20261129-v3",
    "kind": "dir",
    "files": 893,
    "bytes": 15142268,
    "cited": 0
  },
  {
    "name": "group-properties-197-209-affected-20261202-v3",
    "kind": "dir",
    "files": 1110,
    "bytes": 15124864,
    "cited": 0
  },
  {
    "name": "unified-43-84-affected-closures-20261201-v3",
    "kind": "dir",
    "files": 988,
    "bytes": 15124821,
    "cited": 0
  },
  {
    "name": "group-properties-197-209-affected-20261202-v4",
    "kind": "dir",
    "files": 1110,
    "bytes": 15122890,
    "cited": 0
  },
  {
    "name": "group-delete-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 893,
    "bytes": 15119178,
    "cited": 0
  },
  {
    "name": "empty-bin-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 893,
    "bytes": 15099881,
    "cited": 0
  },
  {
    "name": "group-restore-green-snapshot-20261129-v3",
    "kind": "dir",
    "files": 893,
    "bytes": 15083322,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 893,
    "bytes": 15064914,
    "cited": 0
  },
  {
    "name": "entry-delete-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 892,
    "bytes": 15044143,
    "cited": 0
  },
  {
    "name": "history-purge-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 892,
    "bytes": 15029793,
    "cited": 0
  },
  {
    "name": "history-mutation-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 892,
    "bytes": 15018009,
    "cited": 0
  },
  {
    "name": "entry-movement-history-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 892,
    "bytes": 15002840,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-snapshot-20261129-v3",
    "kind": "dir",
    "files": 892,
    "bytes": 14991377,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 891,
    "bytes": 14957487,
    "cited": 0
  },
  {
    "name": "unified-43-84-affected-closures-20261201-v4",
    "kind": "dir",
    "files": 973,
    "bytes": 14941352,
    "cited": 0
  },
  {
    "name": "batch-history-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 890,
    "bytes": 14939733,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-affected-native-20261202-v1",
    "kind": "dir",
    "files": 1010,
    "bytes": 14937737,
    "cited": 0
  },
  {
    "name": "custom-field-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 889,
    "bytes": 14917715,
    "cited": 0
  },
  {
    "name": "autotype-wire-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 888,
    "bytes": 14898009,
    "cited": 0
  },
  {
    "name": "metadata-history-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 885,
    "bytes": 14879388,
    "cited": 0
  },
  { "name": "menu-layout-snapshot-v2", "kind": "dir", "files": 875, "bytes": 14867336, "cited": 0 },
  {
    "name": "history-properties-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 887,
    "bytes": 14862289,
    "cited": 0
  },
  {
    "name": "window-search-check-snapshot-20261130-v1",
    "kind": "dir",
    "files": 936,
    "bytes": 14859274,
    "cited": 0
  },
  {
    "name": "history-foreground-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 880,
    "bytes": 14793359,
    "cited": 0
  },
  {
    "name": "history-secret-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 880,
    "bytes": 14770197,
    "cited": 0
  },
  {
    "name": "unified-43-84-affected-closures-20261201-v2",
    "kind": "dir",
    "files": 985,
    "bytes": 14762825,
    "cited": 0
  },
  {
    "name": "history-secret-final-snapshot-20261129-v2",
    "kind": "dir",
    "files": 876,
    "bytes": 14759273,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 880,
    "bytes": 14755390,
    "cited": 0
  },
  {
    "name": "autotype-safety-check-snapshot-20261130-v1",
    "kind": "dir",
    "files": 929,
    "bytes": 14753783,
    "cited": 0
  },
  {
    "name": "history-metadata-final-snapshot-20261128-v2",
    "kind": "dir",
    "files": 879,
    "bytes": 14745869,
    "cited": 0
  },
  {
    "name": "history-metadata-final-snapshot-20261128-v1",
    "kind": "dir",
    "files": 879,
    "bytes": 14745801,
    "cited": 0
  },
  {
    "name": "group-times-snapshot-20261128-v1",
    "kind": "dir",
    "files": 876,
    "bytes": 14714946,
    "cited": 0
  },
  {
    "name": "group-times-snapshot-20261128-v2",
    "kind": "dir",
    "files": 876,
    "bytes": 14714936,
    "cited": 0
  },
  {
    "name": "history-creation-snapshot-20261128-v1",
    "kind": "dir",
    "files": 876,
    "bytes": 14703734,
    "cited": 0
  },
  {
    "name": "merge-times-snapshot-20261128-v1",
    "kind": "dir",
    "files": 876,
    "bytes": 14690592,
    "cited": 0
  },
  {
    "name": "merge-undated-snapshot-20261128-v1",
    "kind": "dir",
    "files": 875,
    "bytes": 14680014,
    "cited": 0
  },
  {
    "name": "continue-20261128-snapshot-v3",
    "kind": "dir",
    "files": 874,
    "bytes": 14663122,
    "cited": 0
  },
  {
    "name": "drop-back-native-snapshot-v1",
    "kind": "dir",
    "files": 872,
    "bytes": 14610838,
    "cited": 0
  },
  {
    "name": "drop-back-native-snapshot-v3",
    "kind": "dir",
    "files": 868,
    "bytes": 14598393,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 905,
    "bytes": 14505695,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-166-182-affected-20261202-v1",
    "kind": "dir",
    "files": 1074,
    "bytes": 14490317,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-166-182-affected-20261202-v4",
    "kind": "dir",
    "files": 1072,
    "bytes": 14477953,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-166-182-affected-20261202-v2",
    "kind": "dir",
    "files": 1072,
    "bytes": 14476254,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-166-182-affected-20261202-v3",
    "kind": "dir",
    "files": 1070,
    "bytes": 14473205,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 902,
    "bytes": 14390350,
    "cited": 0
  },
  {
    "name": "autotype-matching-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 902,
    "bytes": 14389571,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 893,
    "bytes": 14316449,
    "cited": 0
  },
  {
    "name": "batches-31-36-integration-attempt-20261130-v1",
    "kind": "dir",
    "files": 204,
    "bytes": 14270144,
    "cited": 0
  },
  {
    "name": "search-tag-menu-153-165-doc-close-20261202-v2",
    "kind": "dir",
    "files": 1048,
    "bytes": 14257296,
    "cited": 0
  },
  {
    "name": "search-tag-menu-153-165-doc-close-20261202-v1",
    "kind": "dir",
    "files": 1046,
    "bytes": 14251033,
    "cited": 0
  },
  {
    "name": "batches-25-30-gate-source-20261130-v4",
    "kind": "dir",
    "files": 919,
    "bytes": 14226402,
    "cited": 0
  },
  {
    "name": "deletion-policy-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 887,
    "bytes": 14206451,
    "cited": 0
  },
  {
    "name": "search-menu-regex-139-152-doc-close-20261202-v2",
    "kind": "dir",
    "files": 1031,
    "bytes": 14139103,
    "cited": 0
  },
  {
    "name": "search-menu-regex-139-152-doc-close-20261202-v1",
    "kind": "dir",
    "files": 1031,
    "bytes": 14138879,
    "cited": 0
  },
  {
    "name": "search-menu-regex-139-152-affected-20261202-v4",
    "kind": "dir",
    "files": 1033,
    "bytes": 14122733,
    "cited": 0
  },
  {
    "name": "native-advanced-search-130-138-doc-close-20261202-v1",
    "kind": "dir",
    "files": 1017,
    "bytes": 14000761,
    "cited": 0
  },
  {
    "name": "native-advanced-search-130-138-delivered-source-20261202-v1",
    "kind": "dir",
    "files": 1007,
    "bytes": 13895106,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-doc-close-20261202-v2",
    "kind": "dir",
    "files": 1005,
    "bytes": 13845451,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-affected-contract-20261202-v1",
    "kind": "dir",
    "files": 1003,
    "bytes": 13816118,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-affected-frontend-20261202-v1",
    "kind": "dir",
    "files": 999,
    "bytes": 13808250,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-delivered-source-20261202-v1",
    "kind": "dir",
    "files": 996,
    "bytes": 13805510,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-affected-frontend-20261202-v2",
    "kind": "dir",
    "files": 999,
    "bytes": 13803948,
    "cited": 0
  },
  {
    "name": "advanced-search-103-126-prepared-before-expansion-20261202-v1",
    "kind": "dir",
    "files": 991,
    "bytes": 13728304,
    "cited": 0
  },
  {
    "name": "advanced-search-103-120-prepared-before-expansion-20261202-v1",
    "kind": "dir",
    "files": 987,
    "bytes": 13621797,
    "cited": 0
  },
  {
    "name": "advanced-search-103-120-delivered-source-20261202-v1",
    "kind": "dir",
    "files": 984,
    "bytes": 13573731,
    "cited": 0
  },
  {
    "name": "recent-text-97-102-delivered-source-20261202-v1",
    "kind": "dir",
    "files": 976,
    "bytes": 13441929,
    "cited": 0
  },
  {
    "name": "batches-37-42-gate-source-20261201-v2",
    "kind": "dir",
    "files": 919,
    "bytes": 13280010,
    "cited": 0
  },
  {
    "name": "batches-31-36-gate-source-20261130-v4",
    "kind": "dir",
    "files": 907,
    "bytes": 13142579,
    "cited": 0
  },
  {
    "name": "batches-31-36-gate-source-20261130-v3",
    "kind": "dir",
    "files": 907,
    "bytes": 13141771,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-snapshot-20261130-v3",
    "kind": "dir",
    "files": 860,
    "bytes": 12603603,
    "cited": 0
  },
  {
    "name": "batches-37-42-gate-source-20261201-v4",
    "kind": "dir",
    "files": 911,
    "bytes": 12298325,
    "cited": 0
  },
  {
    "name": "batches-37-42-gate-source-20261201-v3",
    "kind": "dir",
    "files": 911,
    "bytes": 12289168,
    "cited": 0
  },
  {
    "name": "batches-37-42-integration-attempt-20261201-v1",
    "kind": "dir",
    "files": 156,
    "bytes": 12262632,
    "cited": 0
  },
  {
    "name": "window-search-green-snapshot-20261130-v3",
    "kind": "dir",
    "files": 832,
    "bytes": 12242148,
    "cited": 0
  },
  {
    "name": "window-search-green-snapshot-20261130-v1",
    "kind": "dir",
    "files": 832,
    "bytes": 12237365,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-snapshot-20261130-v3",
    "kind": "dir",
    "files": 825,
    "bytes": 12157400,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-snapshot-20261130-v2",
    "kind": "dir",
    "files": 825,
    "bytes": 12157352,
    "cited": 0
  },
  {
    "name": "autotype-domain-native-diagnostic-snapshot-20261130-v1",
    "kind": "dir",
    "files": 825,
    "bytes": 12156179,
    "cited": 0
  },
  {
    "name": "batches-31-36-gate-source-20261130-v5",
    "kind": "dir",
    "files": 899,
    "bytes": 12155849,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-snapshot-20261130-v1",
    "kind": "dir",
    "files": 825,
    "bytes": 12153126,
    "cited": 0
  },
  {
    "name": "entry-menu-green-snapshot-20261130-v2",
    "kind": "dir",
    "files": 813,
    "bytes": 12047600,
    "cited": 0
  },
  {
    "name": "batches-25-30-gate-source-20261130-v5",
    "kind": "dir",
    "files": 902,
    "bytes": 12026024,
    "cited": 0
  },
  {
    "name": "batches-25-30-gate-source-20261130-v1",
    "kind": "dir",
    "files": 902,
    "bytes": 12019988,
    "cited": 0
  },
  {
    "name": "batches-25-30-gate-source-20261130-v6",
    "kind": "dir",
    "files": 885,
    "bytes": 11997294,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-snapshot-20261129-v4",
    "kind": "dir",
    "files": 801,
    "bytes": 11928049,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-snapshot-20261129-v3",
    "kind": "dir",
    "files": 801,
    "bytes": 11927978,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-snapshot-20261129-v2",
    "kind": "dir",
    "files": 801,
    "bytes": 11926000,
    "cited": 0
  },
  {
    "name": "batches-19-24-gate-source-20261130-v5",
    "kind": "dir",
    "files": 878,
    "bytes": 11911480,
    "cited": 0
  },
  {
    "name": "batches-19-24-gate-source-20261130-v4",
    "kind": "dir",
    "files": 878,
    "bytes": 11904347,
    "cited": 0
  },
  {
    "name": "batches-19-24-gate-source-20261130-v3",
    "kind": "dir",
    "files": 878,
    "bytes": 11904243,
    "cited": 0
  },
  {
    "name": "batches-19-24-gate-source-20261130-v2",
    "kind": "dir",
    "files": 878,
    "bytes": 11900238,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-check-snapshot-20261129-v1",
    "kind": "dir",
    "files": 817,
    "bytes": 11897457,
    "cited": 0
  },
  {
    "name": "autotype-matching-check-snapshot-20261129-v1",
    "kind": "dir",
    "files": 815,
    "bytes": 11844538,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-snapshot-20261129-v2",
    "kind": "dir",
    "files": 798,
    "bytes": 11822251,
    "cited": 0
  },
  {
    "name": "autotype-matching-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 798,
    "bytes": 11820976,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-snapshot-20261129-v2",
    "kind": "dir",
    "files": 809,
    "bytes": 11779127,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-snapshot-20261129-v1",
    "kind": "dir",
    "files": 809,
    "bytes": 11776766,
    "cited": 0
  },
  {
    "name": "batches-13-18-gate-source-20261130-v5",
    "kind": "dir",
    "files": 867,
    "bytes": 11770090,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-snapshot-20261129-v3",
    "kind": "dir",
    "files": 792,
    "bytes": 11767569,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 792,
    "bytes": 11767557,
    "cited": 0
  },
  {
    "name": "batches-13-18-gate-source-20261130-v4",
    "kind": "dir",
    "files": 867,
    "bytes": 11766393,
    "cited": 0
  },
  {
    "name": "batches-13-18-gate-source-20261130-v3",
    "kind": "dir",
    "files": 867,
    "bytes": 11766383,
    "cited": 0
  },
  {
    "name": "batches-13-18-gate-source-20261130-v1",
    "kind": "dir",
    "files": 867,
    "bytes": 11765303,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-20261129-v7",
    "kind": "dir",
    "files": 784,
    "bytes": 11638651,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-20261129-v6",
    "kind": "dir",
    "files": 784,
    "bytes": 11638301,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-20261129-v5",
    "kind": "dir",
    "files": 784,
    "bytes": 11637448,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-20261129-v4",
    "kind": "dir",
    "files": 784,
    "bytes": 11637434,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-snapshot-20261130-v7",
    "kind": "dir",
    "files": 853,
    "bytes": 11634549,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 784,
    "bytes": 11631184,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 784,
    "bytes": 11628726,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-snapshot-20261130-v6",
    "kind": "dir",
    "files": 853,
    "bytes": 11623669,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-snapshot-20261130-v5",
    "kind": "dir",
    "files": 853,
    "bytes": 11623476,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-snapshot-20261130-v4",
    "kind": "dir",
    "files": 853,
    "bytes": 11623249,
    "cited": 0
  },
  {
    "name": "group-delete-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 784,
    "bytes": 11613883,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-snapshot-20261130-v1",
    "kind": "dir",
    "files": 868,
    "bytes": 11613725,
    "cited": 0
  },
  {
    "name": "group-delete-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 784,
    "bytes": 11606864,
    "cited": 0
  },
  {
    "name": "empty-bin-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 784,
    "bytes": 11589242,
    "cited": 0
  },
  {
    "name": "group-restore-red-snapshot-20261129-v3",
    "kind": "dir",
    "files": 784,
    "bytes": 11577612,
    "cited": 0
  },
  {
    "name": "group-restore-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 784,
    "bytes": 11577579,
    "cited": 0
  },
  {
    "name": "group-restore-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 784,
    "bytes": 11571472,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 784,
    "bytes": 11559728,
    "cited": 0
  },
  {
    "name": "recycle-restore-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 783,
    "bytes": 11551517,
    "cited": 0
  },
  {
    "name": "recycle-restore-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 783,
    "bytes": 11551392,
    "cited": 0
  },
  {
    "name": "entry-delete-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 783,
    "bytes": 11536764,
    "cited": 0
  },
  {
    "name": "history-purge-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 783,
    "bytes": 11521439,
    "cited": 0
  },
  {
    "name": "history-mutation-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 783,
    "bytes": 11513033,
    "cited": 0
  },
  {
    "name": "history-mutation-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 783,
    "bytes": 11510225,
    "cited": 0
  },
  {
    "name": "entry-movement-history-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 783,
    "bytes": 11494772,
    "cited": 0
  },
  {
    "name": "entry-movement-history-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 783,
    "bytes": 11494619,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 783,
    "bytes": 11486401,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-snapshot-20261129-v3",
    "kind": "dir",
    "files": 783,
    "bytes": 11485786,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 783,
    "bytes": 11479830,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 783,
    "bytes": 11479074,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 782,
    "bytes": 11452511,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 782,
    "bytes": 11450520,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 782,
    "bytes": 11448748,
    "cited": 0
  },
  {
    "name": "batch-history-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 781,
    "bytes": 11434748,
    "cited": 0
  },
  {
    "name": "batch-history-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 781,
    "bytes": 11430792,
    "cited": 0
  },
  {
    "name": "batch-history-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 781,
    "bytes": 11429156,
    "cited": 0
  },
  {
    "name": "custom-field-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 780,
    "bytes": 11411129,
    "cited": 0
  },
  {
    "name": "custom-field-red-snapshot-20261129-v3",
    "kind": "dir",
    "files": 780,
    "bytes": 11408930,
    "cited": 0
  },
  {
    "name": "custom-field-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 780,
    "bytes": 11408908,
    "cited": 0
  },
  {
    "name": "custom-field-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 780,
    "bytes": 11406642,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 779,
    "bytes": 11391186,
    "cited": 0
  },
  { "name": "xml-official-source", "kind": "dir", "files": 1263, "bytes": 11379748, "cited": 13 },
  {
    "name": "metadata-history-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 776,
    "bytes": 11371677,
    "cited": 0
  },
  {
    "name": "history-properties-first-snapshot-20261129-v1",
    "kind": "dir",
    "files": 792,
    "bytes": 11369296,
    "cited": 0
  },
  {
    "name": "metadata-history-red-snapshot-20261129-v3",
    "kind": "dir",
    "files": 776,
    "bytes": 11365944,
    "cited": 0
  },
  {
    "name": "metadata-history-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 776,
    "bytes": 11363112,
    "cited": 0
  },
  {
    "name": "metadata-history-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 776,
    "bytes": 11363105,
    "cited": 0
  },
  {
    "name": "history-properties-second-snapshot-20261129-v1",
    "kind": "dir",
    "files": 775,
    "bytes": 11344782,
    "cited": 0
  },
  {
    "name": "history-foreground-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 791,
    "bytes": 11341080,
    "cited": 0
  },
  {
    "name": "history-foreground-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 771,
    "bytes": 11299544,
    "cited": 0
  },
  {
    "name": "window-search-final-snapshot-20261130-v1",
    "kind": "dir",
    "files": 824,
    "bytes": 11250642,
    "cited": 0
  },
  {
    "name": "window-search-green-snapshot-20261130-v2",
    "kind": "dir",
    "files": 824,
    "bytes": 11248762,
    "cited": 0
  },
  {
    "name": "window-search-freeze-snapshot-20261130-v1",
    "kind": "dir",
    "files": 822,
    "bytes": 11212547,
    "cited": 0
  },
  {
    "name": "autotype-safety-final-snapshot-20261130-v1",
    "kind": "dir",
    "files": 817,
    "bytes": 11165203,
    "cited": 0
  },
  {
    "name": "entry-menu-final-snapshot-20261130-v1",
    "kind": "dir",
    "files": 805,
    "bytes": 11055036,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 793,
    "bytes": 10932492,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-snapshot-20261129-v4",
    "kind": "dir",
    "files": 790,
    "bytes": 10829803,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-snapshot-20261129-v3",
    "kind": "dir",
    "files": 790,
    "bytes": 10829730,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-snapshot-20261129-v3",
    "kind": "dir",
    "files": 804,
    "bytes": 10790398,
    "cited": 0
  },
  {
    "name": "drop-back-native-source-v1.tar",
    "kind": "file",
    "files": 1,
    "bytes": 10782720,
    "cited": 0
  },
  {
    "name": "drop-back-native-source-v2.tar",
    "kind": "file",
    "files": 1,
    "bytes": 10782720,
    "cited": 0
  },
  {
    "name": "drop-back-native-source-v3.tar",
    "kind": "file",
    "files": 1,
    "bytes": 10782720,
    "cited": 0
  },
  {
    "name": "menu-layout-source-v2.tar",
    "kind": "file",
    "files": 1,
    "bytes": 10782720,
    "cited": 0
  },
  {
    "name": "entry-duplication-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 784,
    "bytes": 10774336,
    "cited": 0
  },
  {
    "name": "menu-layout-source-v1.tar",
    "kind": "file",
    "files": 1,
    "bytes": 10762240,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-snapshot-20261129-v4",
    "kind": "dir",
    "files": 784,
    "bytes": 10755695,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-snapshot-20261129-v3",
    "kind": "dir",
    "files": 795,
    "bytes": 10710250,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-snapshot-20261129-v1",
    "kind": "dir",
    "files": 795,
    "bytes": 10710215,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-snapshot-20261129-v2",
    "kind": "dir",
    "files": 795,
    "bytes": 10710050,
    "cited": 0
  },
  {
    "name": "deletion-policy-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 778,
    "bytes": 10693023,
    "cited": 0
  },
  {
    "name": "recycle-alignment-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 776,
    "bytes": 10646340,
    "cited": 0
  },
  {
    "name": "group-delete-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 776,
    "bytes": 10621708,
    "cited": 0
  },
  {
    "name": "empty-bin-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 776,
    "bytes": 10602266,
    "cited": 0
  },
  {
    "name": "group-restore-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 776,
    "bytes": 10585705,
    "cited": 0
  },
  {
    "name": "group-restore-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 776,
    "bytes": 10584928,
    "cited": 0
  },
  {
    "name": "group-restore-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 776,
    "bytes": 10584142,
    "cited": 0
  },
  {
    "name": "recycle-restore-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 776,
    "bytes": 10567336,
    "cited": 0
  },
  {
    "name": "entry-delete-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 775,
    "bytes": 10546484,
    "cited": 0
  },
  {
    "name": "history-purge-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 775,
    "bytes": 10532031,
    "cited": 0
  },
  {
    "name": "history-mutation-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 775,
    "bytes": 10520167,
    "cited": 0
  },
  {
    "name": "entry-movement-history-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 775,
    "bytes": 10504933,
    "cited": 0
  },
  {
    "name": "full-editor-history-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 775,
    "bytes": 10493706,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 775,
    "bytes": 10493000,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-integration-20261203-v1",
    "kind": "dir",
    "files": 133,
    "bytes": 10486593,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-final-snapshot-20261129-v2",
    "kind": "dir",
    "files": 774,
    "bytes": 10459695,
    "cited": 0
  },
  {
    "name": "batch-history-final-snapshot-20261129-v2",
    "kind": "dir",
    "files": 773,
    "bytes": 10441867,
    "cited": 0
  },
  {
    "name": "custom-field-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 772,
    "bytes": 10419738,
    "cited": 0
  },
  {
    "name": "autotype-wire-final-snapshot-20261129-v1",
    "kind": "dir",
    "files": 771,
    "bytes": 10400574,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-snapshot-20261129-v4",
    "kind": "dir",
    "files": 771,
    "bytes": 10399597,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-snapshot-20261129-v2",
    "kind": "dir",
    "files": 771,
    "bytes": 10399424,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-snapshot-20261129-v3",
    "kind": "dir",
    "files": 771,
    "bytes": 10399396,
    "cited": 0
  },
  {
    "name": "metadata-history-final-snapshot-20261129-v2",
    "kind": "dir",
    "files": 768,
    "bytes": 10381662,
    "cited": 0
  },
  {
    "name": "history-foreground-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 763,
    "bytes": 10313460,
    "cited": 0
  },
  {
    "name": "history-metadata-probe-snapshot-20261128-v1",
    "kind": "dir",
    "files": 782,
    "bytes": 10306504,
    "cited": 0
  },
  {
    "name": "history-secret-reactivity-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 763,
    "bytes": 10299567,
    "cited": 0
  },
  {
    "name": "history-secret-green-snapshot-20261129-v2",
    "kind": "dir",
    "files": 763,
    "bytes": 10295207,
    "cited": 0
  },
  {
    "name": "history-secret-green-snapshot-20261129-v1",
    "kind": "dir",
    "files": 763,
    "bytes": 10295033,
    "cited": 0
  },
  {
    "name": "history-secret-red-snapshot-20261129-v1",
    "kind": "dir",
    "files": 763,
    "bytes": 10292865,
    "cited": 0
  },
  {
    "name": "drop-back-native-snapshot-v2",
    "kind": "dir",
    "files": 755,
    "bytes": 10162159,
    "cited": 0
  },
  { "name": "menu-layout-snapshot-v1", "kind": "dir", "files": 769, "bytes": 10156828, "cited": 0 },
  {
    "name": "batches-25-30-integration-attempt-20261130-v1",
    "kind": "dir",
    "files": 108,
    "bytes": 9435182,
    "cited": 0
  },
  { "name": "xml-keepass-source.zip", "kind": "file", "files": 1, "bytes": 5266426, "cited": 0 },
  {
    "name": "group-autotype-231-239-integration-20261203-v1",
    "kind": "dir",
    "files": 32,
    "bytes": 4701910,
    "cited": 0
  },
  { "name": "bitwarden-uri-packages", "kind": "dir", "files": 109, "bytes": 4013157, "cited": 0 },
  { "name": "escape-snapshot-v1.zip", "kind": "file", "files": 1, "bytes": 3504162, "cited": 0 },
  {
    "name": "batches-31-36-integration-evidence-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2512358,
    "cited": 0
  },
  {
    "name": "batches-37-42-documentation-formatted-overlay-20261201-v1",
    "kind": "dir",
    "files": 21,
    "bytes": 2277145,
    "cited": 0
  },
  {
    "name": "batches-37-42-documentation-overlay-20261201-v1",
    "kind": "dir",
    "files": 21,
    "bytes": 2267740,
    "cited": 0
  },
  {
    "name": "batches-37-42-integration-evidence-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2251006,
    "cited": 0
  },
  {
    "name": "search-tag-menu-153-165-official-20261202-v1",
    "kind": "dir",
    "files": 14,
    "bytes": 2047854,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-166-182-integration-preparation-20261202-v1",
    "kind": "dir",
    "files": 11,
    "bytes": 1505588,
    "cited": 0
  },
  {
    "name": "transform-reorder-240-244-fixture-root-integration-20261203-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 1488067,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-root-integration-20261203-v1",
    "kind": "dir",
    "files": 9,
    "bytes": 1370465,
    "cited": 0
  },
  {
    "name": "group-repair-root-integration-20261203-v2",
    "kind": "dir",
    "files": 5,
    "bytes": 1268549,
    "cited": 0
  },
  {
    "name": "batches-31-36-documentation-overlay-20261130-v1",
    "kind": "dir",
    "files": 11,
    "bytes": 1116057,
    "cited": 0
  },
  {
    "name": "search-tag-menu-153-165-gate-20261202-v1",
    "kind": "dir",
    "files": 126,
    "bytes": 1077412,
    "cited": 0
  },
  {
    "name": "bitwarden-clients-reference",
    "kind": "dir",
    "files": 97,
    "bytes": 1004143,
    "cited": 0
  },
  {
    "name": "batches-25-30-integration-evidence-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1002946,
    "cited": 0
  },
  {
    "name": "batches-43-60-frontend-continuation-20261201-v1-selection.json",
    "kind": "file",
    "files": 1,
    "bytes": 941876,
    "cited": 0
  },
  {
    "name": "encrypted-export-88-90-preparation-20261201-v1",
    "kind": "dir",
    "files": 71,
    "bytes": 908475,
    "cited": 0
  },
  {
    "name": "entry-batch-274-286-own-fixture-repair-20261204-v1",
    "kind": "dir",
    "files": 13,
    "bytes": 890574,
    "cited": 0
  },
  {
    "name": "entry-icons-rpc-root-integration-20261204-v2",
    "kind": "dir",
    "files": 1,
    "bytes": 877858,
    "cited": 0
  },
  {
    "name": "group-export-259-root-integration-20261203-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 733568,
    "cited": 0
  },
  {
    "name": "group-properties-197-209-seal-20261203-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 728347,
    "cited": 0
  },
  {
    "name": "entry-duplication-patch-reconstruction-20261129-v1",
    "kind": "dir",
    "files": 78,
    "bytes": 674225,
    "cited": 0
  },
  {
    "name": "xml-patch-reconstruction-175b6a9b",
    "kind": "dir",
    "files": 78,
    "bytes": 650305,
    "cited": 0
  },
  {
    "name": "xml-patch-reconstruction-final-fb512ae3",
    "kind": "dir",
    "files": 78,
    "bytes": 650305,
    "cited": 0
  },
  {
    "name": "deletion-policy-vendor-reconstruction-20261129-v1",
    "kind": "dir",
    "files": 60,
    "bytes": 638608,
    "cited": 0
  },
  {
    "name": "keepass-xml-import-reconstructed-1795728067892",
    "kind": "dir",
    "files": 60,
    "bytes": 635828,
    "cited": 0
  },
  {
    "name": "xml-import-minimal-reconstruction-1795728137128",
    "kind": "dir",
    "files": 60,
    "bytes": 635828,
    "cited": 0
  },
  {
    "name": "keepass-xml-import-reconstructed-1795727608851",
    "kind": "dir",
    "files": 60,
    "bytes": 635642,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-red-source-20261129-v2",
    "kind": "dir",
    "files": 3,
    "bytes": 625244,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-red-source-20261129-v3",
    "kind": "dir",
    "files": 3,
    "bytes": 625237,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-red-source-20261129-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 624194,
    "cited": 0
  },
  {
    "name": "keepass-index-meta-1795703356552",
    "kind": "dir",
    "files": 60,
    "bytes": 613280,
    "cited": 0
  },
  {
    "name": "keepass-master-meta-reconstructed-1795702902239",
    "kind": "dir",
    "files": 60,
    "bytes": 613280,
    "cited": 0
  },
  {
    "name": "keepass-group-order-reconstructed-1795682053411",
    "kind": "dir",
    "files": 60,
    "bytes": 610272,
    "cited": 0
  },
  {
    "name": "keepass-benchmark-reconstructed-1795678108853",
    "kind": "dir",
    "files": 60,
    "bytes": 608483,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-source-reuse-20261203-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 558646,
    "cited": 0
  },
  {
    "name": "entry-batch-official-257-273-20261203-v1",
    "kind": "dir",
    "files": 10,
    "bytes": 556404,
    "cited": 0
  },
  { "name": "keepass-benchmark-original", "kind": "dir", "files": 60, "bytes": 537649, "cited": 0 },
  {
    "name": "entry-batch-official-274-286-20261204-v2",
    "kind": "dir",
    "files": 9,
    "bytes": 521206,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-frontend-reuse-plan-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 519701,
    "cited": 0
  },
  {
    "name": "window-search-preview-montage-light-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 513184,
    "cited": 0
  },
  {
    "name": "group-batch-official-245-256-20261203-v5",
    "kind": "dir",
    "files": 10,
    "bytes": 484109,
    "cited": 0
  },
  {
    "name": "group-batch-official-245-256-20261203-v6",
    "kind": "dir",
    "files": 9,
    "bytes": 480133,
    "cited": 0
  },
  {
    "name": "group-batch-official-245-256-20261203-v4",
    "kind": "dir",
    "files": 8,
    "bytes": 477392,
    "cited": 0
  },
  {
    "name": "group-batch-official-245-256-20261203-v3",
    "kind": "dir",
    "files": 8,
    "bytes": 476135,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-official-20261203-v1",
    "kind": "dir",
    "files": 10,
    "bytes": 475543,
    "cited": 0
  },
  {
    "name": "entry-batch-official-287-307-20261204-v1",
    "kind": "dir",
    "files": 12,
    "bytes": 472950,
    "cited": 1
  },
  {
    "name": "tag-quick-edit-166-182-repair-integration-20261202-v1",
    "kind": "dir",
    "files": 15,
    "bytes": 459193,
    "cited": 0
  },
  {
    "name": "batches-19-24-preparation-20261130-v1",
    "kind": "dir",
    "files": 25,
    "bytes": 458398,
    "cited": 0
  },
  {
    "name": "advanced-search-103-126-official-20261202-v3",
    "kind": "dir",
    "files": 10,
    "bytes": 435264,
    "cited": 0
  },
  {
    "name": "advanced-search-103-126-official-20261202-v2",
    "kind": "dir",
    "files": 8,
    "bytes": 429457,
    "cited": 0
  },
  {
    "name": "advanced-search-103-126-official-20261202-v1",
    "kind": "dir",
    "files": 8,
    "bytes": 428727,
    "cited": 0
  },
  {
    "name": "batches-43-60-gate-repair-application-20261201-v1",
    "kind": "dir",
    "files": 24,
    "bytes": 424512,
    "cited": 0
  },
  {
    "name": "formal-requirement-gaps-20261205-v1",
    "kind": "dir",
    "files": 7,
    "bytes": 422648,
    "cited": 1
  },
  {
    "name": "advanced-search-103-129-official-20261202-v1",
    "kind": "dir",
    "files": 10,
    "bytes": 418214,
    "cited": 0
  },
  {
    "name": "group-batch-official-245-256-20261203-v1",
    "kind": "dir",
    "files": 6,
    "bytes": 408887,
    "cited": 0
  },
  {
    "name": "password-reference-official-results-20261202-v4",
    "kind": "dir",
    "files": 10,
    "bytes": 406616,
    "cited": 0
  },
  {
    "name": "window-search-preview-montage-custom-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 402547,
    "cited": 0
  },
  {
    "name": "password-reference-official-results-20261202-v3",
    "kind": "dir",
    "files": 9,
    "bytes": 401895,
    "cited": 0
  },
  {
    "name": "password-reference-official-results-20261202-v2",
    "kind": "dir",
    "files": 9,
    "bytes": 401765,
    "cited": 0
  },
  {
    "name": "password-reference-official-results-20261202-v1",
    "kind": "dir",
    "files": 9,
    "bytes": 400979,
    "cited": 0
  },
  {
    "name": "search-menu-regex-139-152-official-20261202-v2",
    "kind": "dir",
    "files": 10,
    "bytes": 393434,
    "cited": 0
  },
  {
    "name": "window-search-preview-montage-dark-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 390927,
    "cited": 0
  },
  {
    "name": "recent-text-97-102-official-casing-20261202-v2",
    "kind": "dir",
    "files": 8,
    "bytes": 388031,
    "cited": 0
  },
  {
    "name": "advanced-search-103-120-official-20261202-v2",
    "kind": "dir",
    "files": 10,
    "bytes": 383620,
    "cited": 0
  },
  {
    "name": "search-menu-regex-139-152-official-20261202-v3",
    "kind": "dir",
    "files": 8,
    "bytes": 381827,
    "cited": 0
  },
  {
    "name": "search-menu-regex-139-152-official-20261202-v1",
    "kind": "dir",
    "files": 7,
    "bytes": 379057,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-source-reuse-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 373790,
    "cited": 0
  },
  {
    "name": "advanced-search-103-120-official-20261202-v1",
    "kind": "dir",
    "files": 6,
    "bytes": 372672,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-seal-20261203-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 367797,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-seal-20261203-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 367245,
    "cited": 0
  },
  {
    "name": "group-autotype-210-230-seal-20261203-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 356397,
    "cited": 0
  },
  { "name": "xml-official-library.dll", "kind": "file", "files": 1, "bytes": 356352, "cited": 0 },
  {
    "name": "group-autotype-210-230-final-staged-20261203-v1.diff",
    "kind": "file",
    "files": 1,
    "bytes": 328074,
    "cited": 0
  },
  {
    "name": "deletion-policy-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 293478,
    "cited": 0
  },
  {
    "name": "group-delete-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 290488,
    "cited": 0
  },
  {
    "name": "empty-bin-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 289399,
    "cited": 0
  },
  {
    "name": "autotype-matching-green-continuation-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 288712,
    "cited": 0
  },
  {
    "name": "group-restore-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 288538,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 287608,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-verify-continuation-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 287382,
    "cited": 0
  },
  {
    "name": "entry-delete-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 286600,
    "cited": 0
  },
  {
    "name": "history-purge-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 285539,
    "cited": 0
  },
  {
    "name": "history-mutation-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 284805,
    "cited": 0
  },
  {
    "name": "entry-movement-history-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 284076,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-verify-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 283393,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-final-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 282349,
    "cited": 0
  },
  {
    "name": "batch-history-final-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 281383,
    "cited": 0
  },
  {
    "name": "custom-field-final-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 280083,
    "cited": 0
  },
  {
    "name": "autotype-wire-final-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 279241,
    "cited": 0
  },
  {
    "name": "metadata-history-final-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 278631,
    "cited": 0
  },
  {
    "name": "history-properties-final-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 277685,
    "cited": 0
  },
  {
    "name": "history-metadata-verify-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 276560,
    "cited": 0
  },
  {
    "name": "history-foreground-final-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 276483,
    "cited": 0
  },
  {
    "name": "history-secret-final-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 275704,
    "cited": 0
  },
  {
    "name": "history-secret-final-verify-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 275530,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 275093,
    "cited": 0
  },
  {
    "name": "group-times-full-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 275012,
    "cited": 0
  },
  {
    "name": "history-metadata-verify-20261128-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 274344,
    "cited": 0
  },
  {
    "name": "history-creation-full-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 273514,
    "cited": 0
  },
  {
    "name": "group-times-full-20261128-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 273414,
    "cited": 0
  },
  {
    "name": "merge-times-full-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 272975,
    "cited": 0
  },
  {
    "name": "merge-undated-full-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 271813,
    "cited": 0
  },
  { "name": "continue-full-v2.log", "kind": "file", "files": 1, "bytes": 271614, "cited": 0 },
  { "name": "linked-fields-full-v2.log", "kind": "file", "files": 1, "bytes": 271414, "cited": 0 },
  { "name": "continue-full-v3.log", "kind": "file", "files": 1, "bytes": 271320, "cited": 0 },
  { "name": "continue-full-v1.log", "kind": "file", "files": 1, "bytes": 270182, "cited": 0 },
  {
    "name": "batches-25-30-affected-frontend-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 269828,
    "cited": 0
  },
  {
    "name": "drop-back-native-full-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 268218,
    "cited": 0
  },
  {
    "name": "drop-back-native-full-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 266428,
    "cited": 0
  },
  { "name": "webdav-xml-full-v1.log", "kind": "file", "files": 1, "bytes": 266005, "cited": 0 },
  { "name": "linked-fields-full-v3.log", "kind": "file", "files": 1, "bytes": 265683, "cited": 0 },
  { "name": "webdav-status-full-v1.log", "kind": "file", "files": 1, "bytes": 265319, "cited": 0 },
  {
    "name": "escape-snapshot-full-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 264659,
    "cited": 0
  },
  { "name": "linked-fields-full-v5.log", "kind": "file", "files": 1, "bytes": 264643, "cited": 0 },
  {
    "name": "escape-snapshot-full-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 264626,
    "cited": 0
  },
  {
    "name": "bitwarden-uri-verify-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 263732,
    "cited": 0
  },
  { "name": "subgroup-full-v1.log", "kind": "file", "files": 1, "bytes": 263266, "cited": 0 },
  {
    "name": "merge-history-expiry-full-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 262618,
    "cited": 0
  },
  {
    "name": "bitwarden-uri-verify-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 262384,
    "cited": 0
  },
  {
    "name": "bitwarden-uri-verify-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 262332,
    "cited": 0
  },
  {
    "name": "bitwarden-uri-verify-v5.log",
    "kind": "file",
    "files": 1,
    "bytes": 262291,
    "cited": 0
  },
  { "name": "uri-patterns-verify-v2.log", "kind": "file", "files": 1, "bytes": 261299, "cited": 0 },
  { "name": "uri-patterns-verify-v1.log", "kind": "file", "files": 1, "bytes": 259978, "cited": 0 },
  {
    "name": "group-times-evidence-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 259637,
    "cited": 0
  },
  {
    "name": "bitwarden-native-verify-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 259552,
    "cited": 0
  },
  { "name": "xml-import-verify.log", "kind": "file", "files": 1, "bytes": 258027, "cited": 0 },
  {
    "name": "xml-import-verify-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 257514,
    "cited": 0
  },
  { "name": "xml-export-verify.log", "kind": "file", "files": 1, "bytes": 255554, "cited": 0 },
  { "name": "quick-find-verify.log", "kind": "file", "files": 1, "bytes": 254821, "cited": 0 },
  { "name": "file-reload-verify-2.log", "kind": "file", "files": 1, "bytes": 253316, "cited": 0 },
  { "name": "file-reload-verify-3.log", "kind": "file", "files": 1, "bytes": 253233, "cited": 0 },
  { "name": "local-backup-verify.log", "kind": "file", "files": 1, "bytes": 252871, "cited": 0 },
  {
    "name": "local-backup-verify-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 252331,
    "cited": 0
  },
  { "name": "master-key-open-verify.log", "kind": "file", "files": 1, "bytes": 250610, "cited": 0 },
  { "name": "backup-path-verify.log", "kind": "file", "files": 1, "bytes": 250385, "cited": 0 },
  { "name": "logging-verify.log", "kind": "file", "files": 1, "bytes": 249631, "cited": 0 },
  { "name": "keyfile-search-verify.log", "kind": "file", "files": 1, "bytes": 249321, "cited": 0 },
  {
    "name": "master-key-expiry-verify.log",
    "kind": "file",
    "files": 1,
    "bytes": 246416,
    "cited": 0
  },
  {
    "name": "master-key-force-consume-verify-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 245694,
    "cited": 0
  },
  {
    "name": "master-key-force-once-verify.log",
    "kind": "file",
    "files": 1,
    "bytes": 245479,
    "cited": 0
  },
  { "name": "master-key-time-verify.log", "kind": "file", "files": 1, "bytes": 244847, "cited": 0 },
  {
    "name": "master-key-tries-verify-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 244256,
    "cited": 0
  },
  { "name": "tls125-full-verify.log", "kind": "file", "files": 1, "bytes": 243722, "cited": 0 },
  { "name": "kdf-open-full-verify.log", "kind": "file", "files": 1, "bytes": 242309, "cited": 0 },
  { "name": "weak-kdf-final-verify.log", "kind": "file", "files": 1, "bytes": 240220, "cited": 0 },
  { "name": "weak-kdf-full-verify.log", "kind": "file", "files": 1, "bytes": 240194, "cited": 0 },
  {
    "name": "close-final-full-verify.log",
    "kind": "file",
    "files": 1,
    "bytes": 238491,
    "cited": 0
  },
  { "name": "close-full-verify.log", "kind": "file", "files": 1, "bytes": 238480, "cited": 0 },
  {
    "name": "password-repeat-full-verify.log",
    "kind": "file",
    "files": 1,
    "bytes": 235485,
    "cited": 0
  },
  { "name": "group-move-full-verify.log", "kind": "file", "files": 1, "bytes": 234932, "cited": 0 },
  { "name": "kdf-full-verify-2.log", "kind": "file", "files": 1, "bytes": 232511, "cited": 0 },
  { "name": "verify-ivory-light.log", "kind": "file", "files": 1, "bytes": 231553, "cited": 0 },
  {
    "name": "verify-white-gray-light.log",
    "kind": "file",
    "files": 1,
    "bytes": 231360,
    "cited": 0
  },
  {
    "name": "verify-global-url-template.log",
    "kind": "file",
    "files": 1,
    "bytes": 230635,
    "cited": 0
  },
  {
    "name": "verify-ivory-light-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 230512,
    "cited": 0
  },
  { "name": "verify-s119.log", "kind": "file", "files": 1, "bytes": 229909, "cited": 0 },
  { "name": "verify-light-glass.log", "kind": "file", "files": 1, "bytes": 229451, "cited": 0 },
  { "name": "verify-s123.log", "kind": "file", "files": 1, "bytes": 229270, "cited": 0 },
  { "name": "verify-s122.log", "kind": "file", "files": 1, "bytes": 228891, "cited": 0 },
  { "name": "verify-s121.log", "kind": "file", "files": 1, "bytes": 228740, "cited": 0 },
  { "name": "verify-s124.log", "kind": "file", "files": 1, "bytes": 227940, "cited": 0 },
  { "name": "verify-s120.log", "kind": "file", "files": 1, "bytes": 227686, "cited": 0 },
  {
    "name": "entry-batch-287-307-baseline-20261204-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 226148,
    "cited": 0
  },
  {
    "name": "auto-reload-official-MainForm_Functions.cs",
    "kind": "file",
    "files": 1,
    "bytes": 223029,
    "cited": 0
  },
  {
    "name": "official-MainForm_Functions.cs",
    "kind": "file",
    "files": 1,
    "bytes": 223029,
    "cited": 0
  },
  {
    "name": "menu-layout-browser-green-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 220222,
    "cited": 0
  },
  {
    "name": "entry-batch-274-286-baseline-20261204-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 220061,
    "cited": 0
  },
  {
    "name": "autotype-safety-evidence-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 218414,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-acceptance-only-extraction-20261203-v1",
    "kind": "dir",
    "files": 5,
    "bytes": 218053,
    "cited": 0
  },
  {
    "name": "window-search-staged-source-check-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 217649,
    "cited": 0
  },
  {
    "name": "batches-31-36-commit-receipt-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 217384,
    "cited": 0
  },
  {
    "name": "batches-4-12-fixture-repair-20261130-v1",
    "kind": "dir",
    "files": 18,
    "bytes": 216582,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-baseline-20261203-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 215707,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-baseline-20261203-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 208971,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 208357,
    "cited": 0
  },
  {
    "name": "batches-37-42-commit-receipt-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 205282,
    "cited": 0
  },
  {
    "name": "batches-4-12-stage-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 203483,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-results-20261130-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 195967,
    "cited": 0
  },
  {
    "name": "window-search-commit-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 192743,
    "cited": 0
  },
  {
    "name": "batches-25-30-commit-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 192176,
    "cited": 0
  },
  {
    "name": "icon-management-183-196-source-20261202-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 190431,
    "cited": 0
  },
  {
    "name": "batches-19-24-commit-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 189196,
    "cited": 0
  },
  {
    "name": "entry-menu-verify-check-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 187839,
    "cited": 0
  },
  {
    "name": "batches-13-18-commit-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 185763,
    "cited": 0
  },
  {
    "name": "batches-43-60-source-manifest-20261201-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 184362,
    "cited": 0
  },
  {
    "name": "batches-43-60-source-manifest-20261201-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 183901,
    "cited": 0
  },
  {
    "name": "wmf-roundrect-primary-source",
    "kind": "dir",
    "files": 5,
    "bytes": 183847,
    "cited": 0
  },
  {
    "name": "native-webview-feasibility-preparation-20261207-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 180754,
    "cited": 0
  },
  {
    "name": "batches-43-60-source-manifest-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 180654,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 177404,
    "cited": 0
  },
  { "name": "tls125-before-Cargo.lock", "kind": "file", "files": 1, "bytes": 176662, "cited": 0 },
  {
    "name": "batches-37-42-source-manifest-20261201-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 171827,
    "cited": 0
  },
  {
    "name": "batches-37-42-source-manifest-20261201-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 170851,
    "cited": 0
  },
  {
    "name": "batches-37-42-source-manifest-20261201-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 169770,
    "cited": 0
  },
  {
    "name": "batches-37-42-source-manifest-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 168482,
    "cited": 0
  },
  {
    "name": "batches-31-36-source-manifest-20261130-v5.json",
    "kind": "file",
    "files": 1,
    "bytes": 168148,
    "cited": 0
  },
  {
    "name": "menu-layout-browser-red-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 168002,
    "cited": 0
  },
  {
    "name": "batches-31-36-source-manifest-20261130-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 167419,
    "cited": 0
  },
  {
    "name": "batches-31-36-source-manifest-20261130-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 167419,
    "cited": 0
  },
  {
    "name": "batches-31-36-source-manifest-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 167418,
    "cited": 0
  },
  {
    "name": "batches-31-36-source-manifest-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 167188,
    "cited": 0
  },
  {
    "name": "format-entry-batch-287-307-native-repair-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 166472,
    "cited": 0
  },
  {
    "name": "continue-light-zh-CN-1280-v1-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 164791,
    "cited": 0
  },
  {
    "name": "continue-light-zh-CN-1280-v2-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 164791,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-results-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 164569,
    "cited": 0
  },
  {
    "name": "batches-25-30-source-manifest-20261130-v5.json",
    "kind": "file",
    "files": 1,
    "bytes": 163889,
    "cited": 0
  },
  {
    "name": "batches-25-30-source-manifest-20261130-v6.json",
    "kind": "file",
    "files": 1,
    "bytes": 163889,
    "cited": 0
  },
  {
    "name": "batches-25-30-source-manifest-20261130-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 163630,
    "cited": 0
  },
  {
    "name": "batches-25-30-source-manifest-20261130-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 163395,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-keyboard-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 163198,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-keyboard-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 163198,
    "cited": 0
  },
  {
    "name": "batches-25-30-source-manifest-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 162940,
    "cited": 0
  },
  {
    "name": "batches-25-30-source-manifest-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 162710,
    "cited": 0
  },
  {
    "name": "subgroup-light-zh-CN-1280-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 161930,
    "cited": 0
  },
  {
    "name": "entry-duplication-patch-candidate-20261129-v1.patch",
    "kind": "file",
    "files": 1,
    "bytes": 161334,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-display-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 160404,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-display-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 160404,
    "cited": 0
  },
  { "name": "tldts-readable.js", "kind": "file", "files": 1, "bytes": 160092, "cited": 0 },
  {
    "name": "batches-19-24-source-manifest-20261130-v5.json",
    "kind": "file",
    "files": 1,
    "bytes": 159555,
    "cited": 0
  },
  {
    "name": "menu-layout-browser-green-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 157849,
    "cited": 0
  },
  {
    "name": "batches-19-24-source-manifest-20261130-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 157612,
    "cited": 0
  },
  {
    "name": "batches-13-18-source-manifest-20261130-v5.json",
    "kind": "file",
    "files": 1,
    "bytes": 157498,
    "cited": 0
  },
  {
    "name": "batches-19-24-source-manifest-20261130-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 157139,
    "cited": 0
  },
  {
    "name": "window-search-preview-display-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 157022,
    "cited": 0
  },
  {
    "name": "batches-19-24-source-manifest-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 156645,
    "cited": 0
  },
  {
    "name": "entry-menu-evidence-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 156468,
    "cited": 0
  },
  {
    "name": "batches-37-42-verification-affected-repair-20261201-v2",
    "kind": "dir",
    "files": 13,
    "bytes": 156425,
    "cited": 0
  },
  {
    "name": "batches-19-24-source-manifest-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 156178,
    "cited": 0
  },
  {
    "name": "batches-43-60-frontend-red-repair-20261201-v1",
    "kind": "dir",
    "files": 19,
    "bytes": 155383,
    "cited": 0
  },
  {
    "name": "batches-13-18-source-manifest-20261130-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 155083,
    "cited": 0
  },
  {
    "name": "batches-13-18-source-manifest-20261130-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 155083,
    "cited": 0
  },
  {
    "name": "master-key-force-consume-verify.log",
    "kind": "file",
    "files": 1,
    "bytes": 154924,
    "cited": 0
  },
  {
    "name": "batches-13-18-source-manifest-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 154845,
    "cited": 0
  },
  {
    "name": "batches-13-18-source-manifest-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 154098,
    "cited": 0
  },
  {
    "name": "batches-4-12-source-manifest-20261130-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 153103,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v4-working-manifest.json",
    "kind": "file",
    "files": 1,
    "bytes": 152356,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-results-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 152103,
    "cited": 0
  },
  {
    "name": "continue-light-zh-CN-1280-v2-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 152031,
    "cited": 0
  },
  {
    "name": "batches-4-12-source-manifest-20261130-v7.json",
    "kind": "file",
    "files": 1,
    "bytes": 151993,
    "cited": 0
  },
  {
    "name": "continue-light-zh-CN-1280-v1-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 151540,
    "cited": 0
  },
  {
    "name": "batches-4-12-source-manifest-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 150866,
    "cited": 0
  },
  {
    "name": "batches-4-12-source-manifest-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 150757,
    "cited": 0
  },
  {
    "name": "autotype-matching-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 150736,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v3-working-manifest.json",
    "kind": "file",
    "files": 1,
    "bytes": 150574,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v1-working-manifest.json",
    "kind": "file",
    "files": 1,
    "bytes": 150521,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v2-working-manifest.json",
    "kind": "file",
    "files": 1,
    "bytes": 150334,
    "cited": 0
  },
  {
    "name": "batches-4-12-source-manifest-20261130-v6.json",
    "kind": "file",
    "files": 1,
    "bytes": 150211,
    "cited": 0
  },
  {
    "name": "batches-4-12-source-manifest-20261130-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 150158,
    "cited": 0
  },
  {
    "name": "batches-4-12-source-manifest-20261130-v5.json",
    "kind": "file",
    "files": 1,
    "bytes": 149971,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 149510,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-1280-display-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 149211,
    "cited": 0
  },
  { "name": "kdf-full-verify-1.log", "kind": "file", "files": 1, "bytes": 148338, "cited": 0 },
  {
    "name": "window-search-integration-freeze-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 146138,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-settings-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 145607,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-custom-en-1280-20261130-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 145595,
    "cited": 0
  },
  {
    "name": "metadata-history-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 144985,
    "cited": 0
  },
  {
    "name": "metadata-history-red-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 144985,
    "cited": 0
  },
  {
    "name": "window-search-check-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 144319,
    "cited": 0
  },
  {
    "name": "window-search-final-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 144319,
    "cited": 0
  },
  {
    "name": "window-search-green-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 144319,
    "cited": 0
  },
  {
    "name": "window-search-green-snapshot-sources-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 144319,
    "cited": 0
  },
  {
    "name": "window-search-green-snapshot-sources-20261130-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 144319,
    "cited": 0
  },
  {
    "name": "batches-4-12-evidence-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 144285,
    "cited": 0
  },
  {
    "name": "batches-25-30-preparation-20261130-v1",
    "kind": "dir",
    "files": 25,
    "bytes": 144093,
    "cited": 0
  },
  {
    "name": "history-metadata-evidence-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 144000,
    "cited": 0
  },
  {
    "name": "window-search-freeze-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 143987,
    "cited": 0
  },
  {
    "name": "history-foreground-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 143214,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-keyboard-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 141323,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-custom-en-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 140580,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-dark-en-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 140580,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 137939,
    "cited": 0
  },
  {
    "name": "batches-43-60-integration-attempt-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 137538,
    "cited": 0
  },
  { "name": "subgroup-debug-v1.png", "kind": "file", "files": 1, "bytes": 137334, "cited": 0 },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 137017,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-final-staged-20261203-v1.diff",
    "kind": "file",
    "files": 1,
    "bytes": 137010,
    "cited": 0
  },
  {
    "name": "subgroup-dark-en-1280-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 136475,
    "cited": 0
  },
  {
    "name": "subgroup-light-zh-CN-1280-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 135748,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-keyboard-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 135254,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-final-evidence-manifest-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 133978,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-light-1280-security-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 133855,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 133433,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-light-1280-security-0-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 133417,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-display-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 133186,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 133097,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-light-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 133079,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-1280-appearance-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 133079,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-light-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 133073,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 131538,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 131311,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-database-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 131180,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-database-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 131180,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 131108,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 130649,
    "cited": 0
  },
  {
    "name": "history-secret-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 130554,
    "cited": 0
  },
  {
    "name": "window-search-preview-display-custom-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 130120,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v2-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 128776,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-display-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 128718,
    "cited": 0
  },
  {
    "name": "autotype-safety-staged-source-check-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 127834,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v2-test-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 126993,
    "cited": 0
  },
  {
    "name": "batches-37-42-verification-affected-repair-20261201-v1",
    "kind": "dir",
    "files": 7,
    "bytes": 126795,
    "cited": 0
  },
  {
    "name": "autotype-domain-native-diagnostic-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 126283,
    "cited": 0
  },
  {
    "name": "window-search-preview-display-dark-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 125946,
    "cited": 0
  },
  {
    "name": "autotype-safety-check-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 125811,
    "cited": 0
  },
  {
    "name": "autotype-safety-final-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 125811,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 125811,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-snapshot-sources-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 125811,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-snapshot-sources-20261130-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 125811,
    "cited": 0
  },
  {
    "name": "batches-37-42-verification-owned-freeze-20261201-v1",
    "kind": "dir",
    "files": 12,
    "bytes": 125773,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 125408,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-remaining-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 124648,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-1280-display-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 124174,
    "cited": 0
  },
  {
    "name": "entry-menu-check-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 123934,
    "cited": 0
  },
  {
    "name": "entry-menu-final-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 123934,
    "cited": 0
  },
  {
    "name": "entry-menu-green-snapshot-sources-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 123934,
    "cited": 0
  },
  {
    "name": "entry-menu-green-snapshot-sources-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 123934,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v1-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 123635,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-rust-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 123519,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-rust-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 123207,
    "cited": 0
  },
  { "name": "keepass-index-meta.patch", "kind": "file", "files": 1, "bytes": 122711, "cited": 0 },
  {
    "name": "history-creation-evidence-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 122647,
    "cited": 0
  },
  {
    "name": "merge-times-evidence-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 122151,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 122006,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 122006,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 122006,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-snapshot-sources-20261129-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 122006,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 122006,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-check-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 121848,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-results-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 121788,
    "cited": 0
  },
  {
    "name": "autotype-matching-check-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 121544,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 121544,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 121544,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 121544,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-snapshot-sources-20261129-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 121544,
    "cited": 0
  },
  {
    "name": "autotype-matching-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 121544,
    "cited": 0
  },
  {
    "name": "autotype-matching-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 121544,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-custom-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 121372,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 120585,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 120585,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 120585,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-snapshot-sources-20261129-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 120585,
    "cited": 0
  },
  {
    "name": "entry-duplication-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 120585,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 120585,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 120585,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 120585,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-settings-custom-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 120223,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-test-rust-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 120180,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-custom-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 119982,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-custom-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 119982,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-1280-appearance-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 119982,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-1280-display-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 119905,
    "cited": 0
  },
  {
    "name": "merge-undated-evidence-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119644,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119638,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119638,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 119638,
    "cited": 0
  },
  {
    "name": "deletion-policy-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119638,
    "cited": 0
  },
  {
    "name": "deletion-policy-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119638,
    "cited": 0
  },
  {
    "name": "deletion-policy-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119638,
    "cited": 0
  },
  {
    "name": "recycle-alignment-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119337,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119337,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119337,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 119337,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-sources-20261129-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 119337,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-sources-20261129-v5.json",
    "kind": "file",
    "files": 1,
    "bytes": 119337,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-sources-20261129-v6.json",
    "kind": "file",
    "files": 1,
    "bytes": 119337,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-snapshot-sources-20261129-v7.json",
    "kind": "file",
    "files": 1,
    "bytes": 119337,
    "cited": 0
  },
  {
    "name": "recycle-restore-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119335,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119335,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119335,
    "cited": 0
  },
  {
    "name": "group-restore-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119333,
    "cited": 0
  },
  {
    "name": "group-restore-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119333,
    "cited": 0
  },
  {
    "name": "group-restore-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119333,
    "cited": 0
  },
  {
    "name": "group-restore-green-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 119333,
    "cited": 0
  },
  {
    "name": "group-delete-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119332,
    "cited": 0
  },
  {
    "name": "group-delete-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119332,
    "cited": 0
  },
  {
    "name": "group-delete-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119332,
    "cited": 0
  },
  {
    "name": "group-restore-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119331,
    "cited": 0
  },
  {
    "name": "group-restore-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119331,
    "cited": 0
  },
  {
    "name": "group-restore-red-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 119331,
    "cited": 0
  },
  {
    "name": "group-delete-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119330,
    "cited": 0
  },
  {
    "name": "empty-bin-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119329,
    "cited": 0
  },
  {
    "name": "empty-bin-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119329,
    "cited": 0
  },
  {
    "name": "empty-bin-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119327,
    "cited": 0
  },
  {
    "name": "entry-movement-history-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119193,
    "cited": 0
  },
  {
    "name": "entry-movement-history-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119193,
    "cited": 0
  },
  {
    "name": "entry-movement-history-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119191,
    "cited": 0
  },
  {
    "name": "entry-movement-history-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119191,
    "cited": 0
  },
  {
    "name": "full-editor-history-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119190,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119190,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119190,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 119190,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119188,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119188,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 119188,
    "cited": 0
  },
  {
    "name": "history-mutation-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119187,
    "cited": 0
  },
  {
    "name": "history-mutation-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119187,
    "cited": 0
  },
  {
    "name": "history-mutation-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119185,
    "cited": 0
  },
  {
    "name": "history-mutation-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119185,
    "cited": 0
  },
  {
    "name": "history-purge-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119184,
    "cited": 0
  },
  {
    "name": "history-purge-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119184,
    "cited": 0
  },
  {
    "name": "recycle-restore-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119184,
    "cited": 0
  },
  {
    "name": "recycle-restore-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119184,
    "cited": 0
  },
  {
    "name": "entry-delete-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119183,
    "cited": 0
  },
  {
    "name": "entry-delete-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119183,
    "cited": 0
  },
  {
    "name": "history-purge-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119182,
    "cited": 0
  },
  {
    "name": "entry-delete-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119181,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119032,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-final-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119032,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119032,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 119030,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 119030,
    "cited": 0
  },
  {
    "name": "batch-history-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118856,
    "cited": 0
  },
  {
    "name": "batch-history-final-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 118856,
    "cited": 0
  },
  {
    "name": "batch-history-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118856,
    "cited": 0
  },
  {
    "name": "batch-history-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118854,
    "cited": 0
  },
  {
    "name": "batch-history-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 118854,
    "cited": 0
  },
  {
    "name": "custom-field-red-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 118762,
    "cited": 0
  },
  {
    "name": "custom-field-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118699,
    "cited": 0
  },
  {
    "name": "custom-field-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118699,
    "cited": 0
  },
  {
    "name": "custom-field-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 118699,
    "cited": 0
  },
  {
    "name": "custom-field-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118697,
    "cited": 0
  },
  {
    "name": "custom-field-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 118697,
    "cited": 0
  },
  {
    "name": "autotype-wire-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118537,
    "cited": 0
  },
  {
    "name": "autotype-wire-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118537,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118535,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 118535,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-snapshot-sources-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 118535,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-snapshot-sources-20261129-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 118535,
    "cited": 0
  },
  {
    "name": "metadata-history-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118082,
    "cited": 0
  },
  {
    "name": "metadata-history-final-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 118082,
    "cited": 0
  },
  {
    "name": "metadata-history-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118082,
    "cited": 0
  },
  {
    "name": "metadata-history-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 118080,
    "cited": 0
  },
  {
    "name": "continue-final-evidence-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117961,
    "cited": 0
  },
  {
    "name": "history-properties-second-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117926,
    "cited": 0
  },
  {
    "name": "history-properties-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117925,
    "cited": 0
  },
  {
    "name": "history-properties-first-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117925,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-dark-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 117496,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117292,
    "cited": 0
  },
  {
    "name": "history-secret-reactivity-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117292,
    "cited": 0
  },
  {
    "name": "history-foreground-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117287,
    "cited": 0
  },
  {
    "name": "history-foreground-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117287,
    "cited": 0
  },
  {
    "name": "history-foreground-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 117287,
    "cited": 0
  },
  {
    "name": "history-foreground-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117285,
    "cited": 0
  },
  {
    "name": "history-secret-final-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117283,
    "cited": 0
  },
  {
    "name": "history-secret-final-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 117283,
    "cited": 0
  },
  {
    "name": "history-secret-green-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117283,
    "cited": 0
  },
  {
    "name": "history-secret-green-snapshot-sources-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 117283,
    "cited": 0
  },
  {
    "name": "history-secret-red-snapshot-sources-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117281,
    "cited": 0
  },
  {
    "name": "history-metadata-final-snapshot-sources-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 117119,
    "cited": 0
  },
  {
    "name": "history-metadata-final-snapshot-sources-20261128-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 117119,
    "cited": 0
  },
  {
    "name": "batches-19-24-boxed-state-base-20261130-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 116538,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-settings-dark-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 115881,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-backend-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 115008,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-dark-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 114868,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-dark-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 114868,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-1280-appearance-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 114868,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-custom-1280-security-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 114017,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-custom-1280-security-0-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 113451,
    "cited": 0
  },
  {
    "name": "subgroup-dark-en-1280-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 112730,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-dark-1280-security-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 110211,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-database-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 109928,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-dark-1280-security-0-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 109639,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-database-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 106699,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-acceptance-staged-20261203-v1.diff",
    "kind": "file",
    "files": 1,
    "bytes": 104242,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-test-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 103744,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 103460,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v3-test-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 101686,
    "cited": 0
  },
  {
    "name": "keepass-benchmark-upstream.crate",
    "kind": "file",
    "files": 1,
    "bytes": 100064,
    "cited": 0
  },
  {
    "name": "batches-31-36-affected-repair-input-20261130-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 98671,
    "cited": 0
  },
  {
    "name": "entry-batch-official-274-286-20261204-v1",
    "kind": "dir",
    "files": 5,
    "bytes": 98634,
    "cited": 0
  },
  {
    "name": "group-batch-official-245-256-20261203-v2",
    "kind": "dir",
    "files": 5,
    "bytes": 98512,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 97121,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-window-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 96799,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-window-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 96799,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-1280-security-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 94741,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-1280-security-2-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 94465,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-1280-security-0-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 93810,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-list-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 92869,
    "cited": 0
  },
  {
    "name": "subgroup-custom-en-800-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 92820,
    "cited": 0
  },
  { "name": "escape-snapshot-full-v1.log", "kind": "file", "files": 1, "bytes": 92410, "cited": 0 },
  {
    "name": "batches-4-12-preview-list-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 91443,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-list-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 91443,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-quickxml-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 91060,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-list-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 91012,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-window-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 89678,
    "cited": 0
  },
  {
    "name": "auto-reload-official-MainForm.cs",
    "kind": "file",
    "files": 1,
    "bytes": 89198,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-window-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 86217,
    "cited": 0
  },
  {
    "name": "window-search-preview-window-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 86188,
    "cited": 0
  },
  {
    "name": "subgroup-custom-en-800-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 86119,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-results-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 85513,
    "cited": 0
  },
  {
    "name": "window-search-check-test-frontend-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 84570,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 84152,
    "cited": 0
  },
  {
    "name": "autotype-safety-check-verify-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 83612,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-repair-20261130-v2",
    "kind": "dir",
    "files": 10,
    "bytes": 83272,
    "cited": 0
  },
  {
    "name": "batches-4-12-check-repair-20261130-v1",
    "kind": "dir",
    "files": 10,
    "bytes": 82956,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 82339,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 81871,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v2-test-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 81789,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 81681,
    "cited": 0
  },
  {
    "name": "history-properties-light-zh-CN-1280-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 80803,
    "cited": 0
  },
  {
    "name": "autotype-matching-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 80668,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-test-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 80329,
    "cited": 0
  },
  {
    "name": "history-properties-light-zh-CN-1280-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 79472,
    "cited": 0
  },
  {
    "name": "batches-43-60-frontend-continuation-20261201-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 77687,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-1280-security-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 77522,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-1280-security-2-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 77487,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-1280-security-0-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 76643,
    "cited": 0
  },
  {
    "name": "window-search-preview-window-custom-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 76404,
    "cited": 0
  },
  {
    "name": "history-properties-light-zh-CN-1280-v5.png",
    "kind": "file",
    "files": 1,
    "bytes": 76356,
    "cited": 0
  },
  {
    "name": "continue-dark-en-1280-v1-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 76215,
    "cited": 0
  },
  {
    "name": "continue-dark-en-1280-v2-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 76215,
    "cited": 0
  },
  {
    "name": "deletion-policy-final-frontend-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 75424,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-1280-security-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 75081,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-1280-security-2-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 74601,
    "cited": 0
  },
  {
    "name": "window-search-preview-display-light-zh-CN-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 74042,
    "cited": 0
  },
  {
    "name": "window-search-preview-window-dark-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 73677,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-picker-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 73615,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-1280-security-0-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 73566,
    "cited": 0
  },
  {
    "name": "batches-4-12-save-directory-oracle-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 72921,
    "cited": 0
  },
  {
    "name": "continue-custom-en-800-v1-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 72693,
    "cited": 0
  },
  {
    "name": "continue-custom-en-800-v2-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 72693,
    "cited": 0
  },
  {
    "name": "history-properties-dark-en-1280-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 72206,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-general-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 71975,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-general-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 71975,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-320-security-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 71556,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-320-security-2-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 71534,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-picker-custom-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 71040,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-320-security-0-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 70978,
    "cited": 0
  },
  {
    "name": "continue-light-zh-CN-320-v1-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 70902,
    "cited": 0
  },
  {
    "name": "continue-light-zh-CN-320-v2-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 70902,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-light-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 70414,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-light-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 70414,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-320-appearance-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 70414,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-1280-passwords-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 69834,
    "cited": 0
  },
  {
    "name": "history-metadata-light-zh-CN-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 69795,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-picker-dark-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 69517,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-window-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 69300,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-window-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 69300,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-light-320-security-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 68859,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-light-320-security-0-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 68530,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-results-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 68455,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-display-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 68244,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-display-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 68244,
    "cited": 0
  },
  {
    "name": "window-search-preview-window-light-zh-CN-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 67337,
    "cited": 0
  },
  { "name": "bitwarden-uri-verify-v2.log", "kind": "file", "files": 1, "bytes": 66942, "cited": 0 },
  {
    "name": "batches-4-12-preview-database-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 65721,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-database-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 65721,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-light-zh-CN-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 65460,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-keyboard-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 65231,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-keyboard-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 65231,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-general-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 65084,
    "cited": 0
  },
  {
    "name": "subgroup-light-zh-CN-320-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 64751,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-320-display-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 64632,
    "cited": 0
  },
  {
    "name": "history-properties-dark-en-1280-v5.png",
    "kind": "file",
    "files": 1,
    "bytes": 64208,
    "cited": 0
  },
  { "name": "master-key-tries-verify.log", "kind": "file", "files": 1, "bytes": 64026, "cited": 0 },
  {
    "name": "history-properties-custom-en-800-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 63838,
    "cited": 0
  },
  { "name": "file-reload-verify.log", "kind": "file", "files": 1, "bytes": 63797, "cited": 0 },
  {
    "name": "batches-13-18-preview-settings-light-zh-CN-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 63654,
    "cited": 0
  },
  {
    "name": "subgroup-light-zh-CN-320-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 63398,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-1280-passwords-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 62833,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-general-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 62821,
    "cited": 0
  },
  {
    "name": "history-foreground-light-zh-CN-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 62467,
    "cited": 0
  },
  {
    "name": "menu-layout-green-liquid-dark-en-1280-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 61597,
    "cited": 0
  },
  {
    "name": "menu-layout-green-dark-en-1280-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 61177,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-1280-passwords-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 60756,
    "cited": 0
  },
  {
    "name": "menu-layout-green-light-zh-CN-1280-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 60667,
    "cited": 0
  },
  {
    "name": "batches-25-30-affected-frontend-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 60660,
    "cited": 0
  },
  {
    "name": "history-metadata-dark-en-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 60299,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-1280-v3-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 60271,
    "cited": 0
  },
  {
    "name": "menu-layout-green-light-zh-CN-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 60195,
    "cited": 0
  },
  {
    "name": "menu-layout-red-light-zh-CN-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 60195,
    "cited": 0
  },
  {
    "name": "menu-layout-green-dark-en-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 60024,
    "cited": 0
  },
  {
    "name": "menu-layout-red-dark-en-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 60024,
    "cited": 0
  },
  {
    "name": "history-properties-liquid-dark-zh-CN-1280-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 59873,
    "cited": 0
  },
  {
    "name": "group-properties-dependencies-20261203-v2",
    "kind": "dir",
    "files": 5,
    "bytes": 59390,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-general-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 58672,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-general-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 58672,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-1280-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 58614,
    "cited": 0
  },
  {
    "name": "history-properties-custom-en-800-v5.png",
    "kind": "file",
    "files": 1,
    "bytes": 58566,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-custom-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 58317,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-custom-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 58317,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-320-appearance-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 58317,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-320-passwords-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 58066,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-window-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 57901,
    "cited": 0
  },
  {
    "name": "history-metadata-custom-en-800-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 57530,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-320-passwords-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 57516,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-1280-v2-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 57376,
    "cited": 0
  },
  {
    "name": "batches-4-12-rust-api-repair-20261130-v1",
    "kind": "dir",
    "files": 6,
    "bytes": 57018,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-seal-20261204-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 56990,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-320-display-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 56953,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-dark-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 55833,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-dark-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 55833,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-320-appearance-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 55833,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-window-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 55832,
    "cited": 0
  },
  {
    "name": "window-search-preview-display-custom-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 55614,
    "cited": 0
  },
  {
    "name": "continue-dark-en-1280-v2-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 55610,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-320-passwords-0-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 55431,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-320-appearance-0-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 55334,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-320-passwords-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 55240,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-custom-en-320-20261130-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 55175,
    "cited": 0
  },
  {
    "name": "continue-dark-en-1280-v1-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 54951,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-320-display-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 54850,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-display-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 54261,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-1280-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 53750,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-1280-v2-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 53750,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-1280-v3-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 53750,
    "cited": 0
  },
  {
    "name": "history-properties-liquid-dark-zh-CN-1280-v5.png",
    "kind": "file",
    "files": 1,
    "bytes": 53508,
    "cited": 0
  },
  {
    "name": "window-search-preview-display-dark-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 53414,
    "cited": 0
  },
  {
    "name": "continue-light-zh-CN-320-v2-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 53197,
    "cited": 0
  },
  {
    "name": "continue-custom-en-800-v2-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 53114,
    "cited": 0
  },
  {
    "name": "history-foreground-dark-en-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 53072,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-custom-en-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 53015,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-dark-en-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 53015,
    "cited": 0
  },
  {
    "name": "continue-light-zh-CN-320-v1-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 52887,
    "cited": 0
  },
  {
    "name": "keyfile-search-frontend-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 52848,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-settings-custom-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 52841,
    "cited": 0
  },
  {
    "name": "continue-custom-en-800-v1-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 52546,
    "cited": 0
  },
  {
    "name": "escape-dark-en-1280-v3-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 52512,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-list-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 52427,
    "cited": 0
  },
  {
    "name": "master-key-open-frontend-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 52376,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-custom-320-security-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 52291,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-display-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 52154,
    "cited": 0
  },
  {
    "name": "escape-dark-en-1280-v2-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 52062,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-general-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 52018,
    "cited": 0
  },
  {
    "name": "master-key-open-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 51876,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-list-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 51857,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-custom-320-security-0-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 51749,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-security-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 51680,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-security-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 51680,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-320-security-2-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 51457,
    "cited": 0
  },
  {
    "name": "window-search-preview-window-custom-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 51436,
    "cited": 0
  },
  {
    "name": "subgroup-dark-en-320-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 51292,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-320-security-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 51208,
    "cited": 0
  },
  {
    "name": "history-metadata-liquid-dark-zh-CN-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 51204,
    "cited": 0
  },
  {
    "name": "continue-dark-en-320-v1-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 51196,
    "cited": 0
  },
  {
    "name": "continue-dark-en-320-v2-window.png",
    "kind": "file",
    "files": 1,
    "bytes": 51196,
    "cited": 0
  },
  {
    "name": "history-foreground-custom-en-800-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 51130,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-list-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 51098,
    "cited": 0
  },
  {
    "name": "escape-dark-en-1280-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 50924,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-320-security-0-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 50805,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-settings-dark-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 50621,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-dark-320-security-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 50375,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-database-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 50235,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-general-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 49956,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-dark-320-security-0-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 49837,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-security-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 49726,
    "cited": 0
  },
  {
    "name": "window-search-preview-window-dark-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 49722,
    "cited": 0
  },
  {
    "name": "batches-31-36-integration-attempt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 49617,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-light-1280-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 49306,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-320-security-2-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 49272,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-320-security-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 49266,
    "cited": 0
  },
  {
    "name": "history-metadata-liquid-light-en-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 48831,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-database-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 48755,
    "cited": 0
  },
  {
    "name": "batches-13-18-integration-evidence-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 48705,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48702,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48645,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48645,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48628,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48623,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48605,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48605,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v3-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48557,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48551,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48536,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48518,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48454,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-320-security-0-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 48451,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48439,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48422,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48385,
    "cited": 0
  },
  {
    "name": "menu-layout-green-custom-en-800-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 48289,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48218,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-security-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 48212,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48199,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v7-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48165,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v5-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48162,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v6-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48162,
    "cited": 0
  },
  {
    "name": "batches-4-12-quick-find-clippy-repair-20261130-v1",
    "kind": "dir",
    "files": 6,
    "bytes": 48155,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48148,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v3-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48148,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48143,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48130,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v4-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48129,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v4-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48093,
    "cited": 0
  },
  {
    "name": "batches-43-60-gate-repair-application-20261201-v2",
    "kind": "dir",
    "files": 4,
    "bytes": 48091,
    "cited": 0
  },
  {
    "name": "batches-4-12-backend-remaining-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48085,
    "cited": 0
  },
  {
    "name": "window-search-reuse-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 48082,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48080,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v3-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48071,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v3-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48057,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v5-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48032,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v3-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48032,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v4-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48032,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v3-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48024,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48011,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v2-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 48006,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-affected-20261130-v1-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 47998,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v5-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 47992,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v4-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 47992,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v3-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 47989,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v4-preflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 47989,
    "cited": 0
  },
  {
    "name": "escape-custom-en-800-v3-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 47954,
    "cited": 0
  },
  {
    "name": "window-search-preview-results-custom-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 47741,
    "cited": 0
  },
  {
    "name": "escape-custom-en-800-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 47725,
    "cited": 0
  },
  {
    "name": "escape-custom-en-800-v2-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 47725,
    "cited": 0
  },
  {
    "name": "menu-layout-green-custom-en-800-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 47720,
    "cited": 0
  },
  {
    "name": "menu-layout-red-custom-en-800-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 47720,
    "cited": 0
  },
  {
    "name": "history-properties-liquid-light-en-320-v5.png",
    "kind": "file",
    "files": 1,
    "bytes": 47098,
    "cited": 0
  },
  {
    "name": "escape-dark-en-1280-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 47091,
    "cited": 0
  },
  {
    "name": "escape-dark-en-1280-v2-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 47036,
    "cited": 0
  },
  {
    "name": "escape-dark-en-1280-v3-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 47036,
    "cited": 0
  },
  {
    "name": "history-properties-light-zh-CN-320-v5.png",
    "kind": "file",
    "files": 1,
    "bytes": 46874,
    "cited": 0
  },
  {
    "name": "window-search-preview-results-dark-en-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 46615,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-custom-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 46499,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-security-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 46340,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-keyboard-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 46297,
    "cited": 0
  },
  {
    "name": "subgroup-dark-en-320-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 46170,
    "cited": 0
  },
  {
    "name": "window-search-preview-results-light-zh-CN-1280-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 46044,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-dark-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 45476,
    "cited": 0
  },
  {
    "name": "official-dotnet-XsdDateTime.cs",
    "kind": "file",
    "files": 1,
    "bytes": 45314,
    "cited": 0
  },
  {
    "name": "history-metadata-dark-en-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 45238,
    "cited": 0
  },
  {
    "name": "history-properties-light-zh-CN-320-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 44927,
    "cited": 0
  },
  {
    "name": "history-properties-dark-en-320-v5.png",
    "kind": "file",
    "files": 1,
    "bytes": 44802,
    "cited": 0
  },
  {
    "name": "batches-19-24-integration-evidence-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 44785,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-security-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 44759,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-keyboard-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 44612,
    "cited": 0
  },
  {
    "name": "history-properties-liquid-light-en-320-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 44431,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-custom-1280-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 44232,
    "cited": 0
  },
  {
    "name": "history-metadata-browser-diagnose-20261128-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 44054,
    "cited": 0
  },
  { "name": "official-OptionsForm.cs", "kind": "file", "files": 1, "bytes": 43898, "cited": 0 },
  {
    "name": "escape-light-zh-CN-320-v3-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 43823,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-320-v2-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 43620,
    "cited": 0
  },
  {
    "name": "escape-custom-en-800-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 43416,
    "cited": 0
  },
  {
    "name": "escape-custom-en-800-v2-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 43416,
    "cited": 0
  },
  {
    "name": "escape-custom-en-800-v3-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 43416,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-1280-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 43135,
    "cited": 0
  },
  {
    "name": "escape-dark-en-320-v3-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 42780,
    "cited": 0
  },
  {
    "name": "quick-find-official-PwGroup.cs",
    "kind": "file",
    "files": 1,
    "bytes": 42774,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-320-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 42684,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-dark-1280-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 42535,
    "cited": 0
  },
  {
    "name": "history-metadata-light-zh-CN-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 42275,
    "cited": 0
  },
  {
    "name": "history-foreground-liquid-dark-zh-CN-1280-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 42168,
    "cited": 0
  },
  {
    "name": "history-properties-dark-en-320-v4.png",
    "kind": "file",
    "files": 1,
    "bytes": 41848,
    "cited": 0
  },
  {
    "name": "batches-37-42-integration-attempt-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 41768,
    "cited": 0
  },
  { "name": "batches-19-24-seal-v2.err", "kind": "file", "files": 1, "bytes": 41522, "cited": 0 },
  {
    "name": "batches-13-18-preview-picker-light-zh-CN-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 41457,
    "cited": 0
  },
  {
    "name": "escape-dark-en-320-v2-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 41436,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-security-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 41358,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-security-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 41358,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-1280-list-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 40360,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-1280-list-7-1-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 40360,
    "cited": 0
  },
  {
    "name": "escape-dark-en-320-v1-menu.png",
    "kind": "file",
    "files": 1,
    "bytes": 40328,
    "cited": 0
  },
  {
    "name": "batches-4-12-clipboard-zero-live-repair-20261130-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 40324,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-320-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 40238,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-320-v2-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 40202,
    "cited": 0
  },
  {
    "name": "escape-light-zh-CN-320-v3-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 40202,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v10-ack.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 40174,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-1280-list-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 39785,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-1280-list-7-1-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 39785,
    "cited": 0
  },
  { "name": "kdf-ui-dark-en-aes.jpg", "kind": "file", "files": 1, "bytes": 39722, "cited": 0 },
  { "name": "kdf-ui-light-before.jpg", "kind": "file", "files": 1, "bytes": 38574, "cited": 0 },
  {
    "name": "group-batch-245-256-composed-stages-20261203-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 38531,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-287-307-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 38391,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-composed-stages-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 38362,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-287-307-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 38199,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-picker-custom-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 37821,
    "cited": 0
  },
  { "name": "kdf-ui-light-pending.jpg", "kind": "file", "files": 1, "bytes": 37727, "cited": 0 },
  {
    "name": "escape-dark-en-320-v1-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 37585,
    "cited": 0
  },
  {
    "name": "escape-dark-en-320-v2-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 37585,
    "cited": 0
  },
  {
    "name": "escape-dark-en-320-v3-settings.png",
    "kind": "file",
    "files": 1,
    "bytes": 37585,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v9.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 37504,
    "cited": 0
  },
  { "name": "light-modal-preview.jpg", "kind": "file", "files": 1, "bytes": 37337, "cited": 0 },
  {
    "name": "entry-batch-ui-274-286-touch-20261204-v8.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 36642,
    "cited": 0
  },
  { "name": "tls125-android-check.log", "kind": "file", "files": 1, "bytes": 36615, "cited": 0 },
  {
    "name": "entry-batch-ui-274-286-touch-20261204-v7.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 36594,
    "cited": 0
  },
  {
    "name": "group-times-red-source-20261128-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 36380,
    "cited": 0
  },
  {
    "name": "history-metadata-probe-snapshot-paths-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 36345,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 36330,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v7.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 36324,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v8.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 36323,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-picker-dark-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 36245,
    "cited": 0
  },
  {
    "name": "history-creation-snapshot-paths-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 36212,
    "cited": 0
  },
  {
    "name": "group-times-snapshot-paths-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 36207,
    "cited": 0
  },
  {
    "name": "group-times-snapshot-paths-20261128-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 36207,
    "cited": 0
  },
  {
    "name": "merge-times-snapshot-paths-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 36207,
    "cited": 0
  },
  {
    "name": "merge-undated-snapshot-paths-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 36161,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-1280-picker-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 36072,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 35914,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 35913,
    "cited": 0
  },
  {
    "name": "history-foreground-liquid-light-en-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 35866,
    "cited": 0
  },
  {
    "name": "history-foreground-light-zh-CN-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 35769,
    "cited": 0
  },
  {
    "name": "continue-dark-en-320-v2-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 35684,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 35674,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-257-273-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 35606,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-maintenance-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 35598,
    "cited": 0
  },
  { "name": "ivory-modal-preview.jpg", "kind": "file", "files": 1, "bytes": 35395, "cited": 0 },
  {
    "name": "entry-batch-ui-257-273-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 35346,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-1280-picker-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 35151,
    "cited": 0
  },
  {
    "name": "continue-dark-en-320-v1-security.png",
    "kind": "file",
    "files": 1,
    "bytes": 35052,
    "cited": 0
  },
  {
    "name": "white-gray-modal-preview.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 34873,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-274-286-touch-20261204-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 34344,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-1280-picker-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 34214,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-274-286-touch-20261204-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 34136,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-274-286-aba-20261204-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 34038,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-1280-list-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 33975,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-1280-list-7-1-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 33975,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-274-286-aba-20261204-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 33812,
    "cited": 0
  },
  {
    "name": "search-options-spacing-focused-dark.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 33808,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-light-320-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 33805,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-1280-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 33765,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-274-286-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 33756,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-274-286-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 33748,
    "cited": 0
  },
  { "name": "xml-official-Write.cs", "kind": "file", "files": 1, "bytes": 33386, "cited": 0 },
  {
    "name": "batches-4-12-preview-maintenance-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 33347,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-maintenance-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 33037,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-maintenance-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 33037,
    "cited": 0
  },
  {
    "name": "window-search-preview-results-custom-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 32993,
    "cited": 0
  },
  {
    "name": "history-foreground-dark-en-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 32955,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-1280-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 32824,
    "cited": 0
  },
  {
    "name": "search-options-spacing-dark.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 32731,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 32560,
    "cited": 0
  },
  {
    "name": "white-gray-settings-preview.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 32483,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-ui-composition-20261203-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 32477,
    "cited": 0
  },
  {
    "name": "group-batch-ui-245-256-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 31887,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-1280-delay-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 31873,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-ui-composition-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 31705,
    "cited": 0
  },
  {
    "name": "escape-action-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 31655,
    "cited": 0
  },
  {
    "name": "window-search-preview-results-dark-en-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 31513,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-257-273-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 31229,
    "cited": 0
  },
  {
    "name": "window-search-preview-results-light-zh-CN-320-20261130-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 31095,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-results-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 29858,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-custom-320-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 29834,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-320-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 29683,
    "cited": 0
  },
  {
    "name": "detail-toolbar-language-preparation-20261204-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 29586,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-text-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 29578,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-text-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 29578,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-text-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 29576,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-composition-257-273-20261204-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 29550,
    "cited": 0
  },
  {
    "name": "batches-43-60-verifier-red-repair-20261201-v2",
    "kind": "dir",
    "files": 5,
    "bytes": 29025,
    "cited": 0
  },
  {
    "name": "batches-25-30-integration-attempt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 28627,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-text-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 28324,
    "cited": 0
  },
  {
    "name": "batches-37-42-preview-dark-320-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 28113,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-257-273-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 28016,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-ui-240-244-20261203-v7.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 27588,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-320-picker-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 27554,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-ui-240-244-20261203-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 27500,
    "cited": 0
  },
  { "name": "keepass-WinUtil.cs", "kind": "file", "files": 1, "bytes": 27447, "cited": 0 },
  {
    "name": "group-transform-reorder-ui-240-244-20261203-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 27190,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-1280-delay-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 26607,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-ui-240-244-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 26532,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-ui-240-244-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 26451,
    "cited": 0
  },
  {
    "name": "search-options-spacing-light-narrow.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 26341,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-1280-delay-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 26226,
    "cited": 0
  },
  { "name": "xml-export-runner", "kind": "dir", "files": 3, "bytes": 26110, "cited": 0 },
  {
    "name": "auto-reload-config-AppConfigEx.cs",
    "kind": "file",
    "files": 1,
    "bytes": 26043,
    "cited": 0
  },
  {
    "name": "seal-batches-37-42-integration-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 25709,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-maintenance-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 25471,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-maintenance-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 25471,
    "cited": 0
  },
  { "name": "kdf-ui-narrow-dark-en.jpg", "kind": "file", "files": 1, "bytes": 25334, "cited": 0 },
  { "name": "kdf-ui-narrow-custom-en.jpg", "kind": "file", "files": 1, "bytes": 25200, "cited": 0 },
  { "name": "kdf-ui-narrow-result.jpg", "kind": "file", "files": 1, "bytes": 25033, "cited": 0 },
  {
    "name": "group-autotype-ui-231-239-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 25008,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-231-239-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24932,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-231-239-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24920,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-231-239-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24875,
    "cited": 0
  },
  {
    "name": "group-properties-ui-197-209-20261202-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24748,
    "cited": 0
  },
  {
    "name": "group-properties-ui-197-209-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24361,
    "cited": 0
  },
  {
    "name": "group-properties-ui-197-209-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24352,
    "cited": 0
  },
  {
    "name": "group-properties-ui-197-209-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24349,
    "cited": 0
  },
  {
    "name": "group-properties-ui-197-209-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24339,
    "cited": 0
  },
  {
    "name": "group-properties-ui-197-209-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24291,
    "cited": 0
  },
  {
    "name": "update-batches-4-12-docs-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24290,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-ui-240-244-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24212,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-ui-240-244-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24192,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-210-230-20261203-v7.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24031,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-210-230-20261203-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 24025,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-210-230-20261203-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 23740,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-210-230-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 23672,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-210-230-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 23672,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-210-230-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 23672,
    "cited": 0
  },
  {
    "name": "group-autotype-ui-210-230-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 23661,
    "cited": 0
  },
  { "name": "kdf-ui-narrow-light-zh.jpg", "kind": "file", "files": 1, "bytes": 23643, "cited": 0 },
  {
    "name": "search-menu-regex-ui-runner-139-152-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 23610,
    "cited": 0
  },
  {
    "name": "history-properties-browser-20261129-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 23583,
    "cited": 0
  },
  {
    "name": "history-properties-browser-20261129-v5.json",
    "kind": "file",
    "files": 1,
    "bytes": 23583,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-maintenance-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 23549,
    "cited": 0
  },
  {
    "name": "search-menu-regex-ui-runner-139-152-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 23307,
    "cited": 0
  },
  {
    "name": "official-dotnet-XsdDuration.cs",
    "kind": "file",
    "files": 1,
    "bytes": 23104,
    "cited": 0
  },
  {
    "name": "recent-text-97-102-official-casing-20261202-v1",
    "kind": "dir",
    "files": 6,
    "bytes": 23029,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-320-picker-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 22929,
    "cited": 0
  },
  {
    "name": "display-font-ui-runner-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 22911,
    "cited": 0
  },
  {
    "name": "seal-batches-31-36-integration-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 22888,
    "cited": 0
  },
  {
    "name": "kdf-ui-narrow-footer-focus.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 22733,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-text-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 22597,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-text-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 22597,
    "cited": 0
  },
  {
    "name": "display-font-ui-runner-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 22548,
    "cited": 0
  },
  {
    "name": "icon-management-ui-183-196-20261202-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 22422,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-320-delay-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 22411,
    "cited": 0
  },
  {
    "name": "display-font-ui-runner-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 22372,
    "cited": 0
  },
  {
    "name": "display-font-ui-runner-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 22295,
    "cited": 0
  },
  {
    "name": "icon-management-ui-183-196-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 22275,
    "cited": 0
  },
  {
    "name": "icon-management-ui-183-196-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 22272,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-320-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 22037,
    "cited": 0
  },
  {
    "name": "icon-management-ui-183-196-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 21903,
    "cited": 0
  },
  {
    "name": "xml-import-native-evidence-green",
    "kind": "dir",
    "files": 3,
    "bytes": 21874,
    "cited": 0
  },
  {
    "name": "group-autotype-210-230-staged-provenance-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 21873,
    "cited": 0
  },
  {
    "name": "quick-find-official-library.json",
    "kind": "file",
    "files": 1,
    "bytes": 21854,
    "cited": 0
  },
  {
    "name": "pending-window-search-fixture-20261130-v1.rs",
    "kind": "file",
    "files": 1,
    "bytes": 21838,
    "cited": 0
  },
  {
    "name": "icon-management-ui-183-196-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 21732,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-320-picker-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 21691,
    "cited": 0
  },
  {
    "name": "search-menu-regex-ui-runner-139-152-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 21638,
    "cited": 0
  },
  {
    "name": "search-menu-regex-ui-runner-139-152-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 21628,
    "cited": 0
  },
  {
    "name": "batches-31-36-origin-availability-audit-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 21368,
    "cited": 0
  },
  {
    "name": "entry-batch-direct-comparison-274-286-20261204-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 21324,
    "cited": 0
  },
  {
    "name": "icon-management-ui-183-196-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 21183,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-native-original-20261203-v1.rs",
    "kind": "file",
    "files": 1,
    "bytes": 21140,
    "cited": 0
  },
  {
    "name": "entry-duplication-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 21121,
    "cited": 0
  },
  {
    "name": "lemon-warning-preview-full.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 21121,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-maintenance-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 21095,
    "cited": 0
  },
  {
    "name": "search-menu-regex-ui-runner-139-152-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 21082,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-320-editor-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 20984,
    "cited": 0
  },
  { "name": "continue-format-v1.log", "kind": "file", "files": 1, "bytes": 20942, "cited": 0 },
  { "name": "continue-format-v3.log", "kind": "file", "files": 1, "bytes": 20937, "cited": 0 },
  { "name": "continue-format-v2.log", "kind": "file", "files": 1, "bytes": 20904, "cited": 0 },
  {
    "name": "encrypted-export-ui-runner-20261201-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 20281,
    "cited": 0
  },
  {
    "name": "advanced-search-103-129-preparation-20261202-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 20271,
    "cited": 0
  },
  {
    "name": "entry-batch-ui-257-273-20261203-v1.prefix.txt",
    "kind": "file",
    "files": 1,
    "bytes": 20264,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-import-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 20201,
    "cited": 0
  },
  {
    "name": "encrypted-export-ui-runner-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 20196,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-1280-table-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 20102,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-import-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 20063,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-import-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 20063,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-1280-table-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 20045,
    "cited": 0
  },
  {
    "name": "batches-13-18-official-20261130-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 19968,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-import-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 19794,
    "cited": 0
  },
  {
    "name": "window-search-evidence-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 19730,
    "cited": 0
  },
  {
    "name": "seal-batches-25-30-integration-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 19661,
    "cited": 0
  },
  {
    "name": "recycle-alignment-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 19651,
    "cited": 0
  },
  {
    "name": "onepif-favorite-official-source",
    "kind": "dir",
    "files": 3,
    "bytes": 19520,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-ui-166-182-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 19418,
    "cited": 0
  },
  {
    "name": "entry-batch-direct-comparison-257-273-20261204-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 19247,
    "cited": 0
  },
  {
    "name": "entry-batch-274-286-first-failure-index-20261204-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 19088,
    "cited": 1
  },
  {
    "name": "batches-43-60-preview-custom-320-delay-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 19001,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-1280-detail-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 18900,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-ui-166-182-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 18821,
    "cited": 0
  },
  {
    "name": "menu-layout-green-light-zh-CN-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 18703,
    "cited": 0
  },
  {
    "name": "menu-layout-red-light-zh-CN-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 18703,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-320-delay-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 18692,
    "cited": 0
  },
  {
    "name": "group-batch-official-secpivot-comparison-245-256-20261203-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 18676,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-1280-detail-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 18472,
    "cited": 0
  },
  {
    "name": "bitwarden-uri-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 18458,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceMainWindow.cs",
    "kind": "file",
    "files": 1,
    "bytes": 18342,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-text-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 18124,
    "cited": 0
  },
  {
    "name": "batches-4-12-window-copy-repair-20261130-v1",
    "kind": "dir",
    "files": 4,
    "bytes": 18029,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-1280-table-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 17877,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceIntegration.cs",
    "kind": "file",
    "files": 1,
    "bytes": 17713,
    "cited": 0
  },
  { "name": "keepass-AceIntegration.cs", "kind": "file", "files": 1, "bytes": 17713, "cited": 0 },
  {
    "name": "file-reload-preview-server.log",
    "kind": "file",
    "files": 1,
    "bytes": 17656,
    "cited": 0
  },
  { "name": "xml-official-Read.cs", "kind": "file", "files": 1, "bytes": 17651, "cited": 0 },
  {
    "name": "menu-layout-green-light-zh-CN-320-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 17447,
    "cited": 0
  },
  {
    "name": "menu-layout-green-liquid-light-zh-CN-320-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 17447,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-clippy-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 17408,
    "cited": 0
  },
  {
    "name": "advanced-search-ui-runner-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 17303,
    "cited": 0
  },
  { "name": "official-PwDefs.cs", "kind": "file", "files": 1, "bytes": 17258, "cited": 0 },
  {
    "name": "tag-quick-edit-ui-166-182-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 17164,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-ui-166-182-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 17129,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-ui-166-182-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 17127,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-text-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 16998,
    "cited": 0
  },
  {
    "name": "password-reference-ui-runner-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 16930,
    "cited": 0
  },
  {
    "name": "subgroup-browsing-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 16828,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-warning-custom-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 16820,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-warning-dark-en-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 16820,
    "cited": 0
  },
  { "name": "official-KeyUtil.cs", "kind": "file", "files": 1, "bytes": 16820, "cited": 0 },
  {
    "name": "white-gray-buttons-full-preview.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 16792,
    "cited": 0
  },
  { "name": "official-KeyPromptForm.cs", "kind": "file", "files": 1, "bytes": 16761, "cited": 0 },
  {
    "name": "menu-layout-green-dark-en-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 16731,
    "cited": 0
  },
  {
    "name": "menu-layout-red-dark-en-320-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 16731,
    "cited": 0
  },
  {
    "name": "advanced-search-ui-runner-103-126-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 16590,
    "cited": 0
  },
  {
    "name": "white-gray-buttons-cropped-preview.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 16542,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-1280-detail-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 16518,
    "cited": 0
  },
  { "name": "xml-official-compile.rsp", "kind": "file", "files": 1, "bytes": 16418, "cited": 0 },
  {
    "name": "official-PwInputControlGroup.cs",
    "kind": "file",
    "files": 1,
    "bytes": 16337,
    "cited": 0
  },
  {
    "name": "search-tag-menu-ui-153-165-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 16332,
    "cited": 0
  },
  {
    "name": "search-tag-menu-ui-153-165-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 16323,
    "cited": 0
  },
  {
    "name": "lemon-warning-cropped-preview.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 16269,
    "cited": 0
  },
  {
    "name": "search-tag-menu-ui-153-165-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 16111,
    "cited": 0
  },
  {
    "name": "auto-reload-official-configuration.json",
    "kind": "file",
    "files": 1,
    "bytes": 15923,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-official-166-182-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15611,
    "cited": 0
  },
  {
    "name": "tag-quick-edit-official-166-182-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15584,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-320-list-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 15489,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-custom-320-list-7-1-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 15489,
    "cited": 0
  },
  {
    "name": "finalize-icon-management-183-196-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15407,
    "cited": 0
  },
  {
    "name": "entry-batch-services-original-257-273-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15391,
    "cited": 0
  },
  {
    "name": "advanced-search-ui-runner-103-120-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15293,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-320-list-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 15189,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-dark-320-list-7-1-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 15189,
    "cited": 0
  },
  {
    "name": "native-advanced-search-ui-runner-130-138-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15118,
    "cited": 0
  },
  {
    "name": "seal-search-tag-menu-153-165-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15077,
    "cited": 0
  },
  {
    "name": "native-advanced-search-ui-runner-130-138-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15047,
    "cited": 0
  },
  {
    "name": "update-batches-13-18-docs-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 15034,
    "cited": 0
  },
  {
    "name": "menu-layout-green-dark-en-320-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 14895,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-320-detail-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 14814,
    "cited": 0
  },
  {
    "name": "native-advanced-search-ui-runner-130-138-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 14753,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-warning-light-zh-CN-1280-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 14573,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-warning-light-zh-CN-1280-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 14573,
    "cited": 0
  },
  {
    "name": "seal-search-tag-menu-153-165-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 14506,
    "cited": 0
  },
  { "name": "auto-reload-config-AceUI.cs", "kind": "file", "files": 1, "bytes": 14469, "cited": 0 },
  {
    "name": "auto-reload-official-AceUI.cs",
    "kind": "file",
    "files": 1,
    "bytes": 14469,
    "cited": 0
  },
  { "name": "official-AceUI.cs", "kind": "file", "files": 1, "bytes": 14469, "cited": 0 },
  {
    "name": "batches-43-60-preview-dark-320-detail-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 14450,
    "cited": 0
  },
  {
    "name": "batch-history-official-20261129-v3.exe",
    "kind": "file",
    "files": 1,
    "bytes": 14336,
    "cited": 0
  },
  {
    "name": "seal-search-menu-regex-139-152-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 14306,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-320-list-7-0-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 14288,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-light-320-list-7-1-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 14288,
    "cited": 0
  },
  {
    "name": "white-gray-danger-preview.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 14236,
    "cited": 0
  },
  {
    "name": "batch-history-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 14091,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-import-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 14049,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-import-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 14049,
    "cited": 0
  },
  {
    "name": "scoped-export-ui-runner-20261201-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13973,
    "cited": 0
  },
  {
    "name": "scoped-export-ui-runner-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13933,
    "cited": 0
  },
  {
    "name": "seal-batches-19-24-integration-20261130-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13849,
    "cited": 0
  },
  {
    "name": "update-batches-31-36-docs-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13847,
    "cited": 0
  },
  {
    "name": "seal-batches-19-24-integration-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13826,
    "cited": 0
  },
  {
    "name": "seal-group-properties-197-209-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13825,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v2.exe",
    "kind": "file",
    "files": 1,
    "bytes": 13824,
    "cited": 0
  },
  {
    "name": "seal-group-properties-197-209-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13823,
    "cited": 0
  },
  {
    "name": "seal-batches-19-24-integration-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13814,
    "cited": 0
  },
  {
    "name": "seal-autotype-hotkeys-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13796,
    "cited": 0
  },
  {
    "name": "seal-group-properties-197-209-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13786,
    "cited": 0
  },
  {
    "name": "recent-text-ui-runner-97-102-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13780,
    "cited": 0
  },
  {
    "name": "window-search-preview-results-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 13756,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-entry-list-system-lock.log",
    "kind": "file",
    "files": 1,
    "bytes": 13646,
    "cited": 0
  },
  {
    "name": "full-editor-history-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 13610,
    "cited": 0
  },
  {
    "name": "recycle-restore-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 13565,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceApplication.cs",
    "kind": "file",
    "files": 1,
    "bytes": 13471,
    "cited": 0
  },
  { "name": "official-AceApplication.cs", "kind": "file", "files": 1, "bytes": 13471, "cited": 0 },
  {
    "name": "auto-reload-config-AppConfigSerializer.cs",
    "kind": "file",
    "files": 1,
    "bytes": 13384,
    "cited": 0
  },
  {
    "name": "seal-native-advanced-search-130-138-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13341,
    "cited": 0
  },
  {
    "name": "encrypted-command-fixture-append-20261201-v1.rs",
    "kind": "file",
    "files": 1,
    "bytes": 13335,
    "cited": 0
  },
  {
    "name": "group-properties-official-197-209-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13292,
    "cited": 0
  },
  {
    "name": "update-batches-25-30-docs-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13259,
    "cited": 0
  },
  {
    "name": "close-search-menu-regex-docs-139-152-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13258,
    "cited": 0
  },
  {
    "name": "group-properties-official-197-209-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13249,
    "cited": 0
  },
  {
    "name": "search-options-spacing-cropped.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 13249,
    "cited": 0
  },
  {
    "name": "group-properties-official-197-209-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13222,
    "cited": 0
  },
  {
    "name": "update-batches-19-24-docs-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 13045,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceDefaults.cs",
    "kind": "file",
    "files": 1,
    "bytes": 13003,
    "cited": 0
  },
  {
    "name": "group-batch-ui-body-245-256-20261203-v1.txt",
    "kind": "file",
    "files": 1,
    "bytes": 12939,
    "cited": 0
  },
  {
    "name": "group-restore-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 12888,
    "cited": 0
  },
  { "name": "official-KeyCreationForm.cs", "kind": "file", "files": 1, "bytes": 12808, "cited": 0 },
  {
    "name": "deletion-policy-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 12800,
    "cited": 0
  },
  {
    "name": "prepare-group-batch-official-245-256-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 12775,
    "cited": 0
  },
  {
    "name": "update-batches-19-24-docs-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 12757,
    "cited": 0
  },
  {
    "name": "prepare-group-batch-official-245-256-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 12751,
    "cited": 0
  },
  {
    "name": "test-batches-4-12-preview-20261130-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 12581,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-light-320-detail-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 12575,
    "cited": 0
  },
  {
    "name": "seal-recycle-alignment-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 12555,
    "cited": 0
  },
  {
    "name": "repair-ad421293aa3225d8d086196bd1eea8cf363dcfa8.diff",
    "kind": "file",
    "files": 1,
    "bytes": 12514,
    "cited": 0
  },
  {
    "name": "encrypted-export-official-runner-20261201-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 12443,
    "cited": 0
  },
  {
    "name": "test-batches-4-12-preview-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 12440,
    "cited": 0
  },
  {
    "name": "password-reference-official-runner-20261202-v4",
    "kind": "dir",
    "files": 2,
    "bytes": 12390,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v3.exe",
    "kind": "file",
    "files": 1,
    "bytes": 12288,
    "cited": 0
  },
  {
    "name": "password-reference-official-runner-20261202-v3",
    "kind": "dir",
    "files": 2,
    "bytes": 12078,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-results-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 12045,
    "cited": 0
  },
  {
    "name": "group-delete-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 12036,
    "cited": 0
  },
  {
    "name": "password-reference-official-runner-20261202-v2",
    "kind": "dir",
    "files": 2,
    "bytes": 12008,
    "cited": 0
  },
  {
    "name": "linked-fields-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 11996,
    "cited": 0
  },
  {
    "name": "update-batches-37-42-docs-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11959,
    "cited": 0
  },
  {
    "name": "batches-4-12-io-import-status-preparation-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11931,
    "cited": 0
  },
  {
    "name": "search-tag-menu-official-153-165-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11879,
    "cited": 0
  },
  {
    "name": "test-batches-4-12-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11831,
    "cited": 0
  },
  {
    "name": "history-properties-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 11819,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 11776,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v2.exe",
    "kind": "file",
    "files": 1,
    "bytes": 11776,
    "cited": 0
  },
  {
    "name": "quick-find-official-PwGroup.Search.cs",
    "kind": "file",
    "files": 1,
    "bytes": 11775,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-autotype.log",
    "kind": "file",
    "files": 1,
    "bytes": 11705,
    "cited": 0
  },
  {
    "name": "password-reference-official-runner-20261202-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 11702,
    "cited": 0
  },
  {
    "name": "prepare-batches-25-30-tests-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11693,
    "cited": 0
  },
  {
    "name": "seal-entry-duplication-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11683,
    "cited": 0
  },
  {
    "name": "icon-management-official-183-196-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11574,
    "cited": 0
  },
  { "name": "master-key-tries-native.log", "kind": "file", "files": 1, "bytes": 11499, "cited": 0 },
  {
    "name": "seal-group-transform-reorder-240-244-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11442,
    "cited": 0
  },
  {
    "name": "seal-advanced-search-103-129-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11348,
    "cited": 0
  },
  {
    "name": "seal-advanced-search-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11346,
    "cited": 0
  },
  {
    "name": "icon-management-official-183-196-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11339,
    "cited": 0
  },
  {
    "name": "icon-management-official-183-196-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11312,
    "cited": 0
  },
  {
    "name": "icon-management-official-183-196-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11296,
    "cited": 0
  },
  {
    "name": "pending-autotype-safety-settings-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11281,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-frontend-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 11265,
    "cited": 0
  },
  {
    "name": "seal-recent-text-97-102-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11222,
    "cited": 0
  },
  {
    "name": "batches-43-60-gate-repair-application-audit-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 11165,
    "cited": 0
  },
  {
    "name": "seal-batches-4-12-evidence-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 11148,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-import-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 11127,
    "cited": 0
  },
  {
    "name": "deletion-policy-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 11039,
    "cited": 0
  },
  {
    "name": "batch-history-official-20261129-v3.cs",
    "kind": "file",
    "files": 1,
    "bytes": 10762,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 10752,
    "cited": 0
  },
  {
    "name": "batches-37-42-official-transforms-20261201-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 10752,
    "cited": 0
  },
  { "name": "xml-import-official.exe", "kind": "file", "files": 1, "bytes": 10752, "cited": 0 },
  {
    "name": "uri-patterns-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 10690,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-import-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 10651,
    "cited": 0
  },
  {
    "name": "seal-autotype-matching-20261129-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 10651,
    "cited": 0
  },
  {
    "name": "icon-management-official-183-196-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 10636,
    "cited": 0
  },
  {
    "name": "batches-43-60-frontend-continuation-20261201-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 10629,
    "cited": 0
  },
  {
    "name": "seal-autotype-matching-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 10621,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 10593,
    "cited": 0
  },
  {
    "name": "scoped-export-official-runner-20261201-v2",
    "kind": "dir",
    "files": 2,
    "bytes": 10512,
    "cited": 0
  },
  {
    "name": "scoped-export-official-runner-20261201-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 10482,
    "cited": 0
  },
  {
    "name": "empty-bin-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 10240,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 10240,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v2.exe",
    "kind": "file",
    "files": 1,
    "bytes": 10240,
    "cited": 0
  },
  {
    "name": "batch-history-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 10230,
    "cited": 0
  },
  {
    "name": "seal-autotype-matching-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 10229,
    "cited": 0
  },
  {
    "name": "repair-1736cedb9e918df6071781e7972fa0f6590ce48f.diff",
    "kind": "file",
    "files": 1,
    "bytes": 10212,
    "cited": 0
  },
  {
    "name": "display-font-94-96-preparation-20261202-v1",
    "kind": "dir",
    "files": 5,
    "bytes": 10137,
    "cited": 0
  },
  {
    "name": "history-purge-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 10114,
    "cited": 0
  },
  {
    "name": "entry-movement-history-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 10098,
    "cited": 0
  },
  {
    "name": "seal-escape-action-evidence-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 10070,
    "cited": 0
  },
  {
    "name": "history-mutation-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 10034,
    "cited": 0
  },
  {
    "name": "custom-field-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 9975,
    "cited": 0
  },
  {
    "name": "batches-4-12-frontend-affected-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 9961,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 9903,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 9901,
    "cited": 0
  },
  {
    "name": "test-batches-43-60-preview-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9860,
    "cited": 0
  },
  { "name": "menu-layout-evidence-v1.json", "kind": "file", "files": 1, "bytes": 9810, "cited": 0 },
  {
    "name": "update-autotype-hotkeys-docs-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9809,
    "cited": 0
  },
  { "name": "xml-official-harness-2.exe", "kind": "file", "files": 1, "bytes": 9728, "cited": 0 },
  {
    "name": "xml-official-harness-current.exe",
    "kind": "file",
    "files": 1,
    "bytes": 9728,
    "cited": 0
  },
  { "name": "xml-official-harness.exe", "kind": "file", "files": 1, "bytes": 9728, "cited": 0 },
  {
    "name": "seal-autotype-safety-evidence-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9717,
    "cited": 0
  },
  {
    "name": "prepare-search-official-103-126-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9695,
    "cited": 0
  },
  {
    "name": "deletion-policy-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 9632,
    "cited": 0
  },
  {
    "name": "prepare-search-official-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9600,
    "cited": 0
  },
  {
    "name": "prepare-search-official-103-126-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9591,
    "cited": 0
  },
  {
    "name": "seal-autotype-matching-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9586,
    "cited": 0
  },
  {
    "name": "recent-text-97-102-doc-close-20261202-v1",
    "kind": "dir",
    "files": 5,
    "bytes": 9512,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 9497,
    "cited": 0
  },
  {
    "name": "entry-delete-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 9494,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-formatter-only-review-20261204-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 9483,
    "cited": 0
  },
  {
    "name": "batches-43-60-picker-oracle-correction-20261201-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 9455,
    "cited": 0
  },
  {
    "name": "seal-password-reference-91-93-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9433,
    "cited": 0
  },
  {
    "name": "prepare-search-official-103-126-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9422,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-custom-320-table-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 9396,
    "cited": 0
  },
  {
    "name": "seal-batches-13-18-integration-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9340,
    "cited": 0
  },
  { "name": "xml-import-native-evidence", "kind": "dir", "files": 2, "bytes": 9339, "cited": 0 },
  {
    "name": "seal-window-search-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9309,
    "cited": 0
  },
  {
    "name": "seal-encrypted-export-88-90-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9303,
    "cited": 0
  },
  {
    "name": "scoped-export-85-87-seal-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9288,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-dark-320-table-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 9277,
    "cited": 0
  },
  {
    "name": "entry-duplication-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 9216,
    "cited": 0
  },
  {
    "name": "group-restore-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 9216,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AppConfigEx.Sections.cs",
    "kind": "file",
    "files": 1,
    "bytes": 9087,
    "cited": 0
  },
  {
    "name": "prepare-batches-13-18-official-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 9082,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AppEnforcedConfig.cs",
    "kind": "file",
    "files": 1,
    "bytes": 9065,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-autotype-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 9044,
    "cited": 0
  },
  {
    "name": "continue-browser-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 9026,
    "cited": 0
  },
  {
    "name": "continue-browser-20261128-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 9026,
    "cited": 0
  },
  {
    "name": "prepare-batches-4-12-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8922,
    "cited": 0
  },
  {
    "name": "prepare-autotype-domain-native-diagnostic-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8914,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-results-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 8881,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-results-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 8881,
    "cited": 0
  },
  {
    "name": "create-batches-37-42-verification-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8876,
    "cited": 0
  },
  {
    "name": "prepare-batches-43-60-preview-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8824,
    "cited": 0
  },
  {
    "name": "autotype-domain-native-diagnostic-seal-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 8710,
    "cited": 0
  },
  {
    "name": "empty-bin-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 8704,
    "cited": 0
  },
  {
    "name": "history-mutation-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 8704,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v3.exe",
    "kind": "file",
    "files": 1,
    "bytes": 8704,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v2.exe",
    "kind": "file",
    "files": 1,
    "bytes": 8704,
    "cited": 0
  },
  {
    "name": "prepare-encrypted-export-ui-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8668,
    "cited": 0
  },
  { "name": "official-AesKdf.cs", "kind": "file", "files": 1, "bytes": 8656, "cited": 0 },
  {
    "name": "history-secret-red-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 8627,
    "cited": 0
  },
  { "name": "xml-official-resaved-2.xml", "kind": "file", "files": 1, "bytes": 8608, "cited": 0 },
  {
    "name": "xml-official-resaved-current.xml",
    "kind": "file",
    "files": 1,
    "bytes": 8608,
    "cited": 0
  },
  { "name": "xml-official-resaved.xml", "kind": "file", "files": 1, "bytes": 8608, "cited": 0 },
  {
    "name": "prepare-search-menu-regex-139-152-official-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8604,
    "cited": 0
  },
  {
    "name": "prepare-search-menu-regex-139-152-official-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8580,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 8559,
    "cited": 0
  },
  {
    "name": "metadata-history-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 8547,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 8524,
    "cited": 0
  },
  {
    "name": "seal-entry-menu-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8520,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 8489,
    "cited": 0
  },
  {
    "name": "prepare-search-menu-regex-139-152-official-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8452,
    "cited": 0
  },
  { "name": "official-Argon2Kdf.cs", "kind": "file", "files": 1, "bytes": 8445, "cited": 0 },
  {
    "name": "batches-43-60-preview-light-320-table-1-20261201-v1.png",
    "kind": "file",
    "files": 1,
    "bytes": 8405,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-inputs-20261201-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 8386,
    "cited": 0
  },
  {
    "name": "batches-43-60-preview-inputs-20261201-v2",
    "kind": "dir",
    "files": 3,
    "bytes": 8386,
    "cited": 0
  },
  {
    "name": "run-entry-batch-direct-comparison-257-273-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8382,
    "cited": 0
  },
  {
    "name": "seal-group-delete-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8328,
    "cited": 0
  },
  {
    "name": "run-entry-batch-257-273-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8317,
    "cited": 0
  },
  {
    "name": "test-autotype-safety-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8256,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-test-entry-list-system-lock.log",
    "kind": "file",
    "files": 1,
    "bytes": 8213,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 8192,
    "cited": 0
  },
  {
    "name": "entry-delete-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 8192,
    "cited": 0
  },
  {
    "name": "batches-13-18-official-20261130-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 8174,
    "cited": 0
  },
  {
    "name": "seal-deletion-policy-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8165,
    "cited": 0
  },
  {
    "name": "seal-subgroup-browsing-evidence-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8156,
    "cited": 0
  },
  {
    "name": "seal-group-restore-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8148,
    "cited": 0
  },
  {
    "name": "seal-full-editor-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8125,
    "cited": 0
  },
  {
    "name": "seal-recycle-restore-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8119,
    "cited": 0
  },
  {
    "name": "seal-history-foreground-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8113,
    "cited": 0
  },
  { "name": "Test.svelte", "kind": "file", "files": 1, "bytes": 8086, "cited": 0 },
  {
    "name": "seal-group-autotype-231-239-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 8061,
    "cited": 0
  },
  {
    "name": "group-autotype-210-230-report-draft-20261203-v1.md",
    "kind": "file",
    "files": 1,
    "bytes": 7975,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 7956,
    "cited": 0
  },
  {
    "name": "batches-13-18-official-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 7863,
    "cited": 0
  },
  {
    "name": "window-search-check-build-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 7857,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7838,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 7757,
    "cited": 0
  },
  {
    "name": "prepare-search-official-103-120-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7727,
    "cited": 0
  },
  {
    "name": "prepare-search-official-103-120-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7711,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v2.exe",
    "kind": "file",
    "files": 1,
    "bytes": 7680,
    "cited": 0
  },
  {
    "name": "metadata-history-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 7680,
    "cited": 0
  },
  {
    "name": "run-entry-batch-257-273-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7676,
    "cited": 0
  },
  {
    "name": "seal-display-font-94-96-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7657,
    "cited": 0
  },
  {
    "name": "generate-bitwarden-uri-oracle-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7572,
    "cited": 0
  },
  {
    "name": "seal-empty-bin-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7519,
    "cited": 0
  },
  {
    "name": "seal-batch-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7454,
    "cited": 0
  },
  {
    "name": "batches-43-60-verification-format-receipt-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 7411,
    "cited": 0
  },
  {
    "name": "run-group-batch-245-256-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7399,
    "cited": 0
  },
  { "name": "escape-staged-source-v1.json", "kind": "file", "files": 1, "bytes": 7360, "cited": 0 },
  {
    "name": "keyfile-search-build-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 7338,
    "cited": 0
  },
  {
    "name": "master-key-open-build-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 7338,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-build-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 7295,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v2.cs",
    "kind": "file",
    "files": 1,
    "bytes": 7287,
    "cited": 0
  },
  {
    "name": "extract-group-transform-reorder-240-244-acceptance-only-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7271,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 7256,
    "cited": 0
  },
  {
    "name": "master-key-tries-build-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 7179,
    "cited": 0
  },
  {
    "name": "seal-attachment-edit-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7173,
    "cited": 0
  },
  {
    "name": "custom-field-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 7168,
    "cited": 0
  },
  {
    "name": "history-creation-official-20261128-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 7168,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-official-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 7168,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 7168,
    "cited": 0
  },
  {
    "name": "prepare-window-search-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7165,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-inputs-20261130-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 7107,
    "cited": 0
  },
  {
    "name": "seal-entry-delete-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7101,
    "cited": 0
  },
  { "name": "webdav-xml-evidence-v1.json", "kind": "file", "files": 1, "bytes": 7096, "cited": 0 },
  {
    "name": "full-editor-history-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 7077,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-results-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 7053,
    "cited": 0
  },
  {
    "name": "seal-history-mutation-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7031,
    "cited": 0
  },
  {
    "name": "recent-text-97-102-preparation-20261202-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 7021,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v2-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 7007,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v2-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 7004,
    "cited": 0
  },
  {
    "name": "seal-entry-movement-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 7004,
    "cited": 0
  },
  {
    "name": "seal-history-purge-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6989,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 6958,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-affected-20261130-v1-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 6958,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 6958,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 6958,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 6958,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 6958,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 6958,
    "cited": 0
  },
  {
    "name": "batches-13-18-archive-build-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 6956,
    "cited": 0
  },
  {
    "name": "seal-custom-field-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6914,
    "cited": 0
  },
  {
    "name": "run-entry-batch-287-307-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6913,
    "cited": 0
  },
  {
    "name": "autotype-wire-evidence-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 6900,
    "cited": 0
  },
  {
    "name": "test-batches-31-36-preview-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6873,
    "cited": 0
  },
  {
    "name": "test-batches-31-36-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6871,
    "cited": 0
  },
  {
    "name": "seal-merge-history-expiry-evidence-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6790,
    "cited": 0
  },
  {
    "name": "batches-4-12-maintenance-abort-fixture-20261130-v1.rs",
    "kind": "file",
    "files": 1,
    "bytes": 6746,
    "cited": 0
  },
  {
    "name": "prepare-batches-31-36-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6731,
    "cited": 0
  },
  {
    "name": "seal-group-times-20261128-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6718,
    "cited": 0
  },
  {
    "name": "close-native-advanced-search-docs-130-138-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6684,
    "cited": 0
  },
  {
    "name": "history-secret-green-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 6681,
    "cited": 0
  },
  {
    "name": "prepare-batches-37-42-official-transforms-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6680,
    "cited": 0
  },
  {
    "name": "entry-movement-history-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 6656,
    "cited": 0
  },
  {
    "name": "group-times-official-20261128-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 6656,
    "cited": 0
  },
  {
    "name": "merge-times-official-20261128-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 6656,
    "cited": 0
  },
  {
    "name": "unified-43-84-native-oracle-isolated-20261201-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 6652,
    "cited": 0
  },
  {
    "name": "file-reload-preview-server-error.log",
    "kind": "file",
    "files": 1,
    "bytes": 6637,
    "cited": 0
  },
  {
    "name": "pending-autotype-safety-window-fixture-20261130-v1.rs",
    "kind": "file",
    "files": 1,
    "bytes": 6608,
    "cited": 0
  },
  {
    "name": "batches-31-36-preview-inputs-20261130-v2",
    "kind": "dir",
    "files": 3,
    "bytes": 6588,
    "cited": 0
  },
  {
    "name": "seal-history-metadata-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6577,
    "cited": 0
  },
  {
    "name": "password-reference-91-93-preparation-20261201-v2",
    "kind": "dir",
    "files": 3,
    "bytes": 6469,
    "cited": 0
  },
  {
    "name": "prepare-icon-management-183-196-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6467,
    "cited": 0
  },
  {
    "name": "prepare-icon-management-183-196-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6467,
    "cited": 0
  },
  {
    "name": "prepare-icon-management-183-196-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6467,
    "cited": 0
  },
  {
    "name": "seal-metadata-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6442,
    "cited": 0
  },
  {
    "name": "empty-bin-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 6435,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 6397,
    "cited": 0
  },
  {
    "name": "seal-history-secret-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6371,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-warning-custom-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 6366,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-warning-dark-en-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 6366,
    "cited": 0
  },
  {
    "name": "test-batches-13-18-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6335,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceCustomConfig.cs",
    "kind": "file",
    "files": 1,
    "bytes": 6303,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-format-only-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 6286,
    "cited": 0
  },
  {
    "name": "close-advanced-search-103-129-docs-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6246,
    "cited": 0
  },
  {
    "name": "seal-autotype-wire-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6243,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v1-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 6235,
    "cited": 0
  },
  { "name": "webdav-xml-dotnet-v1.json", "kind": "file", "files": 1, "bytes": 6224, "cited": 0 },
  {
    "name": "history-metadata-browser-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 6220,
    "cited": 0
  },
  {
    "name": "create-batch-official-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6207,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-preflight-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 6169,
    "cited": 0
  },
  {
    "name": "password-reference-91-93-doc-close-20261202-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 6166,
    "cited": 0
  },
  { "name": "seal-drop-back-native-v3.mjs", "kind": "file", "files": 1, "bytes": 6143, "cited": 0 },
  {
    "name": "seal-group-times-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6131,
    "cited": 0
  },
  {
    "name": "freeze-batches-43-60-gate-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6077,
    "cited": 0
  },
  {
    "name": "group-times-red-20261128-v5.log",
    "kind": "file",
    "files": 1,
    "bytes": 6057,
    "cited": 0
  },
  {
    "name": "prepare-group-transform-reorder-240-244-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6056,
    "cited": 0
  },
  {
    "name": "prepare-icon-management-183-196-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6050,
    "cited": 0
  },
  {
    "name": "prepare-icon-management-183-196-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 6050,
    "cited": 0
  },
  {
    "name": "batches-43-60-global-idle-test-prefix-20261201-v1.txt",
    "kind": "file",
    "files": 1,
    "bytes": 6024,
    "cited": 0
  },
  {
    "name": "group-times-red-20261128-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 6012,
    "cited": 0
  },
  {
    "name": "group-autotype-210-226-coverage-preparation-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 5977,
    "cited": 0
  },
  {
    "name": "seal-history-creation-evidence-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5971,
    "cited": 0
  },
  {
    "name": "prepare-search-tag-menu-153-165-gate-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5960,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v2.cs",
    "kind": "file",
    "files": 1,
    "bytes": 5957,
    "cited": 0
  },
  {
    "name": "prepare-tag-quick-edit-166-182-gate-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5957,
    "cited": 0
  },
  { "name": "extract-master-key-form.mjs", "kind": "file", "files": 1, "bytes": 5944, "cited": 0 },
  {
    "name": "advanced-search-preparation-failures-20261202-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 5935,
    "cited": 0
  },
  { "name": "tls125-targeted.log", "kind": "file", "files": 1, "bytes": 5913, "cited": 0 },
  {
    "name": "prepare-search-tag-menu-153-165-gate-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5887,
    "cited": 0
  },
  {
    "name": "scoped-export-85-87-affected-runner-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5831,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-vendor-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 5829,
    "cited": 0
  },
  {
    "name": "display-font-94-96-doc-close-20261202-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 5828,
    "cited": 0
  },
  {
    "name": "prepare-recent-text-casing-oracle-97-102-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5828,
    "cited": 0
  },
  {
    "name": "drop-back-native-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 5821,
    "cited": 0
  },
  {
    "name": "group-times-red-20261128-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 5795,
    "cited": 0
  },
  {
    "name": "integrate-batches-43-60-attempt-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5791,
    "cited": 0
  },
  {
    "name": "prepare-escape-snapshot-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5771,
    "cited": 0
  },
  {
    "name": "test-window-search-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5747,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-staged-provenance-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 5740,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceSecurity.cs",
    "kind": "file",
    "files": 1,
    "bytes": 5730,
    "cited": 0
  },
  { "name": "official-AceSecurity.cs", "kind": "file", "files": 1, "bytes": 5730, "cited": 0 },
  {
    "name": "seal-webdav-xml-evidence-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5706,
    "cited": 0
  },
  {
    "name": "seal-linked-fields-evidence-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5704,
    "cited": 0
  },
  {
    "name": "test-batches-37-42-preview-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5687,
    "cited": 0
  },
  {
    "name": "history-creation-red-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 5678,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 5650,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-acceptance-precommit-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 5646,
    "cited": 0
  },
  {
    "name": "prepare-recent-text-casing-oracle-97-102-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5644,
    "cited": 0
  },
  {
    "name": "history-metadata-official-20261128-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 5632,
    "cited": 0
  },
  {
    "name": "history-properties-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 5632,
    "cited": 0
  },
  { "name": "subgroup-official-v1.exe", "kind": "file", "files": 1, "bytes": 5632, "cited": 0 },
  {
    "name": "seal-merge-times-evidence-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5630,
    "cited": 0
  },
  { "name": "escape-browser-v3.mjs", "kind": "file", "files": 1, "bytes": 5624, "cited": 0 },
  {
    "name": "close-advanced-search-103-129-docs-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5591,
    "cited": 0
  },
  {
    "name": "seal-history-attachment-diff-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5548,
    "cited": 0
  },
  {
    "name": "run-batches-43-60-frontend-continuation-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5543,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 5521,
    "cited": 0
  },
  { "name": "xml-native-complete-2.xml", "kind": "file", "files": 1, "bytes": 5502, "cited": 0 },
  { "name": "xml-native-current.xml", "kind": "file", "files": 1, "bytes": 5502, "cited": 0 },
  {
    "name": "prepare-tag-quick-edit-166-182-affected-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5495,
    "cited": 0
  },
  {
    "name": "freeze-batches-31-36-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5475,
    "cited": 0
  },
  {
    "name": "freeze-batches-37-42-gate-20261201-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5475,
    "cited": 0
  },
  {
    "name": "prepare-advanced-search-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5467,
    "cited": 0
  },
  {
    "name": "seal-history-properties-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5458,
    "cited": 0
  },
  { "name": "menu-layout-browser-v2.mjs", "kind": "file", "files": 1, "bytes": 5444, "cited": 0 },
  {
    "name": "group-batch-245-256-local-repair-commits-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 5430,
    "cited": 0
  },
  {
    "name": "prepare-group-autotype-231-239-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5430,
    "cited": 0
  },
  { "name": "escape-browser-v3.json", "kind": "file", "files": 1, "bytes": 5428, "cited": 0 },
  {
    "name": "freeze-batches-37-42-gate-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5428,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 5424,
    "cited": 0
  },
  {
    "name": "create-autotype-matching-oracle-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5423,
    "cited": 0
  },
  {
    "name": "prepare-deletion-policy-official-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5416,
    "cited": 0
  },
  {
    "name": "prepare-encrypted-frontend-tests-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5415,
    "cited": 0
  },
  {
    "name": "run-batches-4-12-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5406,
    "cited": 0
  },
  {
    "name": "history-properties-browser-20261129-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5377,
    "cited": 0
  },
  {
    "name": "create-autotype-matching-oracle-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5363,
    "cited": 0
  },
  { "name": "escape-browser-v1.mjs", "kind": "file", "files": 1, "bytes": 5359, "cited": 0 },
  { "name": "escape-browser-v2.mjs", "kind": "file", "files": 1, "bytes": 5359, "cited": 0 },
  { "name": "escape-handlers-v1.js", "kind": "file", "files": 1, "bytes": 5333, "cited": 0 },
  {
    "name": "encrypted-export-88-90-doc-close-20261201-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 5322,
    "cited": 0
  },
  {
    "name": "prepare-history-properties-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5321,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-warning-light-zh-CN-320-20261130-v2.png",
    "kind": "file",
    "files": 1,
    "bytes": 5302,
    "cited": 0
  },
  {
    "name": "batches-4-12-preview-warning-light-zh-CN-320-20261130-v3.png",
    "kind": "file",
    "files": 1,
    "bytes": 5302,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-vendor-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 5294,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-keepass-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 5290,
    "cited": 0
  },
  { "name": "xml-native-complete.xml", "kind": "file", "files": 1, "bytes": 5290, "cited": 0 },
  {
    "name": "seal-batches-31-36-commit-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5263,
    "cited": 0
  },
  {
    "name": "expand-advanced-search-prep-103-126-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5256,
    "cited": 0
  },
  {
    "name": "seal-batches-37-42-commit-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5256,
    "cited": 0
  },
  { "name": "menu-layout-browser-v1.mjs", "kind": "file", "files": 1, "bytes": 5225, "cited": 0 },
  {
    "name": "create-autotype-matching-oracle-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5218,
    "cited": 0
  },
  {
    "name": "history-properties-browser-20261129-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5199,
    "cited": 0
  },
  {
    "name": "freeze-batches-25-30-gate-20261130-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5196,
    "cited": 0
  },
  {
    "name": "history-properties-browser-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5190,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-check-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 5189,
    "cited": 0
  },
  {
    "name": "history-properties-browser-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5183,
    "cited": 0
  },
  {
    "name": "autotype-matching-check-preflight-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 5181,
    "cited": 0
  },
  {
    "name": "history-properties-browser-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5171,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 5169,
    "cited": 0
  },
  { "name": "seal-menu-layout-v1.mjs", "kind": "file", "files": 1, "bytes": 5146, "cited": 0 },
  {
    "name": "prepare-group-transform-reorder-240-244-affected-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5132,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 5120,
    "cited": 0
  },
  {
    "name": "history-foreground-official-20261129-v1.exe",
    "kind": "file",
    "files": 1,
    "bytes": 5120,
    "cited": 0
  },
  {
    "name": "prepare-advanced-search-103-126-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5119,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 5100,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-results-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 5053,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-vendor-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 5042,
    "cited": 0
  },
  { "name": "seal-drop-back-native-v1.mjs", "kind": "file", "files": 1, "bytes": 5042, "cited": 0 },
  {
    "name": "run-batches-4-12-gate-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5033,
    "cited": 0
  },
  {
    "name": "batches-37-42-official-transforms-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 5015,
    "cited": 0
  },
  {
    "name": "freeze-batches-25-30-gate-20261130-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 5001,
    "cited": 0
  },
  {
    "name": "prepare-freeze-recent-text-97-102-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4972,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-frontend-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 4967,
    "cited": 0
  },
  {
    "name": "prepare-group-autotype-210-230-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4945,
    "cited": 0
  },
  {
    "name": "batches-25-30-build-artifact-reuse-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 4886,
    "cited": 0
  },
  {
    "name": "integrate-batches-37-42-attempt-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4875,
    "cited": 0
  },
  { "name": "xml-import-official.cs", "kind": "file", "files": 1, "bytes": 4873, "cited": 0 },
  {
    "name": "integrate-batches-31-36-attempt-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4867,
    "cited": 0
  },
  {
    "name": "run-batches-25-30-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4850,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-documentation-format-check-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 4848,
    "cited": 0
  },
  { "name": "escape-page-red-v1.log", "kind": "file", "files": 1, "bytes": 4847, "cited": 0 },
  {
    "name": "prepare-advanced-search-103-120-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4823,
    "cited": 0
  },
  {
    "name": "run-batches-19-24-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4811,
    "cited": 0
  },
  {
    "name": "freeze-batches-25-30-gate-20261130-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4797,
    "cited": 0
  },
  {
    "name": "password-reference-91-93-affected-runner-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4794,
    "cited": 0
  },
  {
    "name": "prepare-deletion-policy-preview-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4792,
    "cited": 0
  },
  {
    "name": "batches-37-42-official-transforms-20261201-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4778,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v3.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4767,
    "cited": 0
  },
  { "name": "subgroup-browsing-red-v1.log", "kind": "file", "files": 1, "bytes": 4759, "cited": 0 },
  {
    "name": "batches-13-18-unified-20261130-v4-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 4756,
    "cited": 0
  },
  {
    "name": "run-batches-13-18-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4748,
    "cited": 0
  },
  {
    "name": "webdav-status-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 4743,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 4741,
    "cited": 0
  },
  {
    "name": "run-batches-43-60-gate-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4719,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-acceptance-commit-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 4714,
    "cited": 0
  },
  {
    "name": "prepare-batches-4-12-gate-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4712,
    "cited": 0
  },
  { "name": "linked-fields-native-v1.log", "kind": "file", "files": 1, "bytes": 4711, "cited": 0 },
  {
    "name": "run-entry-batch-287-307-native-affected-20261204-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4710,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v2.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4707,
    "cited": 0
  },
  {
    "name": "close-recent-text-docs-97-102-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4706,
    "cited": 0
  },
  {
    "name": "run-batches-31-36-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4703,
    "cited": 0
  },
  {
    "name": "run-batches-37-42-gate-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4703,
    "cited": 0
  },
  {
    "name": "group-restore-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4699,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-documentation-gate-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 4676,
    "cited": 0
  },
  {
    "name": "entry-delete-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 4655,
    "cited": 0
  },
  {
    "name": "prepare-batches-13-18-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4645,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-preflight-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 4644,
    "cited": 0
  },
  {
    "name": "freeze-batches-25-30-gate-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4635,
    "cited": 0
  },
  {
    "name": "test-batches-25-30-preview-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4628,
    "cited": 0
  },
  {
    "name": "test-batches-25-30-preview-20261130-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4628,
    "cited": 0
  },
  {
    "name": "test-batches-25-30-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4625,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-preflight-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 4609,
    "cited": 0
  },
  {
    "name": "freeze-batches-25-30-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4609,
    "cited": 0
  },
  {
    "name": "freeze-batches-25-30-gate-20261130-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4607,
    "cited": 0
  },
  {
    "name": "entry-duplication-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4596,
    "cited": 0
  },
  {
    "name": "master-key-force-once-red.log",
    "kind": "file",
    "files": 1,
    "bytes": 4584,
    "cited": 0
  },
  {
    "name": "entry-delete-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4572,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v3.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4568,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4562,
    "cited": 0
  },
  {
    "name": "history-foreground-browser-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 4562,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v2.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4545,
    "cited": 0
  },
  { "name": "escape-browser-v1.json", "kind": "file", "files": 1, "bytes": 4533, "cited": 0 },
  { "name": "escape-browser-v2.json", "kind": "file", "files": 1, "bytes": 4533, "cited": 0 },
  { "name": "xml-export-patch-tests-2.log", "kind": "file", "files": 1, "bytes": 4526, "cited": 0 },
  {
    "name": "run-batches-25-30-archive-affected-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4497,
    "cited": 0
  },
  {
    "name": "expand-official-search-values-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4480,
    "cited": 0
  },
  {
    "name": "expand-advanced-search-prep-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4474,
    "cited": 0
  },
  {
    "name": "run-batches-25-30-archive-native-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4462,
    "cited": 0
  },
  {
    "name": "seal-webdav-status-evidence-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4459,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-native-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 4456,
    "cited": 0
  },
  {
    "name": "integrate-batches-25-30-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4442,
    "cited": 0
  },
  { "name": "subgroup-browser-v1.mjs", "kind": "file", "files": 1, "bytes": 4401, "cited": 0 },
  {
    "name": "run-batches-25-30-affected-frontend-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4397,
    "cited": 0
  },
  {
    "name": "continue-browser-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4393,
    "cited": 0
  },
  {
    "name": "continue-browser-20261128-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4393,
    "cited": 0
  },
  {
    "name": "history-mutation-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4391,
    "cited": 0
  },
  {
    "name": "close-password-reference-docs-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4385,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-source-archive-20261130-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 4354,
    "cited": 0
  },
  {
    "name": "seal-bitwarden-uri-evidence-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4335,
    "cited": 0
  },
  {
    "name": "create-history-properties-preview-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4330,
    "cited": 0
  },
  {
    "name": "continue-advanced-search-contract-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4301,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v2.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4300,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4298,
    "cited": 0
  },
  {
    "name": "xml-official-harness-current.cs",
    "kind": "file",
    "files": 1,
    "bytes": 4298,
    "cited": 0
  },
  {
    "name": "encrypted-export-88-90-affected-runner-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4295,
    "cited": 0
  },
  {
    "name": "prepare-batches-37-42-preview-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4290,
    "cited": 0
  },
  { "name": "xml-official-harness-2.cs", "kind": "file", "files": 1, "bytes": 4289, "cited": 0 },
  {
    "name": "batches-25-30-affected-frontend-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 4275,
    "cited": 0
  },
  {
    "name": "continue-advanced-search-native-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4268,
    "cited": 0
  },
  {
    "name": "prepare-group-properties-197-209-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4265,
    "cited": 0
  },
  {
    "name": "prepare-group-properties-197-209-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4265,
    "cited": 0
  },
  {
    "name": "finalize-group-transform-reorder-240-244-docs-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4249,
    "cited": 0
  },
  {
    "name": "prepare-batches-4-12-oracles-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4246,
    "cited": 0
  },
  {
    "name": "prepare-group-properties-197-209-affected-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4246,
    "cited": 0
  },
  {
    "name": "prepare-group-properties-197-209-affected-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4246,
    "cited": 0
  },
  {
    "name": "run-entry-batch-direct-comparison-274-286-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4246,
    "cited": 0
  },
  {
    "name": "run-entry-batch-direct-comparison-274-286-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4246,
    "cited": 0
  },
  { "name": "subgroup-browser-v1.json", "kind": "file", "files": 1, "bytes": 4229, "cited": 0 },
  { "name": "xml-official-harness.cs", "kind": "file", "files": 1, "bytes": 4225, "cited": 0 },
  {
    "name": "batches-4-12-gate-20261130-v1-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 4196,
    "cited": 0
  },
  {
    "name": "autotype-safety-format-setup-green-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 4194,
    "cited": 0
  },
  {
    "name": "prepare-group-properties-197-209-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4184,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-native-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 4174,
    "cited": 0
  },
  {
    "name": "run-window-search-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4160,
    "cited": 0
  },
  {
    "name": "seal-batches-13-18-commit-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4160,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-final-seal-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 4142,
    "cited": 0
  },
  {
    "name": "prepare-group-properties-197-209-affected-20261203-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4132,
    "cited": 0
  },
  {
    "name": "master-key-force-once-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 4121,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 4115,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-inputs-20261130-v2",
    "kind": "dir",
    "files": 4,
    "bytes": 4103,
    "cited": 0
  },
  {
    "name": "prepare-group-autotype-210-226-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4091,
    "cited": 0
  },
  {
    "name": "icon-management-183-196-gate-20261202-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 4090,
    "cited": 0
  },
  {
    "name": "group-delete-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 4074,
    "cited": 0
  },
  {
    "name": "history-foreground-browser-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 4070,
    "cited": 0
  },
  {
    "name": "merge-times-red-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 4064,
    "cited": 0
  },
  {
    "name": "batches-37-42-official-transforms-20261201-v1-input.json",
    "kind": "file",
    "files": 1,
    "bytes": 4042,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 4037,
    "cited": 0
  },
  {
    "name": "prepare-autotype-safety-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3985,
    "cited": 0
  },
  {
    "name": "batches-4-12-verification-plan-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 3981,
    "cited": 0
  },
  {
    "name": "metadata-history-red-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3966,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-final-owned-format-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 3936,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 3927,
    "cited": 0
  },
  {
    "name": "autotype-wire-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3911,
    "cited": 0
  },
  {
    "name": "escape-snapshot-source-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 3911,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v3-test-entry-list-system-lock.log",
    "kind": "file",
    "files": 1,
    "bytes": 3903,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v3-test-entry-list-system-lock.log",
    "kind": "file",
    "files": 1,
    "bytes": 3903,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-entry-list-system-lock.log",
    "kind": "file",
    "files": 1,
    "bytes": 3903,
    "cited": 0
  },
  {
    "name": "commit-recent-text-97-102-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3902,
    "cited": 0
  },
  {
    "name": "run-batches-4-12-maintenance-persistence-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3890,
    "cited": 0
  },
  {
    "name": "prepare-encrypted-command-fixture-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3889,
    "cited": 0
  },
  {
    "name": "recycle-restore-red-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 3874,
    "cited": 0
  },
  {
    "name": "seal-uri-patterns-evidence-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3871,
    "cited": 0
  },
  {
    "name": "archive-search-menu-regex-doc-close-139-152-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3868,
    "cited": 0
  },
  {
    "name": "archive-search-menu-regex-doc-close-139-152-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3865,
    "cited": 0
  },
  {
    "name": "prepare-menu-layout-v2-generated.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3863,
    "cited": 0
  },
  { "name": "prepare-menu-layout-v1.mjs", "kind": "file", "files": 1, "bytes": 3855, "cited": 0 },
  {
    "name": "batches-37-42-preview-inputs-20261201-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 3838,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-inputs-20261130-v1",
    "kind": "dir",
    "files": 3,
    "bytes": 3818,
    "cited": 0
  },
  {
    "name": "metadata-history-red-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 3804,
    "cited": 0
  },
  {
    "name": "prepare-entry-duplication-preview-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3793,
    "cited": 0
  },
  {
    "name": "empty-bin-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3776,
    "cited": 0
  },
  { "name": "escape-preview-v1.svelte", "kind": "file", "files": 1, "bytes": 3770, "cited": 0 },
  { "name": "escape-preview-v2.svelte", "kind": "file", "files": 1, "bytes": 3770, "cited": 0 },
  {
    "name": "history-creation-official-20261128-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 3762,
    "cited": 0
  },
  {
    "name": "seal-merge-undated-evidence-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3749,
    "cited": 0
  },
  { "name": "GroupDrag.svelte", "kind": "file", "files": 1, "bytes": 3733, "cited": 0 },
  {
    "name": "update-entry-duplication-provenance-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3732,
    "cited": 0
  },
  {
    "name": "prepare-group-transform-reorder-240-244-affected-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3728,
    "cited": 0
  },
  {
    "name": "prepare-group-transform-reorder-240-244-affected-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3728,
    "cited": 0
  },
  {
    "name": "test-entry-menu-preview-20261130-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3723,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3721,
    "cited": 0
  },
  {
    "name": "test-entry-menu-preview-20261130-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3721,
    "cited": 0
  },
  {
    "name": "prepare-native-advanced-search-130-138-gate-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3708,
    "cited": 0
  },
  {
    "name": "history-foreground-frontend-green-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3705,
    "cited": 0
  },
  {
    "name": "run-group-batch-frontend-245-256-affected-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3696,
    "cited": 0
  },
  {
    "name": "prepare-group-properties-197-209-affected-20261203-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3682,
    "cited": 0
  },
  {
    "name": "archive-native-advanced-search-doc-close-130-138-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3680,
    "cited": 0
  },
  {
    "name": "seal-native-uri-locked-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3678,
    "cited": 0
  },
  {
    "name": "prepare-batches-25-30-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3669,
    "cited": 0
  },
  {
    "name": "recycle-restore-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3667,
    "cited": 0
  },
  {
    "name": "autotype-domain-native-diagnostic-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3665,
    "cited": 0
  },
  {
    "name": "edit-autotype-matching-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3655,
    "cited": 0
  },
  {
    "name": "empty-bin-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 3650,
    "cited": 0
  },
  {
    "name": "history-metadata-browser-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3650,
    "cited": 0
  },
  {
    "name": "test-entry-menu-preview-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3647,
    "cited": 0
  },
  {
    "name": "test-entry-menu-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3645,
    "cited": 0
  },
  {
    "name": "audit-apply-batches-43-60-gate-repair-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3631,
    "cited": 0
  },
  {
    "name": "audit-apply-batches-43-60-gate-repair-20261201-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3631,
    "cited": 0
  },
  {
    "name": "prepare-history-purge-seal-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3631,
    "cited": 0
  },
  {
    "name": "batches-31-36-verification-format-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 3630,
    "cited": 0
  },
  { "name": "webdav-xml-green-v3.log", "kind": "file", "files": 1, "bytes": 3621, "cited": 0 },
  {
    "name": "run-group-transform-reorder-240-244-remaining-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3620,
    "cited": 0
  },
  {
    "name": "update-entry-menu-docs-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3617,
    "cited": 0
  },
  {
    "name": "freeze-batches-13-18-gate-20261130-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3600,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 3594,
    "cited": 0
  },
  {
    "name": "prepare-entry-delete-seal-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3580,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 3565,
    "cited": 0
  },
  {
    "name": "file-reload-inline-preview.html",
    "kind": "file",
    "files": 1,
    "bytes": 3564,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-preflight-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 3563,
    "cited": 0
  },
  {
    "name": "group-times-red-20261128-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 3562,
    "cited": 0
  },
  {
    "name": "freeze-batches-13-18-gate-20261130-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3561,
    "cited": 0
  },
  {
    "name": "freeze-batches-19-24-gate-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3543,
    "cited": 0
  },
  {
    "name": "seal-batches-25-30-commit-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3541,
    "cited": 0
  },
  {
    "name": "freeze-batches-13-18-gate-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3517,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-idle-exit.log",
    "kind": "file",
    "files": 1,
    "bytes": 3515,
    "cited": 0
  },
  {
    "name": "compare-group-autotype-231-239-official-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3513,
    "cited": 0
  },
  {
    "name": "password-reference-native-oracle-20261202-v1",
    "kind": "dir",
    "files": 2,
    "bytes": 3510,
    "cited": 0
  },
  {
    "name": "freeze-batches-19-24-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3506,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 3504,
    "cited": 0
  },
  {
    "name": "seal-batches-19-24-commit-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3504,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 3499,
    "cited": 0
  },
  {
    "name": "prepare-group-properties-final-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3498,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 3492,
    "cited": 0
  },
  {
    "name": "group-restore-green-service-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 3489,
    "cited": 0
  },
  {
    "name": "close-display-font-docs-94-96-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3487,
    "cited": 0
  },
  {
    "name": "prepare-drop-back-native-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3486,
    "cited": 0
  },
  {
    "name": "prepare-drop-back-native-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3486,
    "cited": 0
  },
  {
    "name": "prepare-drop-back-native-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3486,
    "cited": 0
  },
  {
    "name": "freeze-batches-43-60-verifier-red-repair-20261201-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3461,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-frontend-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3439,
    "cited": 0
  },
  { "name": "webdav-xml-green-v1.log", "kind": "file", "files": 1, "bytes": 3439, "cited": 0 },
  {
    "name": "run-tag-quick-edit-166-182-affected-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3412,
    "cited": 0
  },
  {
    "name": "stage-batches-4-12-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3398,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-240-244-remaining-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3376,
    "cited": 0
  },
  {
    "name": "stage-group-properties-vendor-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3370,
    "cited": 0
  },
  { "name": "linked-fields-full-v4.log", "kind": "file", "files": 1, "bytes": 3316, "cited": 0 },
  {
    "name": "close-search-tag-menu-153-165-docs-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3304,
    "cited": 0
  },
  {
    "name": "close-search-tag-menu-153-165-docs-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3303,
    "cited": 0
  },
  {
    "name": "batches-25-30-preview-inputs-20261130-v3",
    "kind": "dir",
    "files": 3,
    "bytes": 3295,
    "cited": 0
  },
  {
    "name": "continue-advanced-search-frontend-103-129-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3295,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-service-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 3291,
    "cited": 0
  },
  {
    "name": "run-batches-13-18-native-continuation-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3289,
    "cited": 0
  },
  {
    "name": "batch-history-red-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 3286,
    "cited": 0
  },
  {
    "name": "run-group-batch-command-format-245-256-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3282,
    "cited": 0
  },
  {
    "name": "group-properties-216-reviewed-overlay-20261203-v1.patch",
    "kind": "file",
    "files": 1,
    "bytes": 3271,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 3269,
    "cited": 0
  },
  { "name": "webdav-xml-green-v2.log", "kind": "file", "files": 1, "bytes": 3264, "cited": 0 },
  {
    "name": "run-tag-quick-edit-166-182-affected-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3259,
    "cited": 0
  },
  {
    "name": "run-tag-quick-edit-166-182-affected-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3259,
    "cited": 0
  },
  {
    "name": "prepare-history-mutation-seal-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3255,
    "cited": 0
  },
  {
    "name": "continue-advanced-search-frontend-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3236,
    "cited": 0
  },
  {
    "name": "group-times-red-20261128-v6.log",
    "kind": "file",
    "files": 1,
    "bytes": 3228,
    "cited": 0
  },
  {
    "name": "run-tag-quick-edit-166-182-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3197,
    "cited": 0
  },
  {
    "name": "compare-group-transform-reorder-240-244-official-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3194,
    "cited": 0
  },
  {
    "name": "group-restore-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3187,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 3183,
    "cited": 0
  },
  {
    "name": "stage-autotype-safety-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3173,
    "cited": 0
  },
  {
    "name": "metadata-history-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 3171,
    "cited": 0
  },
  {
    "name": "custom-field-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 3162,
    "cited": 0
  },
  { "name": "webdav-xml-green-v4.log", "kind": "file", "files": 1, "bytes": 3161, "cited": 0 },
  { "name": "webdav-xml-native-v1.log", "kind": "file", "files": 1, "bytes": 3160, "cited": 0 },
  {
    "name": "batches-25-30-documentation-edit-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 3143,
    "cited": 0
  },
  {
    "name": "seal-autotype-domain-native-diagnostic-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3143,
    "cited": 0
  },
  {
    "name": "update-recycle-alignment-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3133,
    "cited": 0
  },
  {
    "name": "merge-times-official-20261128-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 3123,
    "cited": 0
  },
  {
    "name": "master-key-time-prior-fixture.log",
    "kind": "file",
    "files": 1,
    "bytes": 3115,
    "cited": 0
  },
  {
    "name": "prepare-icon-management-seal-183-196-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3107,
    "cited": 0
  },
  {
    "name": "run-batches-37-42-native-continuation-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3105,
    "cited": 0
  },
  {
    "name": "prepare-icon-management-seal-183-196-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3102,
    "cited": 0
  },
  {
    "name": "prepare-search-menu-regex-139-152-affected-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3097,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-official-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 3093,
    "cited": 0
  },
  {
    "name": "commit-batches-4-12-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3090,
    "cited": 0
  },
  {
    "name": "group-times-official-20261128-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 3086,
    "cited": 0
  },
  {
    "name": "batches-19-24-documentation-edit-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 3073,
    "cited": 0
  },
  {
    "name": "run-search-tag-menu-153-165-gate-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3059,
    "cited": 0
  },
  {
    "name": "run-search-tag-menu-153-165-gate-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3059,
    "cited": 0
  },
  {
    "name": "run-tag-quick-edit-166-182-gate-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3058,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-tray-paths.log",
    "kind": "file",
    "files": 1,
    "bytes": 3054,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-tray-paths.log",
    "kind": "file",
    "files": 1,
    "bytes": 3054,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v2-test-idle-exit.log",
    "kind": "file",
    "files": 1,
    "bytes": 3021,
    "cited": 0
  },
  {
    "name": "freeze-batches-43-60-frontend-red-repair-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3018,
    "cited": 0
  },
  { "name": "xml-import-evidence.json", "kind": "file", "files": 1, "bytes": 3014, "cited": 0 },
  {
    "name": "prepare-native-advanced-search-130-138-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3012,
    "cited": 0
  },
  {
    "name": "prepare-native-advanced-search-130-138-affected-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3010,
    "cited": 0
  },
  {
    "name": "prepare-search-menu-regex-139-152-final-gate-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3006,
    "cited": 0
  },
  {
    "name": "prepare-search-menu-regex-139-152-affected-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 3000,
    "cited": 0
  },
  {
    "name": "entry-delete-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2998,
    "cited": 0
  },
  {
    "name": "prepare-search-menu-regex-139-152-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2998,
    "cited": 0
  },
  {
    "name": "prepare-search-menu-regex-139-152-affected-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2998,
    "cited": 0
  },
  {
    "name": "group-restore-red-native-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 2995,
    "cited": 0
  },
  {
    "name": "run-batches-19-24-native-continuation-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2992,
    "cited": 0
  },
  {
    "name": "subgroup-browsing-green-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2984,
    "cited": 0
  },
  {
    "name": "group-properties-native-diagnostic-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2979,
    "cited": 0
  },
  {
    "name": "check-search-tag-menu-153-165-staged-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2977,
    "cited": 0
  },
  {
    "name": "run-batches-13-18-affected-frontend-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2966,
    "cited": 0
  },
  {
    "name": "freeze-batches-4-12-followup-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2964,
    "cited": 0
  },
  {
    "name": "custom-field-green-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 2963,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-acceptance-staged-review-20261204-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2957,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-240-244-aba-diagnostic-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2957,
    "cited": 0
  },
  {
    "name": "commit-group-transform-reorder-240-244-acceptance-only-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2950,
    "cited": 0
  },
  {
    "name": "metadata-history-red-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 2926,
    "cited": 0
  },
  {
    "name": "master-key-force-consume-red.log",
    "kind": "file",
    "files": 1,
    "bytes": 2923,
    "cited": 0
  },
  {
    "name": "freeze-batches-13-18-gate-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2916,
    "cited": 0
  },
  {
    "name": "run-batches-31-36-native-continuation-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2900,
    "cited": 0
  },
  {
    "name": "prepare-search-tag-menu-153-165-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2893,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-frontend-closure-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2892,
    "cited": 0
  },
  {
    "name": "run-batches-4-12-native-affected-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2890,
    "cited": 0
  },
  {
    "name": "encrypted-export-provenance-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2854,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-red-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 2852,
    "cited": 0
  },
  {
    "name": "freeze-batches-43-60-picker-oracle-correction-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2851,
    "cited": 0
  },
  { "name": "official-AppLogEx.cs", "kind": "file", "files": 1, "bytes": 2851, "cited": 0 },
  {
    "name": "prepare-display-font-94-96-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2848,
    "cited": 0
  },
  {
    "name": "run-entry-batch-257-273-unexecuted-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2848,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-unexecuted-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2848,
    "cited": 0
  },
  {
    "name": "update-autotype-hotkeys-verification-docs-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2847,
    "cited": 0
  },
  {
    "name": "freeze-encrypted-export-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2822,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-backend-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 2820,
    "cited": 0
  },
  {
    "name": "run-batches-25-30-native-continuation-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2820,
    "cited": 0
  },
  { "name": "subgroup-preview-v1.svelte", "kind": "file", "files": 1, "bytes": 2817, "cited": 0 },
  {
    "name": "history-purge-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2811,
    "cited": 0
  },
  {
    "name": "history-purge-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2809,
    "cited": 0
  },
  {
    "name": "run-batches-19-24-native-continuation-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2806,
    "cited": 0
  },
  {
    "name": "encrypted-export-88-90-doc-close-20261201-v2",
    "kind": "dir",
    "files": 3,
    "bytes": 2801,
    "cited": 0
  },
  {
    "name": "history-metadata-red-20261128-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 2795,
    "cited": 0
  },
  {
    "name": "run-group-properties-native-selection-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2789,
    "cited": 0
  },
  {
    "name": "group-delete-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2784,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-final-owned-format-20261203-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 2779,
    "cited": 0
  },
  { "name": "local-backup-native-3.log", "kind": "file", "files": 1, "bytes": 2779, "cited": 0 },
  {
    "name": "run-icon-management-183-196-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2776,
    "cited": 0
  },
  {
    "name": "check-window-search-commit-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2774,
    "cited": 0
  },
  {
    "name": "continue-copy-targeted-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 2773,
    "cited": 0
  },
  {
    "name": "prepare-search-tag-menu-153-165-affected-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2772,
    "cited": 0
  },
  {
    "name": "run-icon-management-183-196-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2772,
    "cited": 0
  },
  {
    "name": "run-icon-management-183-196-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2772,
    "cited": 0
  },
  {
    "name": "custom-field-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 2759,
    "cited": 0
  },
  {
    "name": "run-icon-management-183-196-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2748,
    "cited": 0
  },
  {
    "name": "test-batches-13-18-official-menu-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2746,
    "cited": 0
  },
  {
    "name": "prepare-tag-quick-edit-166-182-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2735,
    "cited": 0
  },
  {
    "name": "history-foreground-native-red-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2732,
    "cited": 0
  },
  {
    "name": "prepare-tag-quick-edit-166-182-affected-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2731,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 2730,
    "cited": 0
  },
  {
    "name": "batches-13-18-documentation-edit-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2727,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v2.cs",
    "kind": "file",
    "files": 1,
    "bytes": 2727,
    "cited": 0
  },
  {
    "name": "custom-field-red-native-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 2723,
    "cited": 0
  },
  {
    "name": "group-properties-native-acl-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2721,
    "cited": 0
  },
  {
    "name": "run-group-batch-245-256-unexecuted-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2719,
    "cited": 0
  },
  {
    "name": "run-entry-batch-287-307-native-oracle-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2717,
    "cited": 0
  },
  {
    "name": "prepare-tag-quick-edit-166-182-affected-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2714,
    "cited": 0
  },
  {
    "name": "prepare-tag-quick-edit-166-182-affected-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2714,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 2698,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 2693,
    "cited": 0
  },
  { "name": "file-reload-preview.html", "kind": "file", "files": 1, "bytes": 2693, "cited": 0 },
  {
    "name": "prepare-autotype-hotkeys-preview-generated-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2677,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-tray-paths.log",
    "kind": "file",
    "files": 1,
    "bytes": 2665,
    "cited": 0
  },
  {
    "name": "group-properties-native-acl-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2665,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-page-closure-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2664,
    "cited": 0
  },
  {
    "name": "run-search-menu-regex-139-152-affected-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2662,
    "cited": 0
  },
  {
    "name": "run-autotype-safety-continuation-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 2656,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-red-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 2655,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-page-closure-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2650,
    "cited": 0
  },
  {
    "name": "run-icon-management-183-196-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2648,
    "cited": 0
  },
  {
    "name": "seal-continue-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2646,
    "cited": 0
  },
  {
    "name": "prepare-autotype-matching-preview-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2644,
    "cited": 0
  },
  {
    "name": "prepare-autotype-matching-preview-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2644,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-240-244-remaining-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2641,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-tray-paths.log",
    "kind": "file",
    "files": 1,
    "bytes": 2638,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-tray-paths.log",
    "kind": "file",
    "files": 1,
    "bytes": 2638,
    "cited": 0
  },
  {
    "name": "run-batches-13-18-affected-otp-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2624,
    "cited": 0
  },
  {
    "name": "run-group-batch-context-245-256-affected-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2624,
    "cited": 0
  },
  {
    "name": "run-group-batch-context-245-256-affected-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2622,
    "cited": 0
  },
  {
    "name": "history-mutation-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2621,
    "cited": 0
  },
  {
    "name": "freeze-batches-37-42-verifier-overlay-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2618,
    "cited": 0
  },
  {
    "name": "run-autotype-safety-repair-continuation-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 2615,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-credentials-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2606,
    "cited": 0
  },
  { "name": "file-reload-credentials.log", "kind": "file", "files": 1, "bytes": 2606, "cited": 0 },
  { "name": "kdf-credentials-aligned.log", "kind": "file", "files": 1, "bytes": 2606, "cited": 0 },
  {
    "name": "local-backup-credentials-2.log",
    "kind": "file",
    "files": 1,
    "bytes": 2606,
    "cited": 0
  },
  {
    "name": "local-backup-credentials-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 2606,
    "cited": 0
  },
  {
    "name": "master-key-open-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 2606,
    "cited": 0
  },
  {
    "name": "master-key-time-credentials-fixed.log",
    "kind": "file",
    "files": 1,
    "bytes": 2606,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-credentials-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2606,
    "cited": 0
  },
  {
    "name": "run-entry-batch-308-current-unexecuted-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2605,
    "cited": 0
  },
  { "name": "webdav-status-green-v2.log", "kind": "file", "files": 1, "bytes": 2592, "cited": 0 },
  { "name": "file-reload-evidence.json", "kind": "file", "files": 1, "bytes": 2589, "cited": 0 },
  {
    "name": "pending-test-window-search-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2589,
    "cited": 0
  },
  {
    "name": "run-group-properties-197-209-affected-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2586,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-240-244-repaired-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2581,
    "cited": 0
  },
  {
    "name": "close-encrypted-export-docs-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2579,
    "cited": 0
  },
  {
    "name": "batches-4-12-backend-remaining-20261130-v1-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 2573,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-vault-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 2569,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-vault-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 2568,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-vault-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 2568,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-vault-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 2568,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-vault-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 2568,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-vault-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 2568,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-vault-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 2568,
    "cited": 0
  },
  {
    "name": "run-group-properties-197-209-affected-20261203-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2558,
    "cited": 0
  },
  {
    "name": "run-group-properties-197-209-affected-20261203-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2558,
    "cited": 0
  },
  {
    "name": "run-group-properties-197-209-affected-20261202-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2557,
    "cited": 0
  },
  {
    "name": "run-tag-quick-edit-166-182-affected-20261202-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2557,
    "cited": 0
  },
  {
    "name": "entry-movement-history-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 2552,
    "cited": 0
  },
  {
    "name": "batches-37-42-official-transforms-20261201-v1-receipt.json",
    "kind": "file",
    "files": 1,
    "bytes": 2545,
    "cited": 0
  },
  {
    "name": "run-native-advanced-search-130-138-affected-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2545,
    "cited": 0
  },
  { "name": "prepare-menu-layout-v2.mjs", "kind": "file", "files": 1, "bytes": 2542, "cited": 0 },
  {
    "name": "run-search-menu-regex-139-152-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2540,
    "cited": 0
  },
  {
    "name": "run-search-menu-regex-139-152-affected-20261202-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2540,
    "cited": 0
  },
  {
    "name": "entry-movement-history-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2529,
    "cited": 0
  },
  {
    "name": "update-xml-import-provenance.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2527,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-entry-list-system-lock.log",
    "kind": "file",
    "files": 1,
    "bytes": 2522,
    "cited": 0
  },
  { "name": "webdav-status-red-v1.log", "kind": "file", "files": 1, "bytes": 2521, "cited": 0 },
  { "name": "bitwarden-uri-preview.svelte", "kind": "file", "files": 1, "bytes": 2516, "cited": 0 },
  {
    "name": "run-entry-batch-287-307-unexecuted-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2509,
    "cited": 0
  },
  { "name": "webdav-status-native-v1.log", "kind": "file", "files": 1, "bytes": 2508, "cited": 0 },
  {
    "name": "batches-31-36-native-continuation-20261130-v1-entrylist.log",
    "kind": "file",
    "files": 1,
    "bytes": 2498,
    "cited": 0
  },
  {
    "name": "update-master-meta-provenance.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2498,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-results-20261130-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 2493,
    "cited": 0
  },
  {
    "name": "master-key-tries-adjacent.log",
    "kind": "file",
    "files": 1,
    "bytes": 2493,
    "cited": 0
  },
  {
    "name": "run-batches-4-12-stable-native-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2487,
    "cited": 0
  },
  {
    "name": "count-batches-4-12-frontend-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2479,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceSearch.cs",
    "kind": "file",
    "files": 1,
    "bytes": 2477,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-affected-format-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2476,
    "cited": 0
  },
  { "name": "webdav-status-green-v1.log", "kind": "file", "files": 1, "bytes": 2474, "cited": 0 },
  {
    "name": "run-search-menu-regex-139-152-affected-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2470,
    "cited": 0
  },
  {
    "name": "commit-group-transform-reorder-240-244-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2464,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-idle-exit.log",
    "kind": "file",
    "files": 1,
    "bytes": 2461,
    "cited": 0
  },
  {
    "name": "run-group-properties-197-209-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2455,
    "cited": 0
  },
  { "name": "quick-find-evidence.json", "kind": "file", "files": 1, "bytes": 2454, "cited": 0 },
  { "name": "drop-back-native-full-v2.log", "kind": "file", "files": 1, "bytes": 2451, "cited": 0 },
  {
    "name": "run-group-properties-197-209-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2451,
    "cited": 0
  },
  {
    "name": "run-group-properties-197-209-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2451,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-replay-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2447,
    "cited": 0
  },
  {
    "name": "linked-field-preview-v1.svelte",
    "kind": "file",
    "files": 1,
    "bytes": 2446,
    "cited": 0
  },
  { "name": "generate-expiry-oracle.ps1", "kind": "file", "files": 1, "bytes": 2445, "cited": 0 },
  {
    "name": "prepare-history-foreground-preview-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2440,
    "cited": 0
  },
  { "name": "backup-path-red.log", "kind": "file", "files": 1, "bytes": 2439, "cited": 0 },
  {
    "name": "prepare-entry-menu-preview-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2436,
    "cited": 0
  },
  { "name": "update-group-provenance.mjs", "kind": "file", "files": 1, "bytes": 2426, "cited": 0 },
  { "name": "xml-export-evidence.json", "kind": "file", "files": 1, "bytes": 2416, "cited": 0 },
  {
    "name": "batches-13-18-unified-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 2414,
    "cited": 0
  },
  {
    "name": "local-backup-native-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 2406,
    "cited": 0
  },
  { "name": "update-kdf-provenance.mjs", "kind": "file", "files": 1, "bytes": 2406, "cited": 0 },
  {
    "name": "stage-copy-window-20261128.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2404,
    "cited": 0
  },
  {
    "name": "pending-test-autotype-safety-window-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2400,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 2393,
    "cited": 0
  },
  {
    "name": "entry-movement-history-red-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 2386,
    "cited": 0
  },
  {
    "name": "freeze-display-font-94-96-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2385,
    "cited": 0
  },
  {
    "name": "autotype-matching-check-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2378,
    "cited": 0
  },
  {
    "name": "batches-43-60-gate-repair-application-audit-20261201-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 2377,
    "cited": 0
  },
  {
    "name": "history-foreground-frontend-red-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2371,
    "cited": 0
  },
  {
    "name": "review-deletion-policy-vendor-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2371,
    "cited": 0
  },
  {
    "name": "prepare-entry-menu-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2357,
    "cited": 0
  },
  {
    "name": "run-search-tag-menu-153-165-affected-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2339,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-reviewed-repairs-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2337,
    "cited": 0
  },
  { "name": "master-key-open-preview.html", "kind": "file", "files": 1, "bytes": 2337, "cited": 0 },
  {
    "name": "run-group-autotype-210-230-remaining-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2327,
    "cited": 0
  },
  {
    "name": "run-group-autotype-231-239-remaining-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2327,
    "cited": 0
  },
  {
    "name": "snapshot-advanced-search-103-120-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2317,
    "cited": 0
  },
  {
    "name": "snapshot-advanced-search-103-126-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2317,
    "cited": 0
  },
  {
    "name": "snapshot-advanced-search-103-129-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2317,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-240-244-native-resource-retry-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2314,
    "cited": 0
  },
  {
    "name": "xml-official-resaved-current.kdbx",
    "kind": "file",
    "files": 1,
    "bytes": 2311,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-documentation-gate-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2297,
    "cited": 0
  },
  { "name": "xml-official-resaved-2.kdbx", "kind": "file", "files": 1, "bytes": 2295, "cited": 0 },
  { "name": "xml-official-resaved.kdbx", "kind": "file", "files": 1, "bytes": 2295, "cited": 0 },
  { "name": "local-backup-native-2.log", "kind": "file", "files": 1, "bytes": 2289, "cited": 0 },
  {
    "name": "run-batches-13-18-archive-build-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2284,
    "cited": 0
  },
  {
    "name": "batches-4-12-frontend-count-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2276,
    "cited": 0
  },
  {
    "name": "archive-batches-13-18-preview-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2275,
    "cited": 0
  },
  {
    "name": "freeze-password-reference-91-93-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2270,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AcePasswordGenerator.cs",
    "kind": "file",
    "files": 1,
    "bytes": 2269,
    "cited": 0
  },
  {
    "name": "join-autotype-dispatch-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2267,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 2266,
    "cited": 0
  },
  { "name": "stage-escape-snapshot-v1.mjs", "kind": "file", "files": 1, "bytes": 2239, "cited": 0 },
  { "name": "xml-export-runner.log", "kind": "file", "files": 1, "bytes": 2235, "cited": 0 },
  {
    "name": "run-group-transform-reorder-240-244-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2234,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v2-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 2225,
    "cited": 0
  },
  {
    "name": "run-group-autotype-210-226-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2225,
    "cited": 0
  },
  {
    "name": "run-group-autotype-210-230-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2225,
    "cited": 0
  },
  {
    "name": "run-group-autotype-231-239-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2225,
    "cited": 0
  },
  {
    "name": "update-autotype-matching-docs-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2225,
    "cited": 0
  },
  {
    "name": "run-entry-menu-continuation-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 2221,
    "cited": 0
  },
  {
    "name": "batches-13-18-preview-archive-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2216,
    "cited": 0
  },
  {
    "name": "run-search-tag-menu-153-165-affected-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2214,
    "cited": 0
  },
  {
    "name": "run-group-autotype-210-230-native-affected-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2211,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-legacy-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2205,
    "cited": 0
  },
  {
    "name": "drop-back-native-source-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2201,
    "cited": 0
  },
  {
    "name": "drop-back-native-source-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 2201,
    "cited": 0
  },
  {
    "name": "compare-autotype-safety-green-v2-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2200,
    "cited": 0
  },
  {
    "name": "create-window-search-snapshot-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2197,
    "cited": 0
  },
  { "name": "escape-config-v1.log", "kind": "file", "files": 1, "bytes": 2179, "cited": 0 },
  { "name": "escape-wire-v1.log", "kind": "file", "files": 1, "bytes": 2179, "cited": 0 },
  {
    "name": "prepare-batches-4-12-tests-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2174,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2156,
    "cited": 0
  },
  {
    "name": "group-restore-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2147,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-results-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2129,
    "cited": 0
  },
  {
    "name": "history-metadata-official-20261128-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 2127,
    "cited": 0
  },
  { "name": "backup-path-green.log", "kind": "file", "files": 1, "bytes": 2113, "cited": 0 },
  {
    "name": "history-metadata-frontend-probe-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2111,
    "cited": 0
  },
  { "name": "master-key-open-extra.log", "kind": "file", "files": 1, "bytes": 2104, "cited": 0 },
  {
    "name": "recycle-alignment-green-native-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 2103,
    "cited": 0
  },
  {
    "name": "run-search-menu-regex-139-152-gate-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2087,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-touch-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2076,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-affected-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2075,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-affected-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2070,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceTrayIcon.cs",
    "kind": "file",
    "files": 1,
    "bytes": 2064,
    "cited": 0
  },
  {
    "name": "run-deletion-policy-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 2064,
    "cited": 0
  },
  {
    "name": "custom-field-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2056,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-production-format-provenance-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 2045,
    "cited": 0
  },
  {
    "name": "run-entry-batch-308-current-format-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2044,
    "cited": 0
  },
  {
    "name": "prepare-batches-4-12-preview-retry-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2043,
    "cited": 0
  },
  { "name": "local-backup-native.log", "kind": "file", "files": 1, "bytes": 2034, "cited": 0 },
  {
    "name": "format-batches-43-60-verification-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2031,
    "cited": 0
  },
  {
    "name": "freeze-native-advanced-search-130-138-delivered-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2029,
    "cited": 0
  },
  {
    "name": "history-secret-reactivity-red-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2028,
    "cited": 0
  },
  { "name": "uri-pattern-preview.svelte", "kind": "file", "files": 1, "bytes": 2027, "cited": 0 },
  {
    "name": "history-mutation-red-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 2023,
    "cited": 0
  },
  {
    "name": "batches-13-18-affected-otp-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2022,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-ui-240-244-20261203-v5-repair.json",
    "kind": "file",
    "files": 1,
    "bytes": 2014,
    "cited": 0
  },
  { "name": "webdav-xml-dotnet-v1.ps1", "kind": "file", "files": 1, "bytes": 2013, "cited": 0 },
  {
    "name": "deletion-policy-green-native-resume-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 2012,
    "cited": 0
  },
  {
    "name": "update-group-delete-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2011,
    "cited": 0
  },
  {
    "name": "run-group-autotype-231-239-frontend-affected-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2009,
    "cited": 0
  },
  {
    "name": "run-batches-19-24-affected-frontend-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2008,
    "cited": 0
  },
  {
    "name": "run-autotype-domain-native-diagnostic-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 2002,
    "cited": 0
  },
  {
    "name": "run-entry-batch-287-307-final-affected-format-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 2001,
    "cited": 0
  },
  { "name": "linked-fields-native-v2.log", "kind": "file", "files": 1, "bytes": 1999, "cited": 0 },
  { "name": "linked-fields-native-v3.log", "kind": "file", "files": 1, "bytes": 1999, "cited": 0 },
  { "name": "linked-fields-native-v4.log", "kind": "file", "files": 1, "bytes": 1999, "cited": 0 },
  {
    "name": "repair-autotype-matching-seal-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1996,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1991,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1991,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1991,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1991,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1991,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v1-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1991,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1991,
    "cited": 0
  },
  {
    "name": "run-group-autotype-210-230-affected-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1990,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-replay-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1986,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-replay-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1986,
    "cited": 0
  },
  {
    "name": "batches-4-12-preparation-receipt-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 1983,
    "cited": 0
  },
  {
    "name": "correct-autotype-matching-docs-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1980,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-preflight-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1978,
    "cited": 0
  },
  { "name": "quick-find-preview.svelte", "kind": "file", "files": 1, "bytes": 1975, "cited": 0 },
  {
    "name": "batches-37-42-native-continuation-20261201-v2-transforms.log",
    "kind": "file",
    "files": 1,
    "bytes": 1970,
    "cited": 0
  },
  {
    "name": "receipt-autotype-matching-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1966,
    "cited": 0
  },
  {
    "name": "reuse-batches-25-30-build-artifacts-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1963,
    "cited": 0
  },
  {
    "name": "stage-autotype-matching-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1962,
    "cited": 0
  },
  {
    "name": "batch-history-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1958,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 1956,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 1956,
    "cited": 0
  },
  {
    "name": "batches-13-18-official-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1950,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1950,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-legacy-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1950,
    "cited": 0
  },
  {
    "name": "run-group-batch-native-245-256-affected-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1948,
    "cited": 0
  },
  {
    "name": "run-window-search-continuation-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1945,
    "cited": 0
  },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1941,
    "cited": 0
  },
  {
    "name": "batches-37-42-verification-format-receipt-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1936,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-autotype-values-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 1935,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v4-test-autotype-values-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 1935,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-autotype-values-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 1935,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-autotype-values-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 1935,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v3-test-autotype-values-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 1935,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-autotype-values-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 1935,
    "cited": 0
  },
  {
    "name": "batch-history-official-methods-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 1932,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-build-240-mapping-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1926,
    "cited": 0
  },
  {
    "name": "run-entry-batch-274-286-maintenance-affected-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1926,
    "cited": 0
  },
  { "name": "logging-preview.html", "kind": "file", "files": 1, "bytes": 1922, "cited": 0 },
  { "name": "linked-fields-native-v5.log", "kind": "file", "files": 1, "bytes": 1915, "cited": 0 },
  { "name": "webdav-xml-red-v1.log", "kind": "file", "files": 1, "bytes": 1905, "cited": 0 },
  {
    "name": "audit-batches-43-60-repair-release-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1901,
    "cited": 0
  },
  {
    "name": "group-properties-dependency-copy-failure-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1896,
    "cited": 0
  },
  {
    "name": "commit-entry-movement-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1889,
    "cited": 0
  },
  {
    "name": "bitwarden-native-evidence-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1887,
    "cited": 0
  },
  {
    "name": "commit-history-mutation-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1881,
    "cited": 0
  },
  {
    "name": "commit-full-editor-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1880,
    "cited": 0
  },
  {
    "name": "commit-entry-delete-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1878,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-entrylist.log",
    "kind": "file",
    "files": 1,
    "bytes": 1877,
    "cited": 0
  },
  {
    "name": "history-properties-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 1876,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v2-build.log",
    "kind": "file",
    "files": 1,
    "bytes": 1874,
    "cited": 0
  },
  {
    "name": "commit-history-purge-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1873,
    "cited": 0
  },
  {
    "name": "freeze-recent-text-source-97-102-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1873,
    "cited": 0
  },
  {
    "name": "merge-undated-red-20261128-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1872,
    "cited": 0
  },
  {
    "name": "run-autotype-safety-lint-continuation-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1871,
    "cited": 0
  },
  {
    "name": "batch-history-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1868,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-services-worker-retirement-red-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1868,
    "cited": 0
  },
  { "name": "escape-green-v2.log", "kind": "file", "files": 1, "bytes": 1863, "cited": 0 },
  { "name": "escape-green-v3.log", "kind": "file", "files": 1, "bytes": 1862, "cited": 0 },
  {
    "name": "full-editor-history-green-verify-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1861,
    "cited": 0
  },
  {
    "name": "autotype-safety-repair-source-comparison-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1860,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-window-search.log",
    "kind": "file",
    "files": 1,
    "bytes": 1860,
    "cited": 0
  },
  {
    "name": "create-full-editor-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1859,
    "cited": 0
  },
  { "name": "keyfile-search-native.log", "kind": "file", "files": 1, "bytes": 1859, "cited": 0 },
  {
    "name": "run-group-autotype-231-239-replay-affected-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1856,
    "cited": 0
  },
  {
    "name": "create-recycle-alignment-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1854,
    "cited": 0
  },
  {
    "name": "repair-batches-19-24-boxed-state-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1854,
    "cited": 0
  },
  {
    "name": "run-group-properties-final-format-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1850,
    "cited": 0
  },
  {
    "name": "receipt-deletion-policy-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1849,
    "cited": 0
  },
  {
    "name": "run-window-search-native-remaining-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1845,
    "cited": 0
  },
  { "name": "xml-export-native.log", "kind": "file", "files": 1, "bytes": 1843, "cited": 0 },
  {
    "name": "batches-4-12-gate-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1841,
    "cited": 0
  },
  {
    "name": "update-empty-bin-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1837,
    "cited": 0
  },
  {
    "name": "stage-autotype-hotkeys-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1835,
    "cited": 0
  },
  {
    "name": "run-batches-4-12-quick-find-affected-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1833,
    "cited": 0
  },
  { "name": "xml-native-source-2.kdbx", "kind": "file", "files": 1, "bytes": 1825, "cited": 0 },
  {
    "name": "create-attachment-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1817,
    "cited": 0
  },
  {
    "name": "run-entry-duplication-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1817,
    "cited": 0
  },
  {
    "name": "create-entry-movement-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1816,
    "cited": 0
  },
  {
    "name": "run-autotype-hotkeys-continuation-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1815,
    "cited": 0
  },
  {
    "name": "run-batches-37-42-frontend-continuation-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1815,
    "cited": 0
  },
  {
    "name": "run-batches-43-60-frontend-explicit-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1815,
    "cited": 0
  },
  {
    "name": "create-group-delete-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1812,
    "cited": 0
  },
  { "name": "continue-probes-v1", "kind": "dir", "files": 2, "bytes": 1811, "cited": 0 },
  {
    "name": "create-history-mutation-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1810,
    "cited": 0
  },
  {
    "name": "create-group-restore-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1809,
    "cited": 0
  },
  {
    "name": "create-recycle-restore-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1809,
    "cited": 0
  },
  {
    "name": "format-password-reference-91-93-preparation-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1809,
    "cited": 0
  },
  {
    "name": "format-password-reference-91-93-preparation-20261201-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1809,
    "cited": 0
  },
  {
    "name": "correct-search-menu-regex-139-152-closure-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1808,
    "cited": 0
  },
  {
    "name": "create-batch-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1807,
    "cited": 0
  },
  {
    "name": "create-empty-bin-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1807,
    "cited": 0
  },
  {
    "name": "create-history-purge-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1807,
    "cited": 0
  },
  {
    "name": "create-entry-delete-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1806,
    "cited": 0
  },
  {
    "name": "run-batches-4-12-frontend-affected-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1804,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-freeze-preflight-red-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1796,
    "cited": 0
  },
  {
    "name": "repair-batch-official-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1790,
    "cited": 0
  },
  {
    "name": "run-entry-batch-287-307-native-affected-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1789,
    "cited": 0
  },
  {
    "name": "run-entry-batch-287-307-native-affected-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1789,
    "cited": 0
  },
  {
    "name": "close-encrypted-export-docs-20261201-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1784,
    "cited": 0
  },
  {
    "name": "commit-attachment-edit-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1769,
    "cited": 0
  },
  {
    "name": "create-metadata-history-red-snapshot-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1767,
    "cited": 0
  },
  {
    "name": "create-metadata-history-red-snapshot-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1765,
    "cited": 0
  },
  { "name": "group-security-20261128.mjs", "kind": "file", "files": 1, "bytes": 1764, "cited": 0 },
  {
    "name": "custom-field-green-service-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1763,
    "cited": 0
  },
  {
    "name": "commit-custom-field-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1762,
    "cited": 0
  },
  {
    "name": "create-autotype-hotkeys-commit-receipt-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1759,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v3-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 1758,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v4-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 1758,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 1758,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 1758,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v3-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 1758,
    "cited": 0
  },
  { "name": "escape-green-v1.log", "kind": "file", "files": 1, "bytes": 1756, "cited": 0 },
  {
    "name": "group-batch-245-256-context-local-seal-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1754,
    "cited": 0
  },
  {
    "name": "run-autotype-matching-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1748,
    "cited": 0
  },
  { "name": "xml-native-source.kdbx", "kind": "file", "files": 1, "bytes": 1745, "cited": 0 },
  {
    "name": "commit-batch-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1743,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 1741,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-closure-20261204-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1737,
    "cited": 0
  },
  {
    "name": "preserve-xml-import-patch.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1734,
    "cited": 0
  },
  { "name": "finalize-escape-docs-v1.mjs", "kind": "file", "files": 1, "bytes": 1730, "cited": 0 },
  { "name": "local-backup-preview.html", "kind": "file", "files": 1, "bytes": 1724, "cited": 0 },
  {
    "name": "receipt-entry-menu-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1720,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-clipboard-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1707,
    "cited": 0
  },
  { "name": "file-reload-native-2.log", "kind": "file", "files": 1, "bytes": 1707, "cited": 0 },
  {
    "name": "create-autotype-safety-snapshot-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1705,
    "cited": 0
  },
  {
    "name": "create-deletion-policy-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1699,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1698,
    "cited": 0
  },
  {
    "name": "create-entry-menu-snapshot-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1698,
    "cited": 0
  },
  {
    "name": "create-custom-field-red-snapshot-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1697,
    "cited": 0
  },
  {
    "name": "autotype-safety-native-domain-isolated-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1696,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1696,
    "cited": 0
  },
  {
    "name": "run-group-properties-final-format-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1695,
    "cited": 0
  },
  {
    "name": "window-search-green-v2-window-startup-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1695,
    "cited": 0
  },
  { "name": "subgroup-official-v1.cs", "kind": "file", "files": 1, "bytes": 1688, "cited": 0 },
  {
    "name": "run-entry-batch-308-current-gate-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1687,
    "cited": 0
  },
  {
    "name": "run-full-editor-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1687,
    "cited": 0
  },
  {
    "name": "record-autotype-safety-commit-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1685,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-idle-exit.log",
    "kind": "file",
    "files": 1,
    "bytes": 1679,
    "cited": 0
  },
  {
    "name": "update-continue-docs-20261128.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1674,
    "cited": 0
  },
  {
    "name": "window-search-green-v3-window-startup-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1674,
    "cited": 0
  },
  {
    "name": "master-key-force-consume-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 1673,
    "cited": 0
  },
  {
    "name": "update-group-restore-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1673,
    "cited": 0
  },
  { "name": "tls125-build-fixtures.mjs", "kind": "file", "files": 1, "bytes": 1671, "cited": 0 },
  {
    "name": "run-autotype-matching-final-native-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1668,
    "cited": 0
  },
  {
    "name": "file-reload-inline-preview.svelte",
    "kind": "file",
    "files": 1,
    "bytes": 1667,
    "cited": 0
  },
  {
    "name": "create-history-secret-reactivity-red-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1659,
    "cited": 0
  },
  {
    "name": "history-foreground-frontend-green-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1658,
    "cited": 0
  },
  {
    "name": "record-autotype-matching-results-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1657,
    "cited": 0
  },
  {
    "name": "run-group-batch-dependency-245-256-affected-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1652,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-window-search.log",
    "kind": "file",
    "files": 1,
    "bytes": 1651,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-window-search.log",
    "kind": "file",
    "files": 1,
    "bytes": 1651,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-window-search.log",
    "kind": "file",
    "files": 1,
    "bytes": 1651,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-window-search.log",
    "kind": "file",
    "files": 1,
    "bytes": 1651,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-window-search.log",
    "kind": "file",
    "files": 1,
    "bytes": 1651,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-window-search.log",
    "kind": "file",
    "files": 1,
    "bytes": 1651,
    "cited": 0
  },
  { "name": "keyfile-search-preview.html", "kind": "file", "files": 1, "bytes": 1648, "cited": 0 },
  {
    "name": "history-creation-green-20261128-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1644,
    "cited": 0
  },
  {
    "name": "run-recycle-restore-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1644,
    "cited": 0
  },
  {
    "name": "deletion-policy-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1636,
    "cited": 0
  },
  { "name": "file-reload-preview.svelte", "kind": "file", "files": 1, "bytes": 1633, "cited": 0 },
  {
    "name": "run-attachment-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1632,
    "cited": 0
  },
  {
    "name": "run-autotype-hotkeys-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1632,
    "cited": 0
  },
  {
    "name": "run-entry-movement-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1629,
    "cited": 0
  },
  {
    "name": "create-entry-duplication-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1626,
    "cited": 0
  },
  {
    "name": "audit-batches-43-60-legacy-release-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1624,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-clippy-20261129-v5.log",
    "kind": "file",
    "files": 1,
    "bytes": 1624,
    "cited": 0
  },
  {
    "name": "master-key-open-controllers.log",
    "kind": "file",
    "files": 1,
    "bytes": 1624,
    "cited": 0
  },
  {
    "name": "batches-13-18-official-menu-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 1616,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-window-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1614,
    "cited": 0
  },
  {
    "name": "run-history-mutation-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1611,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v3-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1609,
    "cited": 0
  },
  {
    "name": "run-group-delete-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1605,
    "cited": 0
  },
  {
    "name": "run-group-restore-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1604,
    "cited": 0
  },
  {
    "name": "run-batch-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1602,
    "cited": 0
  },
  {
    "name": "run-history-purge-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1602,
    "cited": 0
  },
  {
    "name": "run-entry-batch-257-273-affected-native-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1601,
    "cited": 0
  },
  {
    "name": "run-entry-delete-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1599,
    "cited": 0
  },
  {
    "name": "run-group-batch-ui-245-256-20261203-v10-ack.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1597,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1596,
    "cited": 0
  },
  {
    "name": "run-empty-bin-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1594,
    "cited": 0
  },
  {
    "name": "run-window-search-clippy-repair-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1594,
    "cited": 0
  },
  {
    "name": "run-window-search-clippy-repair-20261130-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1594,
    "cited": 0
  },
  {
    "name": "create-autotype-matching-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1589,
    "cited": 0
  },
  {
    "name": "create-autotype-hotkeys-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1588,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v4-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1587,
    "cited": 0
  },
  {
    "name": "prepare-encrypted-export-ui-20261201-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1578,
    "cited": 0
  },
  {
    "name": "history-foreground-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 1576,
    "cited": 0
  },
  { "name": "kdf-upgrade-preview.html", "kind": "file", "files": 1, "bytes": 1573, "cited": 0 },
  {
    "name": "record-history-secret-commit-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1570,
    "cited": 0
  },
  {
    "name": "update-recycle-restore-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1570,
    "cited": 0
  },
  {
    "name": "run-entry-batch-257-273-affected-frontend-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1568,
    "cited": 0
  },
  {
    "name": "run-group-batch-ui-245-256-20261203-v8.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1564,
    "cited": 0
  },
  {
    "name": "group-times-red-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1558,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1553,
    "cited": 0
  },
  {
    "name": "run-group-autotype-210-230-rust-unexecuted-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1549,
    "cited": 0
  },
  {
    "name": "history-metadata-red-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1548,
    "cited": 0
  },
  {
    "name": "group-autotype-210-230-acceptance-preparation-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1547,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-autotype-values-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 1546,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1546,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 1545,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 1541,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1537,
    "cited": 0
  },
  {
    "name": "check-group-autotype-231-239-production-format-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1527,
    "cited": 0
  },
  {
    "name": "resume-entry-duplication-verify-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1527,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-red-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1526,
    "cited": 0
  },
  {
    "name": "run-group-autotype-231-239-literal-format-affected-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1526,
    "cited": 0
  },
  {
    "name": "file-reload-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1523,
    "cited": 0
  },
  {
    "name": "local-backup-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1523,
    "cited": 0
  },
  {
    "name": "quick-find-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1523,
    "cited": 0
  },
  {
    "name": "xml-export-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1523,
    "cited": 0
  },
  {
    "name": "run-entry-batch-official-257-273-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-entry-batch-official-274-286-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-entry-batch-official-274-286-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-entry-batch-official-287-307-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-group-batch-official-245-256-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-group-batch-official-245-256-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-group-batch-official-245-256-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-group-batch-official-245-256-20261203-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-group-batch-official-245-256-20261203-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1514,
    "cited": 0
  },
  {
    "name": "run-group-batch-official-245-256-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1513,
    "cited": 0
  },
  {
    "name": "run-recycle-alignment-check-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1513,
    "cited": 0
  },
  {
    "name": "resume-recycle-alignment-native-gate-20261129-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1510,
    "cited": 0
  },
  {
    "name": "create-history-attachment-diff-final-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1505,
    "cited": 0
  },
  {
    "name": "run-group-batch-ui-245-256-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1503,
    "cited": 0
  },
  {
    "name": "run-group-batch-ui-245-256-20261203-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1503,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 1500,
    "cited": 0
  },
  {
    "name": "create-history-properties-second-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1499,
    "cited": 0
  },
  {
    "name": "entry-delete-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1499,
    "cited": 0
  },
  {
    "name": "create-history-properties-final-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1497,
    "cited": 0
  },
  {
    "name": "create-history-properties-first-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1497,
    "cited": 0
  },
  { "name": "logging-installed-format.log", "kind": "file", "files": 1, "bytes": 1497, "cited": 0 },
  {
    "name": "autotype-safety-green-v2-uri-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1496,
    "cited": 0
  },
  { "name": "webdav-xml-clippy-v1.log", "kind": "file", "files": 1, "bytes": 1496, "cited": 0 },
  {
    "name": "create-custom-field-final-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1495,
    "cited": 0
  },
  {
    "name": "create-custom-field-green-snapshot-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1495,
    "cited": 0
  },
  {
    "name": "create-history-foreground-final-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1495,
    "cited": 0
  },
  {
    "name": "create-history-foreground-green-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1495,
    "cited": 0
  },
  {
    "name": "create-history-foreground-green-snapshot-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1495,
    "cited": 0
  },
  {
    "name": "create-custom-field-green-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1493,
    "cited": 0
  },
  {
    "name": "create-metadata-history-final-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1493,
    "cited": 0
  },
  {
    "name": "create-metadata-history-final-snapshot-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1493,
    "cited": 0
  },
  {
    "name": "create-metadata-history-green-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1493,
    "cited": 0
  },
  {
    "name": "create-autotype-wire-final-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1491,
    "cited": 0
  },
  {
    "name": "create-autotype-wire-green-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1491,
    "cited": 0
  },
  {
    "name": "create-history-foreground-red-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1491,
    "cited": 0
  },
  {
    "name": "create-history-metadata-final-snapshot-20261128-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1491,
    "cited": 0
  },
  {
    "name": "run-entry-batch-257-273-unexecuted-native-acl-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1490,
    "cited": 0
  },
  {
    "name": "create-custom-field-red-snapshot-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1489,
    "cited": 0
  },
  {
    "name": "create-history-metadata-final-snapshot-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1489,
    "cited": 0
  },
  {
    "name": "create-metadata-history-red-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1489,
    "cited": 0
  },
  {
    "name": "create-autotype-wire-red-snapshot-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1487,
    "cited": 0
  },
  {
    "name": "create-autotype-wire-red-snapshot-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1487,
    "cited": 0
  },
  {
    "name": "create-autotype-wire-red-snapshot-20261129-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1487,
    "cited": 0
  },
  {
    "name": "create-custom-field-red-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1487,
    "cited": 0
  },
  {
    "name": "create-history-secret-final-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1487,
    "cited": 0
  },
  {
    "name": "create-history-secret-final-snapshot-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1487,
    "cited": 0
  },
  {
    "name": "create-history-secret-green-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1487,
    "cited": 0
  },
  {
    "name": "create-history-secret-green-snapshot-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1487,
    "cited": 0
  },
  {
    "name": "entry-movement-history-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1486,
    "cited": 0
  },
  {
    "name": "create-autotype-wire-red-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1485,
    "cited": 0
  },
  {
    "name": "create-history-secret-red-snapshot-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1483,
    "cited": 0
  },
  { "name": "check-light-theme.mjs", "kind": "file", "files": 1, "bytes": 1481, "cited": 0 },
  {
    "name": "run-group-batch-ui-245-256-20261203-v9.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1477,
    "cited": 0
  },
  {
    "name": "window-search-native-remaining-clippy-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1476,
    "cited": 0
  },
  {
    "name": "run-group-batch-ui-245-256-20261203-v7.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1467,
    "cited": 0
  },
  { "name": "kdf-open-native.log", "kind": "file", "files": 1, "bytes": 1465, "cited": 0 },
  {
    "name": "run-group-batch-ui-245-256-20261203-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1462,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v3-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 1457,
    "cited": 0
  },
  {
    "name": "backup-path-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1456,
    "cited": 0
  },
  {
    "name": "keyfile-search-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1456,
    "cited": 0
  },
  {
    "name": "logging-installed-format-2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1456,
    "cited": 0
  },
  {
    "name": "master-key-open-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1456,
    "cited": 0
  },
  {
    "name": "update-keepass-gap-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1455,
    "cited": 0
  },
  {
    "name": "extend-batches-4-12-save-directory-oracle-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1453,
    "cited": 0
  },
  {
    "name": "metadata-history-green-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1452,
    "cited": 0
  },
  {
    "name": "run-group-batch-ui-245-256-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1450,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-240-244-official-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1448,
    "cited": 0
  },
  {
    "name": "record-history-foreground-commit-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1442,
    "cited": 0
  },
  {
    "name": "resume-deletion-policy-native-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1438,
    "cited": 0
  },
  {
    "name": "recycle-alignment-matrix-diagnostic-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1436,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-official-20261129-v1.cs",
    "kind": "file",
    "files": 1,
    "bytes": 1435,
    "cited": 0
  },
  {
    "name": "run-group-autotype-231-239-official-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1430,
    "cited": 0
  },
  {
    "name": "run-group-batch-ui-245-256-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1429,
    "cited": 0
  },
  {
    "name": "prepare-batches-4-12-preview-retry-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1419,
    "cited": 0
  },
  {
    "name": "history-creation-green-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1414,
    "cited": 0
  },
  {
    "name": "group-times-green-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1408,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-entry-focus-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1401,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-focus-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1401,
    "cited": 0
  },
  {
    "name": "receipt-history-properties-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1401,
    "cited": 0
  },
  {
    "name": "batch-history-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1399,
    "cited": 0
  },
  {
    "name": "create-history-metadata-probe-snapshot-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1399,
    "cited": 0
  },
  {
    "name": "master-key-expiry-native-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 1397,
    "cited": 0
  },
  {
    "name": "receipt-metadata-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1397,
    "cited": 0
  },
  {
    "name": "run-entry-batch-287-307-final-format-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1396,
    "cited": 0
  },
  { "name": "master-key-open-native.log", "kind": "file", "files": 1, "bytes": 1395, "cited": 0 },
  {
    "name": "recycle-restore-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1394,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1394,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1392,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1392,
    "cited": 0
  },
  {
    "name": "receipt-autotype-wire-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1391,
    "cited": 0
  },
  {
    "name": "master-key-tries-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1389,
    "cited": 0
  },
  {
    "name": "create-history-creation-snapshot-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1387,
    "cited": 0
  },
  {
    "name": "run-autotype-safety-final-format-20261130-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1384,
    "cited": 0
  },
  {
    "name": "create-merge-undated-snapshot-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1381,
    "cited": 0
  },
  {
    "name": "history-mutation-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1379,
    "cited": 0
  },
  {
    "name": "batch-history-official-methods-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1378,
    "cited": 0
  },
  {
    "name": "create-group-times-snapshot-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1377,
    "cited": 0
  },
  {
    "name": "create-group-times-snapshot-20261128-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1377,
    "cited": 0
  },
  {
    "name": "create-merge-times-snapshot-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1377,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-final-docs-pre-format-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1372,
    "cited": 0
  },
  {
    "name": "run-autotype-matching-final-frontend-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1368,
    "cited": 0
  },
  { "name": "escape-preview-v2.html", "kind": "file", "files": 1, "bytes": 1360, "cited": 0 },
  {
    "name": "history-attachment-diff-green-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1360,
    "cited": 0
  },
  {
    "name": "format-group-transform-reorder-240-244-20261203-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1359,
    "cited": 0
  },
  { "name": "logging-native.log", "kind": "file", "files": 1, "bytes": 1352, "cited": 0 },
  { "name": "close-installed-format.log", "kind": "file", "files": 1, "bytes": 1344, "cited": 0 },
  {
    "name": "kdf-open-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1344,
    "cited": 0
  },
  {
    "name": "master-key-expiry-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1344,
    "cited": 0
  },
  {
    "name": "master-key-force-consume-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1344,
    "cited": 0
  },
  {
    "name": "master-key-force-once-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1344,
    "cited": 0
  },
  {
    "name": "master-key-time-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1344,
    "cited": 0
  },
  {
    "name": "master-key-tries-installed-format-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 1344,
    "cited": 0
  },
  {
    "name": "password-repeat-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1344,
    "cited": 0
  },
  { "name": "tls125-installed-format.log", "kind": "file", "files": 1, "bytes": 1344, "cited": 0 },
  {
    "name": "weak-kdf-installed-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 1344,
    "cited": 0
  },
  {
    "name": "master-key-open-lifecycle.log",
    "kind": "file",
    "files": 1,
    "bytes": 1342,
    "cited": 0
  },
  {
    "name": "stage-security-sections-20261128.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1337,
    "cited": 0
  },
  {
    "name": "batches-4-12-save-directory-oracle-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 1336,
    "cited": 0
  },
  {
    "name": "history-mutation-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1333,
    "cited": 0
  },
  {
    "name": "repair-autotype-matching-seal-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1333,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-publication-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1330,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1329,
    "cited": 0
  },
  {
    "name": "update-full-editor-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1327,
    "cited": 0
  },
  {
    "name": "batches-13-18-affected-frontend-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 1326,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-run-20261130-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 1326,
    "cited": 0
  },
  {
    "name": "empty-bin-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1325,
    "cited": 0
  },
  {
    "name": "run-entry-batch-287-307-page-affected-20261204-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1324,
    "cited": 0
  },
  { "name": "logging-native-2.log", "kind": "file", "files": 1, "bytes": 1317, "cited": 0 },
  {
    "name": "next-editor-history-review-20261129-v1.md",
    "kind": "file",
    "files": 1,
    "bytes": 1317,
    "cited": 0
  },
  { "name": "escape-config-v2.log", "kind": "file", "files": 1, "bytes": 1315, "cited": 0 },
  {
    "name": "merge-times-green-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1311,
    "cited": 0
  },
  {
    "name": "update-autotype-test-options-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1309,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-safety-window-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1307,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v3-safety-window-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1307,
    "cited": 0
  },
  { "name": "subgroup-debug-v2.mjs", "kind": "file", "files": 1, "bytes": 1307, "cited": 0 },
  {
    "name": "history-metadata-green-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1306,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-frontend-affected-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1304,
    "cited": 0
  },
  {
    "name": "run-icon-management-format-final-docs-183-196-20261202-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1300,
    "cited": 0
  },
  {
    "name": "finalize-attachment-edit-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1299,
    "cited": 0
  },
  {
    "name": "run-icon-management-format-final-docs-183-196-20261202-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1299,
    "cited": 0
  },
  {
    "name": "autotype-wire-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1293,
    "cited": 0
  },
  {
    "name": "master-key-tries-preview.html",
    "kind": "file",
    "files": 1,
    "bytes": 1285,
    "cited": 0
  },
  {
    "name": "group-delete-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1283,
    "cited": 0
  },
  { "name": "local-backup-credentials.log", "kind": "file", "files": 1, "bytes": 1277, "cited": 0 },
  {
    "name": "prepare-batches-13-18-continuation-freezer-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1273,
    "cited": 0
  },
  { "name": "xml-export-native-4.log", "kind": "file", "files": 1, "bytes": 1273, "cited": 0 },
  {
    "name": "history-secret-final-targeted-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1269,
    "cited": 0
  },
  {
    "name": "group-restore-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1268,
    "cited": 0
  },
  {
    "name": "auto-reload-config-AceNative.cs",
    "kind": "file",
    "files": 1,
    "bytes": 1267,
    "cited": 0
  },
  {
    "name": "history-secret-green-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1267,
    "cited": 0
  },
  { "name": "master-key-expiry-oracle.log", "kind": "file", "files": 1, "bytes": 1266, "cited": 0 },
  { "name": "escape-verify-v1.ps1", "kind": "file", "files": 1, "bytes": 1258, "cited": 0 },
  { "name": "escape-verify-v2.ps1", "kind": "file", "files": 1, "bytes": 1258, "cited": 0 },
  { "name": "escape-verify-v3.ps1", "kind": "file", "files": 1, "bytes": 1258, "cited": 0 },
  { "name": "ivory-contrast.json", "kind": "file", "files": 1, "bytes": 1247, "cited": 0 },
  {
    "name": "complete-deletion-policy-frontend-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1241,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-run-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1240,
    "cited": 0
  },
  { "name": "escape-snapshot-full-v2.log", "kind": "file", "files": 1, "bytes": 1236, "cited": 0 },
  {
    "name": "auto-reload-config-AceLogging.cs",
    "kind": "file",
    "files": 1,
    "bytes": 1233,
    "cited": 0
  },
  { "name": "official-AceLogging.cs", "kind": "file", "files": 1, "bytes": 1233, "cited": 0 },
  { "name": "kdf-warning-preview.html", "kind": "file", "files": 1, "bytes": 1232, "cited": 0 },
  {
    "name": "entry-duplication-check-vendor-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1228,
    "cited": 0
  },
  {
    "name": "finalize-custom-field-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1224,
    "cited": 0
  },
  {
    "name": "run-autotype-hotkeys-remaining-20261129-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1224,
    "cited": 0
  },
  {
    "name": "run-entry-batch-287-307-page-affected-20261204-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1224,
    "cited": 0
  },
  { "name": "locked-format-check.mjs", "kind": "file", "files": 1, "bytes": 1220, "cited": 0 },
  {
    "name": "auto-reload-config-AceToolBar.cs",
    "kind": "file",
    "files": 1,
    "bytes": 1219,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 1219,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 1215,
    "cited": 0
  },
  {
    "name": "batches-19-24-boxed-state-edit-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1214,
    "cited": 0
  },
  {
    "name": "custom-field-red-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1213,
    "cited": 0
  },
  {
    "name": "receipt-recycle-alignment-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1203,
    "cited": 0
  },
  {
    "name": "run-autotype-matching-continuation-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1203,
    "cited": 0
  },
  {
    "name": "history-foreground-browser-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1200,
    "cited": 0
  },
  {
    "name": "receipt-recycle-restore-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1197,
    "cited": 0
  },
  {
    "name": "receipt-group-restore-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1195,
    "cited": 0
  },
  {
    "name": "history-metadata-browser-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1194,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-green-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1194,
    "cited": 0
  },
  {
    "name": "receipt-group-delete-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1193,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-frontend-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1191,
    "cited": 0
  },
  {
    "name": "inspect-batches-25-30-seal-inputs-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1189,
    "cited": 0
  },
  {
    "name": "receipt-empty-bin-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1187,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1186,
    "cited": 0
  },
  {
    "name": "local-backup-clippy-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 1177,
    "cited": 0
  },
  { "name": "subgroup-preview-v1.html", "kind": "file", "files": 1, "bytes": 1174, "cited": 0 },
  {
    "name": "batches-19-24-unified-20261130-v3-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1172,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-red-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1172,
    "cited": 0
  },
  { "name": "linked-field-preview-v1.html", "kind": "file", "files": 1, "bytes": 1172, "cited": 0 },
  { "name": "bitwarden-uri-preview.html", "kind": "file", "files": 1, "bytes": 1171, "cited": 0 },
  {
    "name": "master-key-expiry-framework-green.log",
    "kind": "file",
    "files": 1,
    "bytes": 1170,
    "cited": 0
  },
  {
    "name": "merge-undated-red-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1169,
    "cited": 0
  },
  { "name": "escape-preview-v1.html", "kind": "file", "files": 1, "bytes": 1168, "cited": 0 },
  { "name": "quick-find-preview.html", "kind": "file", "files": 1, "bytes": 1168, "cited": 0 },
  { "name": "uri-pattern-preview.html", "kind": "file", "files": 1, "bytes": 1167, "cited": 0 },
  {
    "name": "resume-recycle-alignment-native-gate-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1164,
    "cited": 0
  },
  {
    "name": "kdf-native-controls-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 1163,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v3-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1161,
    "cited": 0
  },
  {
    "name": "merge-undated-green-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1159,
    "cited": 0
  },
  {
    "name": "entry-movement-history-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1154,
    "cited": 0
  },
  {
    "name": "receipt-entry-duplication-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1154,
    "cited": 0
  },
  {
    "name": "run-autotype-hotkeys-final-oracle-20261129-v4.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1150,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1147,
    "cited": 0
  },
  { "name": "subgroup-debug-v3.mjs", "kind": "file", "files": 1, "bytes": 1139, "cited": 0 },
  {
    "name": "batches-31-36-verification-format-receipt-20261130-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 1135,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1135,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-clippy-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1126,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1121,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-native-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 1121,
    "cited": 0
  },
  { "name": "quick-find-frontend.log", "kind": "file", "files": 1, "bytes": 1119, "cited": 0 },
  {
    "name": "run-entry-duplication-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1119,
    "cited": 0
  },
  {
    "name": "run-recycle-alignment-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1119,
    "cited": 0
  },
  {
    "name": "run-recycle-alignment-official-20261129-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1119,
    "cited": 0
  },
  {
    "name": "run-recycle-alignment-official-20261129-v3.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1119,
    "cited": 0
  },
  {
    "name": "run-deletion-policy-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1117,
    "cited": 0
  },
  {
    "name": "run-entry-movement-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1116,
    "cited": 0
  },
  {
    "name": "run-group-delete-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1114,
    "cited": 0
  },
  {
    "name": "run-group-delete-official-20261129-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1114,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-affected-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1113,
    "cited": 0
  },
  {
    "name": "run-full-editor-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1113,
    "cited": 0
  },
  {
    "name": "run-full-editor-official-20261129-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1113,
    "cited": 0
  },
  {
    "name": "run-recycle-restore-official-20261129-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1113,
    "cited": 0
  },
  {
    "name": "run-group-restore-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1111,
    "cited": 0
  },
  {
    "name": "run-recycle-restore-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1111,
    "cited": 0
  },
  {
    "name": "run-history-mutation-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1110,
    "cited": 0
  },
  { "name": "escape-domain-retry-v1.log", "kind": "file", "files": 1, "bytes": 1109, "cited": 0 },
  {
    "name": "run-empty-bin-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1109,
    "cited": 0
  },
  {
    "name": "history-purge-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1108,
    "cited": 0
  },
  {
    "name": "run-history-purge-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1107,
    "cited": 0
  },
  {
    "name": "run-history-purge-official-20261129-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1107,
    "cited": 0
  },
  {
    "name": "run-entry-delete-official-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 1106,
    "cited": 0
  },
  {
    "name": "batches-19-24-affected-frontend-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1105,
    "cited": 0
  },
  {
    "name": "group-delete-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1103,
    "cited": 0
  },
  {
    "name": "window-search-root-fastforward-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1099,
    "cited": 0
  },
  {
    "name": "group-restore-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1093,
    "cited": 0
  },
  {
    "name": "batches-4-12-commit-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1086,
    "cited": 0
  },
  {
    "name": "autotype-safety-format-setup-20261130-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 1085,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-context-closure-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1085,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1081,
    "cited": 0
  },
  {
    "name": "recycle-alignment-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1081,
    "cited": 0
  },
  { "name": "subgroup-debug-v1.mjs", "kind": "file", "files": 1, "bytes": 1080, "cited": 0 },
  { "name": "file-reload-clippy.log", "kind": "file", "files": 1, "bytes": 1078, "cited": 0 },
  {
    "name": "batches-4-12-stable-native-20261130-v3-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 1077,
    "cited": 0
  },
  {
    "name": "update-entry-delete-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1073,
    "cited": 0
  },
  { "name": "master-key-open-check-2.log", "kind": "file", "files": 1, "bytes": 1070, "cited": 0 },
  { "name": "master-key-open-check.log", "kind": "file", "files": 1, "bytes": 1070, "cited": 0 },
  { "name": "file-reload-inline-tests.log", "kind": "file", "files": 1, "bytes": 1062, "cited": 0 },
  {
    "name": "full-editor-history-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1062,
    "cited": 0
  },
  { "name": "master-key-expiry-native.log", "kind": "file", "files": 1, "bytes": 1061, "cited": 0 },
  {
    "name": "empty-bin-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1060,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-reviewed-frontend-repairs-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1058,
    "cited": 0
  },
  {
    "name": "prepare-entry-movement-checks-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1056,
    "cited": 0
  },
  {
    "name": "install-group-properties-dependencies-20261203-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1051,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-entry-menu-publication.log",
    "kind": "file",
    "files": 1,
    "bytes": 1049,
    "cited": 0
  },
  { "name": "make-escape-handlers-v1.mjs", "kind": "file", "files": 1, "bytes": 1048, "cited": 0 },
  {
    "name": "prepare-full-editor-checks-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1046,
    "cited": 0
  },
  {
    "name": "entry-delete-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1038,
    "cited": 0
  },
  {
    "name": "recycle-restore-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1038,
    "cited": 0
  },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-uri-isolated.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 1034,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-context-reviewed-repair-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1033,
    "cited": 0
  },
  {
    "name": "finalize-batch-history-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1031,
    "cited": 0
  },
  {
    "name": "group-properties-197-209-preparation-failure-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1027,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-uri.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 1025,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-uri.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 1025,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-uri.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 1025,
    "cited": 0
  },
  {
    "name": "history-foreground-native-green-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 1024,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 1022,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-ui-240-244-20261203-v4.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1020,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-ui-240-244-20261203-v5.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1020,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-ui-240-244-20261203-v6.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1020,
    "cited": 0
  },
  {
    "name": "run-group-transform-reorder-ui-240-244-20261203-v7.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 1020,
    "cited": 0
  },
  { "name": "escape-full-v3.log", "kind": "file", "files": 1, "bytes": 1019, "cited": 0 },
  {
    "name": "batches-37-42-frontend-continuation-20261201-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 1010,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-acl-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 1005,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v2-state.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 996,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-rust-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 992,
    "cited": 0
  },
  {
    "name": "format-entry-duplication-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 988,
    "cited": 0
  },
  {
    "name": "entry-duplication-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 987,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-uri.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 985,
    "cited": 0
  },
  {
    "name": "history-purge-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 983,
    "cited": 0
  },
  { "name": "xml-import-staged-hashes.mjs", "kind": "file", "files": 1, "bytes": 982, "cited": 0 },
  {
    "name": "batches-13-18-archive-build-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 980,
    "cited": 0
  },
  { "name": "master-key-time-native.log", "kind": "file", "files": 1, "bytes": 974, "cited": 0 },
  {
    "name": "history-mutation-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 973,
    "cited": 0
  },
  {
    "name": "batch-history-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 970,
    "cited": 0
  },
  {
    "name": "update-history-purge-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 970,
    "cited": 0
  },
  {
    "name": "white-gray-buttons-preview.jpg",
    "kind": "file",
    "files": 1,
    "bytes": 967,
    "cited": 0
  },
  {
    "name": "master-key-tries-front-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 962,
    "cited": 0
  },
  {
    "name": "batches-13-18-affected-otp-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 960,
    "cited": 0
  },
  { "name": "master-key-tries-front.log", "kind": "file", "files": 1, "bytes": 960, "cited": 0 },
  {
    "name": "batches-4-12-frontend-affected-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 958,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-verify-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 950,
    "cited": 0
  },
  {
    "name": "entry-movement-history-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 947,
    "cited": 0
  },
  {
    "name": "batches-37-42-frontend-continuation-20261201-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 945,
    "cited": 0
  },
  {
    "name": "compose-window-search-preview-20261130-v1.py",
    "kind": "file",
    "files": 1,
    "bytes": 944,
    "cited": 0
  },
  { "name": "file-reload-frontend-2.log", "kind": "file", "files": 1, "bytes": 942, "cited": 0 },
  {
    "name": "batches-4-12-stable-native-20261130-v1-postflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 937,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v2-postflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 937,
    "cited": 0
  },
  { "name": "webdav-status-verify-v1.ps1", "kind": "file", "files": 1, "bytes": 936, "cited": 0 },
  {
    "name": "batches-4-12-stable-native-20261130-v3-postflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 935,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v4-postflight.json",
    "kind": "file",
    "files": 1,
    "bytes": 935,
    "cited": 0
  },
  { "name": "linked-fields-verify-v5.ps1", "kind": "file", "files": 1, "bytes": 934, "cited": 0 },
  { "name": "linked-fields-verify-v4.ps1", "kind": "file", "files": 1, "bytes": 932, "cited": 0 },
  {
    "name": "batches-13-18-unified-20261130-v4-test-autotype-otp-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 931,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-autotype-otp-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 931,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-autotype-otp-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 931,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-autotype-otp-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 931,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-autotype-otp-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 931,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-autotype-otp-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 931,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 931,
    "cited": 0
  },
  {
    "name": "repair-autotype-matching-seal-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 931,
    "cited": 0
  },
  {
    "name": "batches-43-60-frontend-continuation-20261201-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 930,
    "cited": 0
  },
  { "name": "linked-fields-verify-v3.ps1", "kind": "file", "files": 1, "bytes": 930, "cited": 0 },
  { "name": "linked-fields-verify-v1.ps1", "kind": "file", "files": 1, "bytes": 928, "cited": 0 },
  { "name": "linked-fields-verify-v2.ps1", "kind": "file", "files": 1, "bytes": 928, "cited": 0 },
  {
    "name": "merge-history-expiry-red-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 927,
    "cited": 0
  },
  { "name": "quick-find-config.log", "kind": "file", "files": 1, "bytes": 926, "cited": 0 },
  { "name": "webdav-xml-verify-v1.ps1", "kind": "file", "files": 1, "bytes": 926, "cited": 0 },
  {
    "name": "batches-31-36-native-continuation-20261130-v1-entrylist.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 925,
    "cited": 0
  },
  {
    "name": "final-entry-duplication-format-20261129-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 924,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-entrylist.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 923,
    "cited": 0
  },
  { "name": "update-kdf-contract-docs.mjs", "kind": "file", "files": 1, "bytes": 921, "cited": 0 },
  {
    "name": "custom-field-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 920,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v2-transforms.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 910,
    "cited": 0
  },
  {
    "name": "inspect-autotype-safety-index-bytes-20261130-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 907,
    "cited": 0
  },
  {
    "name": "subgroup-browsing-native-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 906,
    "cited": 0
  },
  { "name": "xml-export-runner-3.log", "kind": "file", "files": 1, "bytes": 904, "cited": 0 },
  {
    "name": "history-attachment-diff-green-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 896,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-verify-continuation-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 894,
    "cited": 0
  },
  {
    "name": "autotype-safety-reuse-source-comparison-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 892,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 891,
    "cited": 0
  },
  {
    "name": "update-history-mutation-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 890,
    "cited": 0
  },
  { "name": "escape-config-v3.log", "kind": "file", "files": 1, "bytes": 887, "cited": 0 },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-android-acl.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 880,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-acl.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 872,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-acl.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 872,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-acl.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 872,
    "cited": 0
  },
  {
    "name": "autotype-wire-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 871,
    "cited": 0
  },
  {
    "name": "batches-4-12-backend-remaining-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 870,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-autotype.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 867,
    "cited": 0
  },
  {
    "name": "autotype-safety-commit-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 865,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-android-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 865,
    "cited": 0
  },
  { "name": "tls125-targeted-green.log", "kind": "file", "files": 1, "bytes": 865, "cited": 0 },
  {
    "name": "group-transform-reorder-240-244-documentation-inputs-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 862,
    "cited": 0
  },
  { "name": "xml-export-runner-2.log", "kind": "file", "files": 1, "bytes": 860, "cited": 0 },
  {
    "name": "autotype-domain-native-diagnostic-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 856,
    "cited": 0
  },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-bins.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 854,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-bins.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 854,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-bins.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 854,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-bins.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 854,
    "cited": 0
  },
  {
    "name": "fix-escape-doc-paragraphs-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 853,
    "cited": 0
  },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-doc.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 852,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-doc.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 852,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-doc.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 852,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-doc.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 852,
    "cited": 0
  },
  {
    "name": "format-tag-quick-edit-final-docs-20261202-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 852,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v3-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 848,
    "cited": 0
  },
  { "name": "xml-export-patch-tests.log", "kind": "file", "files": 1, "bytes": 848, "cited": 0 },
  {
    "name": "entry-menu-green-v2-clippy-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 847,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v7-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 846,
    "cited": 0
  },
  {
    "name": "master-key-force-once-native.log",
    "kind": "file",
    "files": 1,
    "bytes": 846,
    "cited": 0
  },
  {
    "name": "prepare-recycle-restore-checks-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 846,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v5-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 844,
    "cited": 0
  },
  { "name": "kdf-native-controls.log", "kind": "file", "files": 1, "bytes": 843, "cited": 0 },
  {
    "name": "batches-13-18-unified-20261130-v6-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 840,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v3-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 838,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 838,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 838,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v3-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 838,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v4-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 838,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 838,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v2-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 838,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 838,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-acl.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 832,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v5-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 829,
    "cited": 0
  },
  {
    "name": "update-entry-movement-todo-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 825,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v2-uri-oracle.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 824,
    "cited": 0
  },
  {
    "name": "batches-4-12-quick-find-affected-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 821,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-bins.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 814,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-doc.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 812,
    "cited": 0
  },
  { "name": "subgroup-verify-v1.ps1", "kind": "file", "files": 1, "bytes": 811, "cited": 0 },
  { "name": "escape-wire-v3.log", "kind": "file", "files": 1, "bytes": 809, "cited": 0 },
  {
    "name": "entry-menu-commit-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 807,
    "cited": 0
  },
  {
    "name": "master-key-expiry-frontend.log",
    "kind": "file",
    "files": 1,
    "bytes": 806,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-credential-retry-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 799,
    "cited": 0
  },
  { "name": "xml-export-native-2.log", "kind": "file", "files": 1, "bytes": 791, "cited": 0 },
  { "name": "xml-export-native-3.log", "kind": "file", "files": 1, "bytes": 791, "cited": 0 },
  {
    "name": "local-backup-preview-server.log",
    "kind": "file",
    "files": 1,
    "bytes": 788,
    "cited": 0
  },
  {
    "name": "prepare-continue-20261128-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 788,
    "cited": 0
  },
  {
    "name": "prepare-continue-20261128-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 788,
    "cited": 0
  },
  {
    "name": "prepare-continue-20261128-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 788,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-bins-acl-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 787,
    "cited": 0
  },
  {
    "name": "group-autotype-210-226-source-identity-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 784,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-autotype-values-command.log",
    "kind": "file",
    "files": 1,
    "bytes": 776,
    "cited": 0
  },
  { "name": "native-build-uri-v1.log", "kind": "file", "files": 1, "bytes": 776, "cited": 0 },
  {
    "name": "batches-4-12-native-affected-20261130-v2-zero-live-guard.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 774,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-verify-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 772,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v5-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 771,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v3-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 771,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v4-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 771,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-autotype-replay.log",
    "kind": "file",
    "files": 1,
    "bytes": 769,
    "cited": 0
  },
  { "name": "file-reload-native.log", "kind": "file", "files": 1, "bytes": 769, "cited": 0 },
  {
    "name": "master-key-time-credentials.log",
    "kind": "file",
    "files": 1,
    "bytes": 769,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-oracle-20261129-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 767,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-uri.log",
    "kind": "file",
    "files": 1,
    "bytes": 767,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-uri.log",
    "kind": "file",
    "files": 1,
    "bytes": 766,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-uri.log",
    "kind": "file",
    "files": 1,
    "bytes": 766,
    "cited": 0
  },
  {
    "name": "metadata-history-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 764,
    "cited": 0
  },
  {
    "name": "group-autotype-210-230-documentation-gate-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 762,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-autotype-values-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 759,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-maintenance-persistence.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 759,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v4-test-autotype-values-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 759,
    "cited": 0
  },
  { "name": "verify-locked-format.mjs", "kind": "file", "files": 1, "bytes": 759, "cited": 0 },
  {
    "name": "batches-19-24-unified-20261130-v2-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 757,
    "cited": 0
  },
  {
    "name": "batches-19-24-affected-frontend-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 754,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 753,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-autotype-otp-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 753,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v2-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 753,
    "cited": 0
  },
  {
    "name": "window-search-domain-isolated-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 750,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-vault-credentials.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 747,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-verify-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 745,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-verify-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 745,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-maintenance-persistence.log",
    "kind": "file",
    "files": 1,
    "bytes": 744,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-maintenance-persistence.log",
    "kind": "file",
    "files": 1,
    "bytes": 744,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-maintenance-persistence.log",
    "kind": "file",
    "files": 1,
    "bytes": 744,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-maintenance-persistence.log",
    "kind": "file",
    "files": 1,
    "bytes": 744,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-maintenance-persistence.log",
    "kind": "file",
    "files": 1,
    "bytes": 744,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-maintenance-persistence.log",
    "kind": "file",
    "files": 1,
    "bytes": 744,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-verify-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 743,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 743,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v3-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 743,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v4-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 743,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-verify-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 743,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v5-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 743,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v4-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 743,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 741,
    "cited": 0
  },
  {
    "name": "inspect-autotype-matching-index-eol-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 741,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-window-search.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 739,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v3-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 737,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v4-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 737,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-autotype-values-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 732,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-autotype-values-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 732,
    "cited": 0
  },
  {
    "name": "prepare-history-mutation-checks-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 732,
    "cited": 0
  },
  {
    "name": "prepare-password-reference-format-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 732,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 731,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 731,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v2-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 731,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-autotype-values-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-maintenance-persistence.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-autotype-values-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-entry-list-system-lock.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-maintenance-persistence.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-entry-list-system-lock.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-maintenance-persistence.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v3-test-autotype-values-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-maintenance-persistence.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-autotype-values-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 730,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-test-frontend.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 729,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v2-test-frontend.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 729,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 728,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 728,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-test-entry-list-system-lock.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 728,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v3-test-entry-list-system-lock.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 728,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 728,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v3-test-entry-list-system-lock.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 728,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-entry-list-system-lock.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 728,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 728,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 727,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-verify-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 727,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v5-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 727,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 727,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-verify-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 727,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v3-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 727,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v4-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 727,
    "cited": 0
  },
  {
    "name": "autotype-safety-root-fastforward-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 726,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-autotype-otp-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 724,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-autotype-otp-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 724,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-autotype-otp-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 724,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-autotype-otp-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 724,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v2-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 723,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v3-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 723,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v4-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 721,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-vault-credentials.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 718,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-vault-credentials.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 718,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-vault-credentials.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 718,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-vault-credentials.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 718,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-preflight-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 717,
    "cited": 0
  },
  {
    "name": "prepare-autotype-hotkeys-checks-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 717,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-verify-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 716,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 716,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-verify-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 716,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 716,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-verify-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 716,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 716,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 716,
    "cited": 0
  },
  {
    "name": "history-properties-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 716,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 714,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 714,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-verify-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 714,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-verify-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 714,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v3-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 714,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-verify-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 714,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 713,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 713,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-check-preflight-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 711,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-maintenance-persistence.log",
    "kind": "file",
    "files": 1,
    "bytes": 711,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-window-search.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 710,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-window-search.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 710,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-window-search.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 710,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-window-search.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 710,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-red-native-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 707,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-tray-paths.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 704,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-tray-paths.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 704,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-idle-exit.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 704,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-tray-paths.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 704,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-idle-exit.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 704,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-tray-paths.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 704,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-tray-paths.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 704,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 702,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 702,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 702,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v2-test-idle-exit.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 702,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 702,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 702,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-idle-exit.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 702,
    "cited": 0
  },
  {
    "name": "prepare-history-purge-checks-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 701,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-frontend.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 700,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-test-frontend.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 700,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-frontend.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 700,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-frontend.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 700,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-verify-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v5-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-verify-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v4-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-verify-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 698,
    "cited": 0
  },
  {
    "name": "drop-back-native-verify-v1.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 695,
    "cited": 0
  },
  {
    "name": "drop-back-native-verify-v2.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 695,
    "cited": 0
  },
  {
    "name": "drop-back-native-verify-v3.ps1",
    "kind": "file",
    "files": 1,
    "bytes": 695,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v1-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v2-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "history-metadata-browser-diagnose-20261128-v1.cjs",
    "kind": "file",
    "files": 1,
    "bytes": 694,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-native-20261130-v3-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 692,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 692,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 692,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v3-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 692,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v4-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 692,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 692,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v2-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 692,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 692,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v4-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 687,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-affected-20261130-v1-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 686,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-affected-20261130-v1-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 686,
    "cited": 0
  },
  {
    "name": "prepare-autotype-matching-oracle-20261129-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 686,
    "cited": 0
  },
  {
    "name": "prepare-encrypted-draft-fixtures-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 686,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 685,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 684,
    "cited": 0
  },
  {
    "name": "prepare-batches-13-18-continuation-freezer-20261130-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 682,
    "cited": 0
  },
  {
    "name": "prepare-batches-13-18-continuation-freezer-20261130-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 680,
    "cited": 0
  },
  {
    "name": "prepare-entry-delete-checks-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 679,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 678,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v2-android-acl.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 677,
    "cited": 0
  },
  {
    "name": "group-properties-restore-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 676,
    "cited": 0
  },
  {
    "name": "entry-batch-257-273-report-targeted-format-20261204-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 675,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-maintenance-persistence.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 672,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 670,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-autotype-otp-command.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 666,
    "cited": 0
  },
  {
    "name": "autotype-matching-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 662,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-vault-credentials.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 660,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-verify-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 658,
    "cited": 0
  },
  {
    "name": "group-restore-red-native-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 658,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-verify-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 656,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 656,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v2-doc-tests.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 655,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-window-search.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 652,
    "cited": 0
  },
  {
    "name": "deletion-policy-vendor-review-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 647,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-final-docs-format-write-20261203-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 646,
    "cited": 0
  },
  {
    "name": "prepare-autotype-matching-oracle-20261129-v3.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 646,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v2-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 644,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-uri-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 642,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v3-test-frontend.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 642,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 640,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-verify-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 640,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v7-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 640,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-bins-acl-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 639,
    "cited": 0
  },
  {
    "name": "prepare-autotype-hotkeys-preview-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 639,
    "cited": 0
  },
  {
    "name": "window-search-domain-isolated-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 638,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v4-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 636,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v5-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 636,
    "cited": 0
  },
  { "name": "master-key-expiry-check.log", "kind": "file", "files": 1, "bytes": 635, "cited": 0 },
  {
    "name": "batches-13-18-unified-20261130-v6-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 634,
    "cited": 0
  },
  {
    "name": "batches-4-12-quick-find-affected-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 634,
    "cited": 0
  },
  {
    "name": "group-batch-context-runner-preparation-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 632,
    "cited": 0
  },
  {
    "name": "group-properties-seal-failure-20261203-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 629,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-autotype-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 628,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 626,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v2-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 626,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v2-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 626,
    "cited": 0
  },
  {
    "name": "batches-4-12-frontend-affected-20261130-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 609,
    "cited": 0
  },
  {
    "name": "batches-4-12-frontend-affected-20261130-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 605,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 599,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-maintenance-persistence.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 599,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-frontend-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 598,
    "cited": 0
  },
  {
    "name": "prepare-attachment-checks-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 597,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v1-test-entry-menu-publication.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 596,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-doc-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 594,
    "cited": 0
  },
  {
    "name": "autotype-matching-green-continuation-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 592,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-vault-credentials.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 587,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-autotype-replay.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 583,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v2-state.log",
    "kind": "file",
    "files": 1,
    "bytes": 582,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-acl.log",
    "kind": "file",
    "files": 1,
    "bytes": 582,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-acl.log",
    "kind": "file",
    "files": 1,
    "bytes": 582,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-acl.log",
    "kind": "file",
    "files": 1,
    "bytes": 582,
    "cited": 0
  },
  { "name": "file-reload-frontend.log", "kind": "file", "files": 1, "bytes": 581, "cited": 0 },
  {
    "name": "create-batches-43-60-global-idle-tests-20261201-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 580,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-remaining-20261130-v1-test-window-search.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 579,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v3-safety-window-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 576,
    "cited": 0
  },
  {
    "name": "batches-25-30-staged-vendor-20261130-v1-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 573,
    "cited": 0
  },
  {
    "name": "batches-31-36-staged-vendor-20261201-v1-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 573,
    "cited": 0
  },
  {
    "name": "batches-37-42-staged-vendor-20261201-v1-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 573,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-verify-quickxml-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 573,
    "cited": 0
  },
  {
    "name": "batches-25-30-staged-vendor-20261130-v1-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 571,
    "cited": 0
  },
  {
    "name": "batches-31-36-staged-vendor-20261201-v1-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 571,
    "cited": 0
  },
  {
    "name": "batches-37-42-staged-vendor-20261201-v1-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 571,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-verify-keepass-patch.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 571,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-remaining-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 570,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 569,
    "cited": 0
  },
  {
    "name": "batches-4-12-backend-remaining-20261130-v1-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 564,
    "cited": 0
  },
  {
    "name": "xml-export-official-reopen-2.log",
    "kind": "file",
    "files": 1,
    "bytes": 563,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-replay-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 562,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v1-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 562,
    "cited": 0
  },
  {
    "name": "window-search-native-remaining-acl-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 562,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-acl-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 560,
    "cited": 0
  },
  { "name": "keyfile-search-preview.svelte", "kind": "file", "files": 1, "bytes": 560, "cited": 0 },
  {
    "name": "batches-4-12-gate-20261130-v2-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 559,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v2-test-frontend.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 557,
    "cited": 0
  },
  {
    "name": "group-properties-v5-preparation-failure-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 556,
    "cited": 0
  },
  {
    "name": "batches-25-30-staged-vendor-20261130-v1-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 555,
    "cited": 0
  },
  {
    "name": "batches-31-36-staged-vendor-20261201-v1-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 555,
    "cited": 0
  },
  {
    "name": "batches-37-42-staged-vendor-20261201-v1-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 555,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 555,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-verify-tldts.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 555,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-format-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 554,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-clippy-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 553,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v3-clippy-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 551,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v2-android-acl.log",
    "kind": "file",
    "files": 1,
    "bytes": 550,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-acl.log",
    "kind": "file",
    "files": 1,
    "bytes": 549,
    "cited": 0
  },
  {
    "name": "autotype-safety-final-format-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 547,
    "cited": 0
  },
  {
    "name": "batches-13-18-affected-frontend-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 544,
    "cited": 0
  },
  {
    "name": "history-properties-preview-debug-20261129-v1.cjs",
    "kind": "file",
    "files": 1,
    "bytes": 543,
    "cited": 0
  },
  {
    "name": "autotype-safety-native-domain-isolated-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 542,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 541,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v2-build.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 541,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v2-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 541,
    "cited": 0
  },
  {
    "name": "history-properties-browser-attempt-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 535,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v2-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 532,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v3-check-contract.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 532,
    "cited": 0
  },
  { "name": "master-key-open-host.log", "kind": "file", "files": 1, "bytes": 531, "cited": 0 },
  {
    "name": "autotype-safety-green-v1-frontend-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 529,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v4-format-check.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 528,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-frontend-affected-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 528,
    "cited": 0
  },
  {
    "name": "window-search-native-remaining-clippy-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 528,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-clippy-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 527,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-clippy-20261129-v6.log",
    "kind": "file",
    "files": 1,
    "bytes": 525,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v1-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 524,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v1-test-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 524,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v2-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 524,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v3-clippy-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 523,
    "cited": 0
  },
  {
    "name": "autotype-wire-frontend-controls-20261129-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 522,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 522,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v3-lint-rust.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 522,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v2-zero-live-guard.log",
    "kind": "file",
    "files": 1,
    "bytes": 519,
    "cited": 0
  },
  {
    "name": "window-search-green-v3-clippy-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 519,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-run-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 513,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v2-summary.json",
    "kind": "file",
    "files": 1,
    "bytes": 512,
    "cited": 0
  },
  {
    "name": "window-search-native-remaining-acl-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 511,
    "cited": 0
  },
  {
    "name": "batches-43-60-frontend-continuation-20261201-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 510,
    "cited": 0
  },
  {
    "name": "history-foreground-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 504,
    "cited": 0
  },
  {
    "name": "window-search-native-remaining-bins-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 500,
    "cited": 0
  },
  {
    "name": "history-secret-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 499,
    "cited": 0
  },
  {
    "name": "window-search-native-remaining-doc-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 498,
    "cited": 0
  },
  {
    "name": "history-metadata-frontend-probe-20261128-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 493,
    "cited": 0
  },
  {
    "name": "history-metadata-locked-probe-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 493,
    "cited": 0
  },
  {
    "name": "history-metadata-frontend-probe-20261128-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 492,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-frontend-owned-format-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 487,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-safety-window-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 485,
    "cited": 0
  },
  {
    "name": "master-key-tries-native-lib-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 485,
    "cited": 0
  },
  { "name": "kdf-initial-native.log", "kind": "file", "files": 1, "bytes": 484, "cited": 0 },
  {
    "name": "autotype-safety-green-v1-publication-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 483,
    "cited": 0
  },
  {
    "name": "xml-export-official-reopen.log",
    "kind": "file",
    "files": 1,
    "bytes": 483,
    "cited": 0
  },
  {
    "name": "autotype-safety-format-setup-green-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 482,
    "cited": 0
  },
  {
    "name": "window-search-check-verify-quickxml-patch-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 482,
    "cited": 0
  },
  { "name": "keyfile-search-frontend.log", "kind": "file", "files": 1, "bytes": 480, "cited": 0 },
  {
    "name": "window-search-check-verify-keepass-patch-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 480,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-credentials-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 478,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-entry-focus-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 477,
    "cited": 0
  },
  { "name": "vite.config.mjs", "kind": "file", "files": 1, "bytes": 476, "cited": 0 },
  {
    "name": "window-search-green-v2-window-startup-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 475,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-clipboard-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 474,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-credentials-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 474,
    "cited": 0
  },
  {
    "name": "window-search-green-v3-window-startup-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 473,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-quickxml-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 472,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-bins.log",
    "kind": "file",
    "files": 1,
    "bytes": 472,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-bins.log",
    "kind": "file",
    "files": 1,
    "bytes": 472,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-replay-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 471,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-bins.log",
    "kind": "file",
    "files": 1,
    "bytes": 471,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-keepass-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 470,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-android-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 468,
    "cited": 0
  },
  {
    "name": "window-search-check-check-contract-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 468,
    "cited": 0
  },
  { "name": "escape-snapshot-verify-v4.ps1", "kind": "file", "files": 1, "bytes": 467, "cited": 0 },
  {
    "name": "window-search-green-v1-replay-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 467,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 466,
    "cited": 0
  },
  {
    "name": "window-search-check-test-frontend-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 466,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-window-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 465,
    "cited": 0
  },
  {
    "name": "window-search-check-format-check-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 464,
    "cited": 0
  },
  {
    "name": "window-search-check-verify-tldts-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 464,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-format-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 463,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-rust-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 460,
    "cited": 0
  },
  {
    "name": "autotype-safety-check-verify-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 457,
    "cited": 0
  },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-uri-isolated.log",
    "kind": "file",
    "files": 1,
    "bytes": 456,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-uri.log",
    "kind": "file",
    "files": 1,
    "bytes": 456,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v2-uri-oracle.log",
    "kind": "file",
    "files": 1,
    "bytes": 456,
    "cited": 0
  },
  {
    "name": "window-search-green-v1-rust-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 456,
    "cited": 0
  },
  {
    "name": "window-search-green-v3-clippy-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 456,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-clippy-20261129-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 451,
    "cited": 0
  },
  {
    "name": "history-metadata-browser-20261128-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 451,
    "cited": 0
  },
  {
    "name": "history-metadata-browser-20261128-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 451,
    "cited": 0
  },
  { "name": "logging-frontend.log", "kind": "file", "files": 1, "bytes": 451, "cited": 0 },
  { "name": "local-backup-frontend.log", "kind": "file", "files": 1, "bytes": 450, "cited": 0 },
  {
    "name": "window-search-check-build-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 450,
    "cited": 0
  },
  {
    "name": "window-search-check-check-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 450,
    "cited": 0
  },
  {
    "name": "window-search-native-remaining-bins-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 450,
    "cited": 0
  },
  {
    "name": "history-foreground-preview-server-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 448,
    "cited": 0
  },
  {
    "name": "prepare-autotype-matching-preview-update-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 448,
    "cited": 0
  },
  {
    "name": "history-properties-browser-attempt-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 447,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-bins-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 446,
    "cited": 0
  },
  {
    "name": "autotype-safety-format-setup-20261130-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 444,
    "cited": 0
  },
  {
    "name": "compile-attachment-official-20261129-v1.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 444,
    "cited": 0
  },
  {
    "name": "xml-export-official-reopen-3.log",
    "kind": "file",
    "files": 1,
    "bytes": 443,
    "cited": 0
  },
  {
    "name": "batches-43-60-repair-release-audit-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 442,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 441,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-bins.log",
    "kind": "file",
    "files": 1,
    "bytes": 439,
    "cited": 0
  },
  { "name": "escape-snapshot-verify-v1.ps1", "kind": "file", "files": 1, "bytes": 438, "cited": 0 },
  { "name": "escape-snapshot-verify-v2.ps1", "kind": "file", "files": 1, "bytes": 438, "cited": 0 },
  { "name": "escape-snapshot-verify-v3.ps1", "kind": "file", "files": 1, "bytes": 438, "cited": 0 },
  { "name": "subgroup-preview-vite-v1.mjs", "kind": "file", "files": 1, "bytes": 435, "cited": 0 },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-android-acl.log",
    "kind": "file",
    "files": 1,
    "bytes": 433,
    "cited": 0
  },
  {
    "name": "xml-export-official-reopen-4.log",
    "kind": "file",
    "files": 1,
    "bytes": 433,
    "cited": 0
  },
  {
    "name": "group-batch-245-256-format-only-commit-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 432,
    "cited": 0
  },
  { "name": "escape-preview-vite-v1.mjs", "kind": "file", "files": 1, "bytes": 429, "cited": 0 },
  { "name": "keyfile-search-settings.log", "kind": "file", "files": 1, "bytes": 429, "cited": 0 },
  {
    "name": "entry-menu-green-v2-credential-retry-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 425,
    "cited": 0
  },
  {
    "name": "autotype-safety-format-setup-red-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 417,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-frontend-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 414,
    "cited": 0
  },
  {
    "name": "batches-43-60-legacy-release-audit-20261201-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 413,
    "cited": 0
  },
  {
    "name": "prepare-batches-19-24-freezer-v2.mjs",
    "kind": "file",
    "files": 1,
    "bytes": 411,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-focus-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 410,
    "cited": 0
  },
  {
    "name": "window-search-final-format-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 410,
    "cited": 0
  },
  { "name": "xml-export-runner-5.log", "kind": "file", "files": 1, "bytes": 410, "cited": 0 },
  {
    "name": "entry-menu-green-v1-contract-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 406,
    "cited": 0
  },
  { "name": "escape-final-format-v1.json", "kind": "file", "files": 1, "bytes": 406, "cited": 0 },
  {
    "name": "entry-menu-green-v1-format-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 402,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-rust-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 399,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-build-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 394,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-types-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 394,
    "cited": 0
  },
  {
    "name": "entry-duplication-patch-reconstruction-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 379,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-acl-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 377,
    "cited": 0
  },
  {
    "name": "batch-history-official-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 368,
    "cited": 0
  },
  {
    "name": "window-search-green-source-comparison-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 367,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-bins-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 366,
    "cited": 0
  },
  {
    "name": "batch-history-official-compile-20261129-v2.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 365,
    "cited": 0
  },
  {
    "name": "batch-history-official-compile-20261129-v3.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 365,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-doc-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 364,
    "cited": 0
  },
  { "name": "xml-export-current-emit.log", "kind": "file", "files": 1, "bytes": 363, "cited": 0 },
  {
    "name": "merge-history-expiry-official-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 361,
    "cited": 0
  },
  {
    "name": "entry-movement-history-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 357,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-format-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-format-20261129-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-format-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "autotype-safety-final-format-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v1-format-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-format-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "autotype-wire-final-doc-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "batch-history-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  { "name": "continue-final-format-v3.log", "kind": "file", "files": 1, "bytes": 356, "cited": 0 },
  {
    "name": "custom-field-final-doc-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "deletion-policy-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "empty-bin-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "entry-delete-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "entry-duplication-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "entry-menu-final-format-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-format-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-format-check-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "entry-movement-history-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "full-editor-history-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "group-delete-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "group-restore-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "history-mutation-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "history-purge-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "metadata-history-final-doc-format-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "recycle-alignment-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "recycle-restore-final-format-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "window-search-final-format-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 356,
    "cited": 0
  },
  {
    "name": "deletion-policy-final-frontend-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 355,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 353,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-frontend-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 353,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 351,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v2.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 351,
    "cited": 0
  },
  {
    "name": "autotype-matching-seal-v1-failure-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 348,
    "cited": 0
  },
  {
    "name": "entry-duplication-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 347,
    "cited": 0
  },
  {
    "name": "history-foreground-final-verify-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 347,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 347,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v2.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 347,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v3.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 347,
    "cited": 0
  },
  {
    "name": "history-mutation-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 345,
    "cited": 0
  },
  {
    "name": "deletion-policy-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 343,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 343,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v2.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 343,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v7-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v5-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v3-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v4-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v5-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v4-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v4-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-format-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "window-search-check-format-check-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 342,
    "cited": 0
  },
  {
    "name": "deletion-policy-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 341,
    "cited": 0
  },
  {
    "name": "group-restore-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 339,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 339,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v2.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 339,
    "cited": 0
  },
  {
    "name": "history-secret-final-verify-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 339,
    "cited": 0
  },
  {
    "name": "history-secret-final-verify-exit-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 339,
    "cited": 0
  },
  {
    "name": "entry-delete-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 337,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 337,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v2.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 337,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-format-check-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 335,
    "cited": 0
  },
  {
    "name": "empty-bin-official-20261129-v1.rsp",
    "kind": "file",
    "files": 1,
    "bytes": 331,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-test-rust-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 331,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-clippy-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 330,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 328,
    "cited": 0
  },
  {
    "name": "autotype-matching-seal-v2-failure-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 328,
    "cited": 0
  },
  {
    "name": "entry-menu-final-format-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 326,
    "cited": 0
  },
  {
    "name": "deletion-policy-green-native-resume-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 325,
    "cited": 0
  },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-bins.log",
    "kind": "file",
    "files": 1,
    "bytes": 322,
    "cited": 0
  },
  {
    "name": "entry-menu-verify-check-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 322,
    "cited": 0
  },
  {
    "name": "batches-4-12-cleanup-receipt-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 321,
    "cited": 0
  },
  {
    "name": "history-foreground-check-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 319,
    "cited": 0
  },
  {
    "name": "history-metadata-check-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 317,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-backend-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 317,
    "cited": 0
  },
  {
    "name": "master-key-open-rule-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 315,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-backend-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 315,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v6-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 312,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v4-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 312,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v3-lint-rust.log",
    "kind": "file",
    "files": 1,
    "bytes": 312,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v1-types-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 311,
    "cited": 0
  },
  { "name": "xml-export-runner-4.log", "kind": "file", "files": 1, "bytes": 311, "cited": 0 },
  {
    "name": "autotype-matching-seal-v3-failure-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 306,
    "cited": 0
  },
  {
    "name": "window-search-check-check-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 306,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v2-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 305,
    "cited": 0
  },
  {
    "name": "batches-25-30-archive-affected-20261130-v1-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 303,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 303,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 303,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 303,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v3-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 303,
    "cited": 0
  },
  { "name": "local-backup-clippy-final.log", "kind": "file", "files": 1, "bytes": 283, "cited": 0 },
  {
    "name": "group-restore-green-service-20261129-v1-termination.json",
    "kind": "file",
    "files": 1,
    "bytes": 277,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 275,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v2-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 270,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 270,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-check.log",
    "kind": "file",
    "files": 1,
    "bytes": 270,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-server-cleanup-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 268,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 266,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-oracle-20261129-v4-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 257,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 251,
    "cited": 0
  },
  { "name": "file-reload-check.log", "kind": "file", "files": 1, "bytes": 244, "cited": 0 },
  {
    "name": "keyfile-search-check-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 244,
    "cited": 0
  },
  { "name": "keyfile-search-check.log", "kind": "file", "files": 1, "bytes": 244, "cited": 0 },
  { "name": "local-backup-check.log", "kind": "file", "files": 1, "bytes": 244, "cited": 0 },
  { "name": "logging-check.log", "kind": "file", "files": 1, "bytes": 244, "cited": 0 },
  {
    "name": "master-key-open-check-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 244,
    "cited": 0
  },
  {
    "name": "master-key-tries-check-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 244,
    "cited": 0
  },
  { "name": "master-key-tries-check.log", "kind": "file", "files": 1, "bytes": 244, "cited": 0 },
  {
    "name": "recycle-alignment-official-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 243,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 239,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 238,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-final-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 238,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 238,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 238,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-red-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 238,
    "cited": 0
  },
  {
    "name": "entry-movement-history-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 238,
    "cited": 0
  },
  {
    "name": "entry-movement-history-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 237,
    "cited": 0
  },
  {
    "name": "entry-movement-history-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 237,
    "cited": 0
  },
  {
    "name": "entry-movement-history-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 237,
    "cited": 0
  },
  {
    "name": "entry-movement-history-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 237,
    "cited": 0
  },
  {
    "name": "entry-movement-history-red-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 237,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-acl-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 237,
    "cited": 0
  },
  {
    "name": "autotype-matching-check-preflight-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 235,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-preflight-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 235,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-preflight-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 235,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-preflight-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 235,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 235,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-check-preflight-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-preflight-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-vendor-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-vendor-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "full-editor-history-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "full-editor-history-green-verify-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "full-editor-history-red-native-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-native-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "recycle-alignment-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 234,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-clippy-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 233,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-clippy-20261129-v5-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 233,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-preflight-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 233,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-preflight-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 233,
    "cited": 0
  },
  {
    "name": "autotype-matching-check-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "autotype-matching-final-format-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "autotype-matching-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "deletion-policy-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "entry-duplication-check-vendor-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-clippy-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-native-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "entry-duplication-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "history-mutation-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "recycle-alignment-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 232,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-check-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-clippy-20261129-v6-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-format-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-final-format-20261129-v4-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "history-mutation-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "history-mutation-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "history-mutation-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "history-mutation-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "history-mutation-red-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-service-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 231,
    "cited": 0
  },
  {
    "name": "deletion-policy-check-vendor-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "deletion-policy-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "recycle-restore-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "recycle-restore-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "recycle-restore-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "recycle-restore-red-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 230,
    "cited": 0
  },
  {
    "name": "batch-history-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 229,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-documentation-format-check-20261203-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 229,
    "cited": 0
  },
  {
    "name": "group-restore-green-service-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 229,
    "cited": 0
  },
  {
    "name": "history-purge-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 229,
    "cited": 0
  },
  {
    "name": "batch-history-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "batch-history-final-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "batch-history-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "batch-history-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "batch-history-red-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "entry-delete-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "group-delete-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "group-restore-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "group-restore-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "group-restore-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "group-restore-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "group-restore-red-native-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "group-restore-red-native-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "history-purge-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "history-purge-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "history-purge-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "history-purge-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 228,
    "cited": 0
  },
  {
    "name": "autotype-safety-green-v2-doc-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "entry-delete-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "entry-delete-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "entry-delete-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "entry-delete-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "entry-menu-green-v2-doc-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "group-delete-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "group-delete-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "group-delete-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "group-delete-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-index-gate-20261203-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "window-search-native-remaining-doc-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 227,
    "cited": 0
  },
  {
    "name": "empty-bin-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 226,
    "cited": 0
  },
  { "name": "logging-preview-server.log", "kind": "file", "files": 1, "bytes": 226, "cited": 0 },
  {
    "name": "empty-bin-green-service-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 225,
    "cited": 0
  },
  {
    "name": "empty-bin-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 224,
    "cited": 0
  },
  {
    "name": "empty-bin-green-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 224,
    "cited": 0
  },
  {
    "name": "empty-bin-green-verify-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 224,
    "cited": 0
  },
  {
    "name": "empty-bin-red-native-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 224,
    "cited": 0
  },
  { "name": "index.html", "kind": "file", "files": 1, "bytes": 223, "cited": 0 },
  {
    "name": "batches-13-18-native-continuation-20261130-v1-doc.log",
    "kind": "file",
    "files": 1,
    "bytes": 220,
    "cited": 0
  },
  {
    "name": "batches-19-24-native-continuation-20261130-v1-doc.log",
    "kind": "file",
    "files": 1,
    "bytes": 220,
    "cited": 0
  },
  {
    "name": "batches-25-30-native-continuation-20261130-v1-doc.log",
    "kind": "file",
    "files": 1,
    "bytes": 220,
    "cited": 0
  },
  {
    "name": "batches-31-36-native-continuation-20261130-v2-doc.log",
    "kind": "file",
    "files": 1,
    "bytes": 220,
    "cited": 0
  },
  {
    "name": "batches-37-42-native-continuation-20261201-v1-doc.log",
    "kind": "file",
    "files": 1,
    "bytes": 220,
    "cited": 0
  },
  {
    "name": "batches-4-12-native-affected-20261130-v2-doc-tests.log",
    "kind": "file",
    "files": 1,
    "bytes": 220,
    "cited": 0
  },
  {
    "name": "xml-export-official-current-reopen.log",
    "kind": "file",
    "files": 1,
    "bytes": 213,
    "cited": 0
  },
  {
    "name": "entry-duplication-final-format-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 210,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 207,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 207,
    "cited": 0
  },
  {
    "name": "custom-field-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 206,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 202,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 201,
    "cited": 0
  },
  {
    "name": "group-restore-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 197,
    "cited": 0
  },
  {
    "name": "batch-history-official-compile-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 190,
    "cited": 0
  },
  {
    "name": "metadata-history-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 189,
    "cited": 0
  },
  {
    "name": "entry-delete-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 185,
    "cited": 0
  },
  {
    "name": "group-times-commit-receipt-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 183,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-official-compile-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 182,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-commit-receipt-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 180,
    "cited": 0
  },
  {
    "name": "history-metadata-commit-receipt-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 180,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 180,
    "cited": 0
  },
  {
    "name": "history-properties-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 177,
    "cited": 0
  },
  {
    "name": "keepass-gap-format-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 176,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-verify-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-13-18-unified-20261130-v1-verify-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-verify-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-verify-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-verify-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-verify-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-verify-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-verify-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-verify-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-verify-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-verify-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-verify-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-verify-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-verify-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  { "name": "escape-rename-red-v1.json", "kind": "file", "files": 1, "bytes": 172, "cited": 0 },
  {
    "name": "window-search-check-verify-keepass-patch-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "window-search-check-verify-quickxml-patch-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 172,
    "cited": 0
  },
  {
    "name": "batch-history-official-compile-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 170,
    "cited": 0
  },
  {
    "name": "history-mutation-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 162,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-official-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 159,
    "cited": 0
  },
  {
    "name": "window-search-preview-cleanup-20261130-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 155,
    "cited": 0
  },
  { "name": "main.ts", "kind": "file", "files": 1, "bytes": 152, "cited": 0 },
  {
    "name": "entry-menu-green-v1-contract-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 149,
    "cited": 0
  },
  { "name": "xml-export-official-2.log", "kind": "file", "files": 1, "bytes": 147, "cited": 0 },
  { "name": "xml-export-official-3.log", "kind": "file", "files": 1, "bytes": 147, "cited": 0 },
  {
    "name": "xml-export-official-current.log",
    "kind": "file",
    "files": 1,
    "bytes": 147,
    "cited": 0
  },
  { "name": "webdav-status-clippy-v1.log", "kind": "file", "files": 1, "bytes": 145, "cited": 0 },
  { "name": "webdav-xml-clippy-v2.log", "kind": "file", "files": 1, "bytes": 145, "cited": 0 },
  {
    "name": "batches-13-18-unified-20261130-v2-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v2-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v2-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v2-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v2-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-4-12-stable-native-20261130-v3-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v2-check-contract.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "history-metadata-official-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "window-search-check-check-contract-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 144,
    "cited": 0
  },
  {
    "name": "password-reference-91-93-preparation-20261201-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 143,
    "cited": 0
  },
  {
    "name": "advanced-search-103-120-preparation-20261202-v1",
    "kind": "dir",
    "files": 1,
    "bytes": 140,
    "cited": 0
  },
  {
    "name": "autotype-safety-format-setup-red-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 140,
    "cited": 0
  },
  {
    "name": "history-foreground-official-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 140,
    "cited": 0
  },
  { "name": "subgroup-official-v1.json", "kind": "file", "files": 1, "bytes": 139, "cited": 0 },
  { "name": "escape-verify-v1.exit.json", "kind": "file", "files": 1, "bytes": 138, "cited": 0 },
  {
    "name": "autotype-matching-official-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 137,
    "cited": 0
  },
  {
    "name": "history-creation-official-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 135,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-verify-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 135,
    "cited": 0
  },
  {
    "name": "entry-movement-history-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 133,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-run-20261130-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 132,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-run-20261130-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 132,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-run-20261130-v3.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 132,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-run-20261130-v4.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 132,
    "cited": 0
  },
  {
    "name": "entry-duplication-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 131,
    "cited": 0
  },
  { "name": "escape-verify-v3.exit.json", "kind": "file", "files": 1, "bytes": 131, "cited": 0 },
  {
    "name": "batches-13-18-unified-20261130-v1-verify-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 126,
    "cited": 0
  },
  {
    "name": "batches-19-24-unified-20261130-v1-verify-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 126,
    "cited": 0
  },
  {
    "name": "batches-25-30-unified-20261130-v1-verify-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 126,
    "cited": 0
  },
  {
    "name": "batches-31-36-archive-native-20261130-v1-verify-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 126,
    "cited": 0
  },
  {
    "name": "batches-37-42-archive-native-20261201-v1-verify-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 126,
    "cited": 0
  },
  {
    "name": "batches-4-12-gate-20261130-v1-verify-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 126,
    "cited": 0
  },
  {
    "name": "batches-43-60-archive-native-20261201-v1-verify-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 126,
    "cited": 0
  },
  {
    "name": "window-search-check-verify-tldts-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 126,
    "cited": 0
  },
  { "name": "logging-locked-format.log", "kind": "file", "files": 1, "bytes": 118, "cited": 0 },
  {
    "name": "group-times-official-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 111,
    "cited": 0
  },
  { "name": "logging-rust-format.log", "kind": "file", "files": 1, "bytes": 109, "cited": 0 },
  {
    "name": "deletion-policy-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "empty-bin-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "entry-delete-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "entry-duplication-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "entry-movement-history-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "full-editor-history-official-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "group-delete-official-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "group-restore-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "history-mutation-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "history-purge-official-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "recycle-alignment-official-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  {
    "name": "recycle-restore-official-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 103,
    "cited": 0
  },
  { "name": "subgroup-verify-v1.exit.json", "kind": "file", "files": 1, "bytes": 102, "cited": 0 },
  {
    "name": "merge-history-expiry-verify-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 100,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-format-repair-20261203-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 96,
    "cited": 0
  },
  {
    "name": "linked-fields-verify-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 96,
    "cited": 0
  },
  {
    "name": "merge-times-official-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 96,
    "cited": 0
  },
  {
    "name": "linked-fields-verify-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 93,
    "cited": 0
  },
  {
    "name": "linked-fields-verify-v3.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 93,
    "cited": 0
  },
  {
    "name": "linked-fields-verify-v4.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 93,
    "cited": 0
  },
  {
    "name": "linked-fields-verify-v5.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 91,
    "cited": 0
  },
  {
    "name": "webdav-status-verify-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 91,
    "cited": 0
  },
  { "name": "webdav-xml-verify-v1.exit.json", "kind": "file", "files": 1, "bytes": 91, "cited": 0 },
  {
    "name": "autotype-matching-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 85,
    "cited": 0
  },
  {
    "name": "batches-13-18-official-run-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 84,
    "cited": 0
  },
  {
    "name": "batches-19-24-staged-vendor-20261130-v1-keepass.log",
    "kind": "file",
    "files": 1,
    "bytes": 84,
    "cited": 0
  },
  {
    "name": "batches-25-30-staged-vendor-20261130-v1-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 84,
    "cited": 0
  },
  {
    "name": "batches-31-36-staged-vendor-20261201-v1-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 84,
    "cited": 0
  },
  {
    "name": "batches-37-42-staged-vendor-20261201-v1-keepass-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 84,
    "cited": 0
  },
  {
    "name": "master-key-tries-native-lib.log",
    "kind": "file",
    "files": 1,
    "bytes": 83,
    "cited": 0
  },
  {
    "name": "batches-19-24-staged-vendor-20261130-v1-quickxml.log",
    "kind": "file",
    "files": 1,
    "bytes": 82,
    "cited": 0
  },
  {
    "name": "batches-25-30-staged-vendor-20261130-v1-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 82,
    "cited": 0
  },
  {
    "name": "batches-31-36-staged-vendor-20261201-v1-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 82,
    "cited": 0
  },
  {
    "name": "batches-37-42-staged-vendor-20261201-v1-quickxml-patch.log",
    "kind": "file",
    "files": 1,
    "bytes": 82,
    "cited": 0
  },
  { "name": "xml-export-official.log", "kind": "file", "files": 1, "bytes": 82, "cited": 0 },
  {
    "name": "autotype-wire-red-native-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 80,
    "cited": 0
  },
  {
    "name": "custom-field-green-native-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 80,
    "cited": 0
  },
  {
    "name": "custom-field-red-native-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 80,
    "cited": 0
  },
  {
    "name": "custom-field-red-native-exit-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 80,
    "cited": 0
  },
  {
    "name": "custom-field-red-native-exit-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 80,
    "cited": 0
  },
  {
    "name": "metadata-history-red-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 80,
    "cited": 0
  },
  {
    "name": "metadata-history-red-exit-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 80,
    "cited": 0
  },
  {
    "name": "metadata-history-red-exit-20261129-v3.json",
    "kind": "file",
    "files": 1,
    "bytes": 80,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 79,
    "cited": 0
  },
  {
    "name": "drop-back-native-verify-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 79,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-official-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-official-compile-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "autotype-wire-final-doc-format-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "autotype-wire-final-verify-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "autotype-wire-frontend-controls-exit-20261129-v4.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "autotype-wire-green-native-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "batch-history-official-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "batch-history-official-compile-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "batch-history-official-compile-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "batch-history-official-compile-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "custom-field-final-doc-format-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "custom-field-final-verify-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "custom-field-green-native-exit-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "custom-field-green-service-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "custom-field-official-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "history-properties-final-verify-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "metadata-history-final-doc-format-exit-20261129-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "metadata-history-final-verify-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "metadata-history-green-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 78,
    "cited": 0
  },
  {
    "name": "drop-back-native-verify-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 77,
    "cited": 0
  },
  {
    "name": "drop-back-native-verify-v3.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 77,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v2-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 76,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v3-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 76,
    "cited": 0
  },
  {
    "name": "history-metadata-verify-exit-20261128-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 74,
    "cited": 0
  },
  {
    "name": "escape-snapshot-verify-v3.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 73,
    "cited": 0
  },
  {
    "name": "history-attachment-diff-verify-exit-20261129-v1.json",
    "kind": "file",
    "files": 1,
    "bytes": 72,
    "cited": 0
  },
  {
    "name": "history-metadata-verify-exit-20261128-v2.json",
    "kind": "file",
    "files": 1,
    "bytes": 72,
    "cited": 0
  },
  {
    "name": "escape-snapshot-verify-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 71,
    "cited": 0
  },
  {
    "name": "escape-snapshot-verify-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 71,
    "cited": 0
  },
  {
    "name": "escape-snapshot-verify-v4.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 71,
    "cited": 0
  },
  { "name": "kdf-open-commit.txt", "kind": "file", "files": 1, "bytes": 71, "cited": 0 },
  {
    "name": "autotype-hotkeys-official-run-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 69,
    "cited": 0
  },
  {
    "name": "batches-37-42-official-transforms-20261201-v1-run.log",
    "kind": "file",
    "files": 1,
    "bytes": 68,
    "cited": 0
  },
  {
    "name": "group-times-final-doc-format-20261128-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 68,
    "cited": 0
  },
  { "name": "weak-kdf-commit.txt", "kind": "file", "files": 1, "bytes": 68, "cited": 0 },
  { "name": "logging-locked-format-2.log", "kind": "file", "files": 1, "bytes": 67, "cited": 0 },
  {
    "name": "master-key-open-form-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 67,
    "cited": 0
  },
  {
    "name": "master-key-open-format-final.log",
    "kind": "file",
    "files": 1,
    "bytes": 67,
    "cited": 0
  },
  {
    "name": "master-key-open-lifecycle-format.log",
    "kind": "file",
    "files": 1,
    "bytes": 67,
    "cited": 0
  },
  {
    "name": "search-menu-regex-139-152-affected-20261202-v3",
    "kind": "dir",
    "files": 1,
    "bytes": 67,
    "cited": 0
  },
  {
    "name": "group-autotype-231-239-format-affected-check-20261203-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 66,
    "cited": 0
  },
  {
    "name": "group-transform-reorder-240-244-final-docs-format-check-20261203-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 66,
    "cited": 0
  },
  { "name": "tls125-commit.txt", "kind": "file", "files": 1, "bytes": 64, "cited": 0 },
  {
    "name": "batches-19-24-staged-vendor-20261130-v1-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 54,
    "cited": 0
  },
  {
    "name": "batches-25-30-staged-vendor-20261130-v1-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 54,
    "cited": 0
  },
  {
    "name": "batches-31-36-staged-vendor-20261201-v1-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 54,
    "cited": 0
  },
  {
    "name": "batches-37-42-staged-vendor-20261201-v1-tldts.log",
    "kind": "file",
    "files": 1,
    "bytes": 54,
    "cited": 0
  },
  {
    "name": "recycle-alignment-matrix-diagnostic-20261129-v1-exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 25,
    "cited": 0
  },
  {
    "name": "group-times-full-20261128-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 16,
    "cited": 0
  },
  {
    "name": "merge-undated-full-20261128-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 16,
    "cited": 0
  },
  {
    "name": "group-times-full-20261128-v2.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 14,
    "cited": 0
  },
  {
    "name": "history-creation-full-20261128-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 14,
    "cited": 0
  },
  {
    "name": "merge-times-full-20261128-v1.exit.json",
    "kind": "file",
    "files": 1,
    "bytes": 14,
    "cited": 0
  },
  {
    "name": "autotype-safety-preview-run-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 13,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-run-20261130-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 13,
    "cited": 0
  },
  {
    "name": "entry-menu-preview-run-20261130-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 13,
    "cited": 0
  },
  {
    "name": "history-foreground-browser-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 13,
    "cited": 0
  },
  {
    "name": "history-metadata-browser-20261128-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 13,
    "cited": 0
  },
  {
    "name": "history-properties-browser-attempt-20261129-v4.log",
    "kind": "file",
    "files": 1,
    "bytes": 13,
    "cited": 0
  },
  {
    "name": "history-properties-browser-attempt-20261129-v5.log",
    "kind": "file",
    "files": 1,
    "bytes": 13,
    "cited": 0
  },
  {
    "name": "attachment-edit-history-official-compile-20261129-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  {
    "name": "autotype-hotkeys-official-compile-20261129-v2.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v1-compile.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v2-compile.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  {
    "name": "autotype-matching-official-20261129-v3-compile.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  {
    "name": "batch-history-official-compile-20261129-v3.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  {
    "name": "batches-13-18-official-compile-20261130-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  { "name": "batches-19-24-seal-v2.log", "kind": "file", "files": 1, "bytes": 0, "cited": 0 },
  {
    "name": "batches-37-42-official-transforms-20261201-v1-compile.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  {
    "name": "local-backup-preview-server-error.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  },
  {
    "name": "merge-history-expiry-native-v1.log",
    "kind": "file",
    "files": 1,
    "bytes": 0,
    "cited": 0
  }
]
```
